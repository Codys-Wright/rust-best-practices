//! The engine process. Three routes, and each is a thin wrapper:
//!
//!   POST /action    run a `TransportAction` (the body is the action as JSON)
//!   GET  /state     the transport's state, pushed when it changes (SSE)
//!   GET  /actions   the JSON Schema of every action
//!   GET  /link      a WebSocket carrying session frames: the shared timeline,
//!                   presence, the transport and transport actions
//!
//! Environment: DAW_BIND (127.0.0.1:8191), DAW_OSC (127.0.0.1:9000, or
//! "off"), DAW_UI (the built web UI to serve at /).

use std::{convert::Infallible, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}};

use axum::{
    Json, Router,
    extract::{State, ws::{Message, WebSocket, WebSocketUpgrade}},
    http::StatusCode,
    response::{Response, sse::{Event, KeepAlive, Sse}},
    routing::{get, post},
};
use futures_util::{SinkExt, StreamExt};
use session::{Frame, Session};
use tokio::sync::{broadcast, mpsc};
use tokio_stream::{Stream, wrappers::WatchStream};
use transport::{TransportAction, TransportError, TransportState, Update};
use assembly::TransportController;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt().init();
    let var = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());

    let engine = assembly::start(assembly::Config {
        song: TransportState::new(120.0, 64.0), // 16 bars of 4/4
        sample_rate: 48_000,
        block_frames: 256,
        osc_target: var("DAW_OSC", "127.0.0.1:9000").parse().ok(),
    });

    let mut app = Router::new()
        .route("/action", post(action))
        .route("/state", get(state))
        .route("/actions", get(|| async { Json(transport::action_schema()) }))
        .with_state(engine.transport.clone())
        .merge(Router::new().route("/link", get(link)).with_state(Hub::new(engine.transport)));
    if let Ok(ui) = std::env::var("DAW_UI") {
        app = app.fallback_service(tower_http::services::ServeDir::new(ui));
    }

    let listener = tokio::net::TcpListener::bind(var("DAW_BIND", "127.0.0.1:8191")).await?;
    tracing::info!(address = %listener.local_addr()?, "engine listening");
    axum::serve(listener, app).await
}

/// Every remote front end runs actions here, and here calls `execute`.
async fn action(
    State(transport): State<TransportController>,
    Json(action): Json<TransportAction>,
) -> Result<(), (StatusCode, Json<TransportError>)> {
    transport.execute(action).map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, Json(error)))
}

/// The state, sent now and on every change, with the engine's clock so the
/// receiver can line its own clock up.
async fn state(State(transport): State<TransportController>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let updates = WatchStream::new(transport.subscribe()).map(move |state| {
        Ok(Event::default().json_data(Update { state, now: transport.now() }).expect("an update is JSON"))
    });
    Sse::new(updates).keep_alive(KeepAlive::default())
}

// ── the session hub ──────────────────────────────────────────────────────

/// The engine as the session's always-on participant. It keeps a copy of
/// the timeline (so there's always someone to catch up from) and passes
/// frames between everyone connected.
#[derive(Clone)]
struct Hub {
    session: Arc<Mutex<Session>>,
    /// Frames to pass on, with the connection they came from.
    relay: broadcast::Sender<(u64, Vec<u8>)>,
    transport: TransportController,
    connections: Arc<AtomicU64>,
}

impl Hub {
    fn new(transport: TransportController) -> Self {
        Self { session: Arc::new(Mutex::new(Session::new(1, "engine"))), relay: broadcast::channel(1024).0, transport, connections: Arc::default() }
    }
}

async fn link(upgrade: WebSocketUpgrade, State(hub): State<Hub>) -> Response {
    upgrade.on_upgrade(move |socket| serve_link(socket, hub))
}

async fn serve_link(socket: WebSocket, hub: Hub) {
    let me = hub.connections.fetch_add(1, Ordering::Relaxed);
    let (mut out, mut incoming) = socket.split();
    let (reply, mut replies) = mpsc::unbounded_channel::<Vec<u8>>();

    // A newcomer gets the whole timeline and the transport straight away.
    let _ = reply.send(hub.session.lock().expect("session").snapshot().encode());
    let _ = reply.send(Frame::Transport(Update { state: hub.transport.state(), now: hub.transport.now() }).encode());

    // Everything this connection should hear: replies to it, frames from
    // the others, and the transport whenever it changes.
    let (mut others, mut transport, clock) = (hub.relay.subscribe(), hub.transport.subscribe(), hub.transport.clone());
    let writer = tokio::spawn(async move {
        loop {
            let bytes = tokio::select! {
                Some(bytes) = replies.recv() => bytes,
                Ok((from, bytes)) = others.recv() => if from == me { continue } else { bytes },
                Ok(()) = transport.changed() => Frame::Transport(Update { state: *transport.borrow_and_update(), now: clock.now() }).encode(),
                else => break,
            };
            if out.send(Message::Binary(bytes.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(message)) = incoming.next().await {
        let Message::Binary(bytes) = message else { continue };
        match Frame::decode(&bytes) {
            // Transport actions go through the same `execute` as every other front end.
            Some(Frame::Action(action)) => {
                if let Err(refused) = hub.transport.execute(action) {
                    let _ = reply.send(Frame::Refused(refused.to_string()).encode());
                }
            }
            // Document changes: keep a copy, pass them on. A version: answer it.
            Some(frame @ (Frame::Doc(_) | Frame::Version(_))) => {
                let pass_on = matches!(frame, Frame::Doc(_));
                for answer in hub.session.lock().expect("session").receive([frame]) {
                    let _ = reply.send(answer.encode());
                }
                if pass_on {
                    let _ = hub.relay.send((me, bytes.to_vec()));
                }
            }
            // Presence is only passed on. The engine keeps none.
            Some(Frame::Presence(_)) => {
                let _ = hub.relay.send((me, bytes.to_vec()));
            }
            _ => {}
        }
    }
    writer.abort();
}
