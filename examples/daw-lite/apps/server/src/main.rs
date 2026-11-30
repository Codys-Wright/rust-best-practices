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

use std::{convert::Infallible, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, time::Duration};

use axum::{
    Json, Router,
    extract::{State, ws::{Message, WebSocket, WebSocketUpgrade}},
    http::StatusCode,
    response::{Response, sse::{Event, KeepAlive, Sse}},
    routing::{get, post},
};
use futures_util::{SinkExt, StreamExt};
use gossip_link::{Link, Reach};
use session::{Frame, Session};
use tokio::sync::{broadcast, mpsc};
use tokio_stream::{Stream, wrappers::WatchStream};
use transport::{TransportAction, TransportError, TransportState, Update};
use assembly::{ClipPlayerController, Meter, TransportController};
use telemetry::metric;
use tracing::Instrument;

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
    let (clips, midi_sent) = (engine.clips.clone(), engine.midi_sent);
    // Every meter the audio thread fills: the whole block first, then each
    // processor in the order it runs, then how late the thread was woken.
    let mut meters = vec![Meter { name: "audio thread", latency_frames: 0, stats: engine.audio }];
    meters.extend(engine.processors);
    meters.push(Meter { name: "wake-up lateness", latency_frames: 0, stats: engine.wakeup });
    let meters = Arc::new(meters);
    tokio::spawn(report_audio(meters.clone(), clips.clone()));
    app = app.route(
        "/stats",
        get(move || {
            let processors: Vec<_> = meters.iter().map(|m| serde_json::json!({ "name": m.name, "latency_frames": m.latency_frames, "stats": m.stats.snapshot() })).collect();
            let stats = serde_json::json!({
                "processors": processors,
                "latency_frames": meters.iter().map(|m| m.latency_frames).sum::<u32>(),
                "sample_rate": SAMPLE_RATE,
                "clips_sounding": clips.sounding(),
                "midi_messages": midi_sent.load(Ordering::Relaxed),
            });
            async move { Json(stats) }
        }),
    );
    let hub = Hub::new(engine.transport, engine.clips);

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
async fn report_audio(meters: Arc<Vec<Meter>>, clips: ClipPlayerController) {
    let mut every = tokio::time::interval(Duration::from_secs(10));
    every.tick().await; // the first tick is immediate: nothing to report yet
    let mut before: Vec<_> = meters.iter().map(|m| m.stats.snapshot()).collect();
    loop {
        every.tick().await;
        for (meter, before) in meters.iter().zip(&mut before) {
            let now = meter.stats.snapshot();
            // The audio thread as a whole is worth a line in the terminal.
            // Its parts are metrics: there to chart, quiet otherwise.
            macro_rules! report {
                ($level:ident) => {
                    tracing::$level!(
                        processor = meter.name,
                        { metric::PROCESSOR_BLOCKS } = now.blocks - before.blocks,
                        { metric::PROCESSOR_BLOCKS_OVER_BUDGET } = now.over_budget - before.over_budget,
                        { metric::PROCESSOR_LOAD_PERCENT } = now.load_percent,
                        { metric::PROCESSOR_PEAK_LOAD_PERCENT } = now.peak_load_percent,
                        { metric::PROCESSOR_BLOCK_P50_US } = now.p50_micros,
                        { metric::PROCESSOR_BLOCK_P99_US } = now.p99_micros,
                        { metric::PROCESSOR_BLOCK_MAX_US } = now.max_micros,
                        { metric::PROCESSOR_LATENCY_FRAMES } = meter.latency_frames,
                        "processor report"
                    )
                };
            }
            if meter.name == "audio thread" { report!(info) } else { report!(debug) }
            *before = now;
        }
        tracing::debug!({ metric::CLIPS_SOUNDING } = clips.sounding(), "playback");
    }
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
    /// The audio thread's clip player, which follows the timeline.
    clips: ClipPlayerController,
    connections: Arc<AtomicU64>,
}

impl Hub {
    fn new(transport: TransportController, clips: ClipPlayerController) -> Self {
        Self { session: Arc::new(Mutex::new(Session::new(1))), relay: broadcast::channel(1024).0, transport, clips, connections: Arc::default() }
    }
}

