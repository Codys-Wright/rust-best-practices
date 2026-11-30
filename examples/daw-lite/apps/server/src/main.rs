//! The engine process. Three routes, and each is a thin wrapper:
//!
//!   POST /action    run a `TransportAction` (the body is the action as JSON)
//!   GET  /state     the transport's state, pushed when it changes (SSE)
//!   GET  /actions   the JSON Schema of every action
//!   GET  /stats     measurements: how long audio blocks take, what's sounding
//!   GET  /link      a WebSocket carrying session frames: the shared timeline,
//!                   presence, the transport and transport actions
//!   GET  /peer      an invite to the same session over iroh-gossip, for
//!                   desktop apps
//!
//! Browsers reach the session through `/link`; native apps through gossip.
//! The engine is in both, and passes frames from each to the other.
//!
//! Environment: DAW_BIND (127.0.0.1:8191), DAW_OSC (127.0.0.1:9000, or
//! "off"), DAW_UI (the built web UI to serve at /), DAW_SESSION (daw-lite),
//! DAW_REACH (internet; "local" contacts no outside server; "off" for no
//! gossip at all), RUST_LOG (what's printed; `info`),
//! OTEL_EXPORTER_OTLP_ENDPOINT (where spans and metrics are exported, if set).

use std::{convert::Infallible, sync::{Arc, atomic::Ordering}, time::Duration};

use axum::{
    Json, Router,
    extract::{State, ws::{Message, WebSocket, WebSocketUpgrade}},
    http::StatusCode,
    response::{Response, sse::{Event, KeepAlive, Sse}},
    routing::{get, post},
};
use architect::rt::Meter;
use futures_util::{SinkExt, Stream, StreamExt};
use gossip_link::{Link, Reach};
use playback::{Playback, PlaybackRef};
use session::Frame;
use telemetry::metric;
use tokio::sync::mpsc;
use tracing::Instrument;
use transport::{Transport, TransportAction, TransportError, TransportRef, TransportState, Update};

mod hub;
use hub::{Hub, HubDeps};

const SAMPLE_RATE: u32 = 48_000;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Kept until `main` returns: dropping it sends what's still queued.
    let _telemetry = telemetry::setup::init("daw-engine").map_err(std::io::Error::other)?;
    let var = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());

    let engine = assembly::start(assembly::Config {
        song: TransportState::new(120.0, 64.0), // 16 bars of 4/4
        sample_rate: SAMPLE_RATE,
        block_frames: 256,
        osc_target: var("DAW_OSC", "127.0.0.1:9000").parse().ok(),
    });

    let mut app = Router::new()
        .route("/action", post(action))
        .route("/state", get(state))
        .route("/actions", get(|| async { Json(transport::action_schema()) }))
        .with_state(engine.transport.clone());
    let (playback, midi_sent) = (engine.playback.clone(), engine.midi_sent);
    // Every meter the audio thread fills, as the assembly lists them: the
    // whole block, each processor in the order it runs, wake-up lateness.
    let meters = Arc::new(engine.meters);
    tokio::spawn(report_audio(meters.clone(), playback.clone()));
    app = app.route(
        "/stats",
        get(move || {
            let processors: Vec<_> = meters.iter().map(|m| serde_json::json!({ "name": m.name(), "latency_frames": m.latency_frames(), "stats": m.stats() })).collect();
            let stats = serde_json::json!({
                "processors": processors,
                "latency_frames": meters.iter().map(Meter::latency_frames).sum::<u32>(),
                "sample_rate": SAMPLE_RATE,
                "clips_sounding": playback.sounding(),
                "midi_messages": midi_sent.load(Ordering::Relaxed),
            });
            async move { Json(stats) }
        }),
    );
    let hub = Hub::new(HubDeps { transport: engine.transport, playback: engine.playback });

    // Native apps join over gossip. The engine starts the session there.
    let reach = match var("DAW_REACH", "internet").as_str() {
        "off" => None,
        chosen => Some(chosen.parse::<Reach>().map_err(std::io::Error::other)?),
    };
    if let Some(reach) = reach {
        match gossip_link::join(&var("DAW_SESSION", "daw-lite"), &[], reach).await {
            Ok(link) => {
                let invite = link.invite.clone();
                app = app.route("/peer", get(move || async move { invite }));
                tokio::spawn(serve_gossip(link, hub.clone()));
                tracing::info!(?reach, "gossip session started");
            }
            Err(error) => tracing::error!(%error, "no gossip: desktop apps can't join"),
        }
    }
    app = app.merge(Router::new().route("/link", get(link)).with_state(hub));
    if let Ok(ui) = std::env::var("DAW_UI") {
        app = app.fallback_service(tower_http::services::ServeDir::new(ui));
    }

    let listener = tokio::net::TcpListener::bind(var("DAW_BIND", "127.0.0.1:8191")).await?;
    tracing::info!(address = %listener.local_addr()?, "engine listening");
    axum::serve(listener, app).await
}

