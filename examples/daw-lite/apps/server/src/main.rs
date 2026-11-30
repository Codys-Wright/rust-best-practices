//! The engine process. Three routes, and each is a thin wrapper:
//!
//!   POST /action    run a `TransportAction` (the body is the action as JSON)
//!   GET  /state     the transport's state, pushed when it changes (SSE)
//!   GET  /actions   the JSON Schema of every action
//!
//! Environment: DAW_BIND (127.0.0.1:8191), DAW_OSC (127.0.0.1:9000, or
//! "off"), DAW_UI (the built web UI to serve at /).

use std::convert::Infallible;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use tokio_stream::{Stream, StreamExt, wrappers::WatchStream};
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
        .with_state(engine.transport);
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