impl Hub {
    /// Take in one frame from a participant. Returns what to send back to
    /// whoever sent it. Browsers and gossip peers both come through here.
    ///
    /// Presence arrives thirty times a second per person, so this span is
    /// at debug level: counted always, printed and exported only on request.
    #[tracing::instrument(name = "frame", level = "debug", skip_all, fields(from, bytes = bytes.len()))]
    fn take_in(&self, from: u64, bytes: &[u8]) -> Vec<Frame> {
        match Frame::decode(bytes) {
            // Transport actions go through the same `execute` as every other
            // front end. `execute` has its own span and records the error.
            Some(Frame::Action(action)) => match self.transport.execute(action) {
                Ok(()) => Vec::new(),
                Err(refused) => {
                    tracing::warn!({ metric::ACTIONS_REFUSED } = 1_u64, reason = %refused, "refused");
                    vec![Frame::Refused(refused)]
                }
            },
            // Document changes: keep a copy, have the audio thread play the
            // result, and pass them on.
            Some(frame @ Frame::Doc(_)) => {
                let mut session = self.session.lock().expect("session");
                session.receive([frame]);
                let timeline = session.timeline();
                self.clips.follow(&timeline);
                tracing::info!(
                    { metric::DOCUMENT_CHANGES } = 1_u64,
                    { metric::DOCUMENT_CHANGE_BYTES } = bytes.len() as u64,
                    { metric::TIMELINE_CLIPS } = timeline.clips().len() as u64,
                    from,
                    "document changed"
                );
                let _ = self.relay.send((from, bytes.to_vec()));
                Vec::new()
            }
            // "Here is what I have": answer with what they lack, and the
            // transport as it is now, so a newcomer has everything at once.
            Some(frame @ Frame::Version(_)) => {
                let mut answer = self.session.lock().expect("session").receive([frame]);
                answer.push(self.transport_frame());
                answer
            }
            // A screen saying how it's performing: the engine reports it, so
            // a browser tab needs no telemetry code of its own. Histograms,
            // because several screens report and each one counts.
            Some(Frame::Perf(perf)) => {
                tracing::debug!(
                    platform = %perf.platform,
                    { metric::UI_FPS } = perf.fps(),
                    { metric::UI_FRAME_MS } = perf.frame_ms,
                    { metric::UI_FRAME_P99_MS } = perf.frame_p99_ms,
                    { metric::UI_FRAME_MAX_MS } = perf.frame_max_ms,
                    { metric::UI_FRAMES } = u64::from(perf.frames),
                    { metric::UI_LONG_FRAMES } = u64::from(perf.long_frames),
                    { metric::UI_RENDERS } = u64::from(perf.renders),
                    { metric::UI_MESSAGES_IN } = u64::from(perf.messages_in),
                    "screen report"
                );
                Vec::new()
            }
            // Presence is only passed on. The engine keeps none.
            Some(Frame::Presence(_)) => {
                tracing::trace!({ metric::PRESENCE_FRAMES } = 1_u64, "presence");
                let _ = self.relay.send((from, bytes.to_vec()));
                Vec::new()
            }
            // Only the engine sends these. One coming in is ignored.
            Some(Frame::Transport(_) | Frame::Refused(_)) => Vec::new(),
            // Bytes that aren't a frame are dropped.
            None => Vec::new(),
        }
    }

    fn transport_frame(&self) -> Frame {
        Frame::Transport(Update { state: self.transport.state(), now: self.transport.now() })
    }
}

/// The gossip side counts as one participant when passing frames on.
const GOSSIP: u64 = u64::MAX;

/// Join the hub to the gossip session: frames from browsers go out to the
/// native apps, and theirs come in to the browsers.
#[tracing::instrument(name = "gossip", skip_all)]
async fn serve_gossip(link: Link, hub: Hub) {
    let Link { send, mut incoming, .. } = link;
    let say = |frame: Frame| {
        let _ = send.unbounded_send(frame.encode());
    };
    let (mut others, mut transport) = (hub.relay.subscribe(), hub.transport.subscribe());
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
                let _ = send.unbounded_send(bytes);
            },
            Ok(()) = transport.changed() => {
                transport.borrow_and_update();
                say(hub.transport_frame());
            }
            // Gossip can lose a message. Saying what we have, now and then,
            // lets anyone who has more send it, and anyone with less ask.
            _ = repair.tick() => {
                let version = hub.session.lock().expect("session").version();
                say(version);
            }
        }
    }
}

async fn link(upgrade: WebSocketUpgrade, State(hub): State<Hub>) -> Response {
    upgrade.on_upgrade(move |socket| serve_link(socket, hub))
}

/// One browser tab, for as long as it's connected: one span.
#[tracing::instrument(name = "connection", skip_all, fields(connection))]
async fn serve_link(socket: WebSocket, hub: Hub) {
    let me = hub.connections.fetch_add(1, Ordering::Relaxed);
    tracing::Span::current().record("connection", me);
    tracing::info!({ metric::CONNECTIONS_OPEN } = 1_i64, "connected");
    let (mut out, mut incoming) = socket.split();
    let (reply, mut replies) = mpsc::unbounded_channel::<Vec<u8>>();

    // A newcomer gets the whole timeline and the transport straight away.
    let _ = reply.send(hub.session.lock().expect("session").snapshot().encode());
    let _ = reply.send(hub.transport_frame().encode());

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
    }.in_current_span());

    while let Some(Ok(message)) = incoming.next().await {
        let Message::Binary(bytes) = message else { continue };
        for answer in hub.take_in(me, &bytes) {
            let _ = reply.send(answer.encode());
        }
    }
    writer.abort();
    tracing::info!({ metric::CONNECTIONS_OPEN } = -1_i64, "disconnected");
}