/// The audio thread can't log or trace. Every ten seconds, say what each
/// processor did since last time: one event per processor, whose fields are
/// also metrics, split by the `processor` field.
async fn report_audio(meters: Arc<Vec<Meter>>, playback: PlaybackRef) {
    let mut every = tokio::time::interval(Duration::from_secs(10));
    every.tick().await; // the first tick is immediate: nothing to report yet
    let mut before: Vec<_> = meters.iter().map(Meter::stats).collect();
    loop {
        every.tick().await;
        for (meter, before) in meters.iter().zip(&mut before) {
            let now = meter.stats();
            // The audio thread as a whole is worth a line in the terminal.
            // Its parts are metrics: there to chart, quiet otherwise.
            macro_rules! report {
                ($level:ident) => {
                    tracing::$level!(
                        processor = meter.name(),
                        { metric::PROCESSOR_BLOCKS } = now.blocks - before.blocks,
                        { metric::PROCESSOR_BLOCKS_OVER_BUDGET } = now.over_budget - before.over_budget,
                        { metric::PROCESSOR_LOAD_PERCENT } = now.load_percent,
                        { metric::PROCESSOR_PEAK_LOAD_PERCENT } = now.peak_load_percent,
                        { metric::PROCESSOR_BLOCK_P50_US } = now.p50_micros,
                        { metric::PROCESSOR_BLOCK_P99_US } = now.p99_micros,
                        { metric::PROCESSOR_BLOCK_MAX_US } = now.max_micros,
                        { metric::PROCESSOR_LATENCY_FRAMES } = meter.latency_frames(),
                        "processor report"
                    )
                };
            }
            if meter.name() == assembly::AUDIO_THREAD { report!(info) } else { report!(debug) }
            *before = now;
        }
        tracing::debug!({ metric::CLIPS_SOUNDING } = playback.sounding(), "playback");
    }
}

/// Every remote front end runs actions here, and here calls `execute`.
async fn action(
    State(transport): State<TransportRef>,
    Json(action): Json<TransportAction>,
) -> Result<(), (StatusCode, Json<TransportError>)> {
    transport.execute(action).map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, Json(error)))
}

/// The state, sent now and on every change, with the engine's clock so the
/// receiver can line its own clock up.
async fn state(State(transport): State<TransportRef>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let updates = transport.states().map(move |state| {
        Ok(Event::default().json_data(Update { state, now: transport.now() }).expect("an update is plain numbers, which always encode as JSON"))
    });
    Sse::new(updates).keep_alive(KeepAlive::default())
}

// ── carrying frames: gossip and WebSockets ──────────────────────────────

/// The gossip side counts as one participant when passing frames on.
const GOSSIP: u64 = u64::MAX;

/// Join the hub to the gossip session: frames from browsers go out to the
/// native apps, and theirs come in to the browsers.
#[tracing::instrument(name = "gossip", skip_all)]
async fn serve_gossip(link: Link, hub: Hub) {
    let Link { send, mut incoming, .. } = link;
    let say = |frame: Frame| {
        // An error means the gossip link has closed. The loop below ends
        // when `incoming` does, so there's nothing more to do with it here.
        let _ = send.unbounded_send(frame.encode());
    };
    let mut others = hub.relayed();
    // The first item is the state as it is now, which nobody needs repeated.
    let mut transport = hub.deps.transport.states().skip(1);
    let mut repair = tokio::time::interval(Duration::from_secs(2));
    loop {
        tokio::select! {
            arrived = incoming.next() => {
                let Some(bytes) = arrived else { break };
                for answer in hub.take_in(GOSSIP, &bytes) {
                    // An answer here goes to everyone on gossip, so a refusal
                    // would show on every desktop. The app that asked already
                    // disables what the engine would refuse.
                    if !matches!(answer, Frame::Refused(_)) {
                        say(answer);
                    }
                }
            }
            Ok((from, bytes)) = others.recv() => if from != GOSSIP {
                // As above: a closed link ends the loop through `incoming`.
                let _ = send.unbounded_send(bytes);
            },
            Some(_changed) = transport.next() => say(hub.transport_frame()),
            // Gossip can lose a message. Saying what we have, now and then,
            // lets anyone who has more send it, and anyone with less ask.
            _ = repair.tick() => say(hub.version()),
        }
    }
}

async fn link(upgrade: WebSocketUpgrade, State(hub): State<Hub>) -> Response {
    upgrade.on_upgrade(move |socket| serve_link(socket, hub))
}

/// One browser tab, for as long as it's connected: one span.
#[tracing::instrument(name = "connection", skip_all, fields(connection))]
async fn serve_link(socket: WebSocket, hub: Hub) {
    let me = hub.next_connection();
    tracing::Span::current().record("connection", me);
    tracing::info!({ metric::CONNECTIONS_OPEN } = 1_i64, "connected");
    let (mut out, mut incoming) = socket.split();
    let (reply, mut replies) = mpsc::unbounded_channel::<Vec<u8>>();

    // A newcomer gets the whole timeline and the transport straight away.
    // (`reply` can't fail to send here: `replies`, its other end, is alive
    // until the writer below ends.)
    let _ = reply.send(hub.snapshot().encode());
    let _ = reply.send(hub.transport_frame().encode());

    // Everything this connection should hear: replies to it, frames from
    // the others, and the transport whenever it changes.
    let (mut others, clock) = (hub.relayed(), hub.deps.transport.clone());
    // The first item is the state as it is now, which was just sent.
    let mut transport = clock.states().skip(1);
    let writer = tokio::spawn(async move {
        loop {
            let bytes = tokio::select! {
                Some(bytes) = replies.recv() => bytes,
                Ok((from, bytes)) = others.recv() => if from == me { continue } else { bytes },
                Some(state) = transport.next() => Frame::Transport(Update { state, now: clock.now() }).encode(),
                else => break,
            };
            if out.send(Message::Binary(bytes.into())).await.is_err() {
                break;
            }
        }
    }.in_current_span());

    while let Some(Ok(message)) = incoming.next().await {
        let Message::Binary(bytes) = message else { continue };
        for answer in hub.take_in(me, &bytes) {
            // The writer has gone only if the socket has: the loop is about to end.
            let _ = reply.send(answer.encode());
        }
    }
    writer.abort();
    tracing::info!({ metric::CONNECTIONS_OPEN } = -1_i64, "disconnected");
}
