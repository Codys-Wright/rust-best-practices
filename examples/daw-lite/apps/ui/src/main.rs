//! The timeline UI. It holds no transport logic: it mirrors the engine's
//! state, works out the playhead from that state on every frame, and does
//! things only by sending actions.

use dioxus::prelude::*;
use futures_util::StreamExt;
use gloo_net::{eventsource::futures::EventSource, http::Request};
use transport::{Micros, TransportAction, TransportError, TransportState, Update};

const BEATS_PER_BAR: f64 = 4.0;
const TIMELINE_WIDTH: f64 = 800.0;

fn main() {
    dioxus::launch(App);
}

// ── the mirror ───────────────────────────────────────────────────────────

/// The engine's transport as this page knows it: the latest state, and how
/// far the engine's clock is ahead of ours.
#[derive(Clone, Copy, PartialEq)]
struct Mirror {
    state: TransportState,
    clock_offset: f64,
}

impl Mirror {
    /// The engine's time right now, by our clock.
    fn engine_now(&self) -> Micros {
        (local_micros() + self.clock_offset) as Micros
    }
}

fn local_micros() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now() * 1_000.0)
}

/// Subscribe to the engine. The signal changes only when the engine pushes
/// a new state: on play, stop, seek or a tempo change. Never per frame.
fn use_transport() -> Signal<Option<Mirror>> {
    let mut mirror = use_signal(|| None);
    use_future(move || async move {
        let Ok(mut source) = EventSource::new("/state") else { return };
        let Ok(mut updates) = source.subscribe("message") else { return };
        while let Some(Ok((_, message))) = updates.next().await {
            let update = message.data().as_string().and_then(|json| serde_json::from_str::<Update>(&json).ok());
            if let Some(Update { state, now }) = update {
                mirror.set(Some(Mirror { state, clock_offset: now as f64 - local_micros() }));
            }
        }
    });
    mirror
}

/// Our clock, read once per screen refresh.
fn use_frame_clock() -> Signal<f64> {
    let mut now = use_signal(local_micros);
    use_future(move || async move {
        loop {
            next_frame().await;
            now.set(local_micros());
        }
    });
    now
}

async fn next_frame() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.request_animation_frame(&resolve);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

// ── actions ──────────────────────────────────────────────────────────────

/// Run an action on the engine: the same `/action` the CLI and MCP use.
async fn send(action: TransportAction) -> Result<(), String> {
    let unreachable = |_| "the engine is unreachable".to_string();
    let response = Request::post("/action").json(&action).map_err(unreachable)?.send().await.map_err(unreachable)?;
    if response.ok() {
        return Ok(());
    }
    match response.json::<TransportError>().await {
        Ok(refused) => Err(refused.to_string()),
        Err(_) => Err(format!("the engine answered {}", response.status())),
    }
}

// ── the screen ───────────────────────────────────────────────────────────

#[component]
fn App() -> Element {
    let mirror = use_transport();
    let mut refused = use_signal(|| None::<String>);

    let Some(mirror) = mirror() else {
        return rsx! { style { {CSS} } main { p { "Connecting to the engine…" } } };
    };
    let state = mirror.state;

    // The only way this UI changes anything.
    let run = move |action: TransportAction| {
        spawn(async move { refused.set(send(action).await.err()) });
    };
    // A control is enabled exactly when the engine would accept its action:
    // it's the same function the engine calls.
    let allowed = |action| state.apply(action, mirror.engine_now()).is_ok();

    rsx! {
        style { {CSS} }
        main {
            h1 { "daw-lite" }
            Timeline { mirror, on_seek: move |beats| run(TransportAction::Seek { beats }) }
            div { class: "controls",
                button { disabled: !allowed(TransportAction::Play), onclick: move |_| run(TransportAction::Play), "Play" }
                button { disabled: !allowed(TransportAction::Stop), onclick: move |_| run(TransportAction::Stop), "Stop" }
                button { onclick: move |_| run(TransportAction::Seek { beats: 0.0 }), "To start" }
                label {
                    "Tempo "
                    input {
                        r#type: "range", min: "{transport::MIN_BPM}", max: "{transport::MAX_BPM}", value: "{state.bpm}",
                        oninput: move |e| if let Ok(bpm) = e.value().parse() { run(TransportAction::SetTempo { bpm }) },
                    }
                    " {state.bpm:.0} bpm"
                }
            }
            if let Some(reason) = refused() {
                p { class: "refused", "Refused: {reason}" }
            }
        }
    }
}

/// The timeline. Only this component re-renders each frame, and all it does
/// is evaluate the model at the engine's current time.
#[component]
fn Timeline(mirror: Mirror, on_seek: EventHandler<f64>) -> Element {
    let frame = use_frame_clock();
    let state = mirror.state;
    let beats = state.position_at((frame() + mirror.clock_offset) as Micros);
    let bars = (state.length_beats / BEATS_PER_BAR) as usize;
    let (bar, beat) = ((beats / BEATS_PER_BAR) as u32 + 1, (beats % BEATS_PER_BAR) as u32 + 1);

    rsx! {
        div {
            class: "timeline",
            onclick: move |e| on_seek.call(e.element_coordinates().x / TIMELINE_WIDTH * state.length_beats),
            for n in 0..bars {
                div { class: "bar", style: "left: {n as f64 / bars as f64 * 100.0}%", "{n + 1}" }
            }
            div { class: "playhead", style: "left: {beats / state.length_beats * 100.0}%" }
        }
        p { class: "position", "{bar}.{beat}" }
    }
}

const CSS: &str = r#"
body { margin: 0; background: #12171c; color: #dde5ec; font-family: system-ui, sans-serif; }
main { width: 800px; margin: 3rem auto; }
h1 { font-size: 1.1rem; font-weight: 600; color: #7d8b98; }
.timeline { position: relative; width: 800px; height: 96px; background: #181f26; border: 1px solid #26303a; border-radius: 8px; overflow: hidden; cursor: pointer; }
.bar { position: absolute; top: 0; bottom: 0; border-left: 1px solid #26303a; padding: 4px 6px; font-size: .7rem; color: #7d8b98; pointer-events: none; }
.playhead { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: #4fc2ae; pointer-events: none; }
.position { font: 600 2.4rem ui-monospace, monospace; margin: 1rem 0; }
.controls { display: flex; align-items: center; gap: .6rem; }
button { font: inherit; padding: .45rem 1rem; border-radius: 6px; border: 1px solid #26303a; background: #181f26; color: inherit; cursor: pointer; }
button:disabled { opacity: .35; cursor: default; }
label { margin-left: auto; color: #a9b6c2; }
.refused { color: #f08a5d; }
"#;
