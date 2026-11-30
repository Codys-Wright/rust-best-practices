//! The session screen in a browser. All this file does is the browser's
//! part: a clock, a frame timer, and a WebSocket to the engine. The screen
//! itself is `ui::App`, shared with the desktop app.

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use dioxus::prelude::*;
use futures_channel::mpsc;
use futures_util::{SinkExt, StreamExt};
use gloo_net::websocket::{Message, futures::WebSocket};
use ui::Platform;

fn main() {
    // A panic stops the screen updating while the page still looks alive.
    // Say what happened in the console, and tell the person to reload.
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&format!("PANIC: {info}").into());
        if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
            let _ = body.insert_adjacent_html(
                "afterbegin",
                r#"<div style="position:fixed;inset:0 0 auto 0;z-index:99;padding:.7rem 1rem;background:#8a1c1c;color:white;font-family:system-ui">This tab hit an error and has stopped updating. <a href="" style="color:white;font-weight:700">Reload</a> to rejoin the session.</div>"#,
            );
        }
    }));
    dioxus::launch(Root);
}

#[component]
fn Root() -> Element {
    use_context_provider(platform);
    rsx! { ui::App {} }
}

fn platform() -> Platform {
    let peer = (js_sys::Math::random() * (1u64 << 40) as f64) as u64 + 2;
    let (send, mut outgoing) = mpsc::unbounded::<Vec<u8>>();
    let (arrived, incoming) = mpsc::unbounded::<Vec<u8>>();

    // The engine serves this page, so the socket goes back to where we came from.
    let location = web_sys::window().map(|w| w.location());
    let host = location.as_ref().and_then(|l| l.host().ok()).unwrap_or_default();
    let secure = location.and_then(|l| l.protocol().ok()).is_some_and(|p| p == "https:");
    let url = format!("{}://{host}/link", if secure { "wss" } else { "ws" });

    if let Ok(socket) = WebSocket::open(&url) {
        let (mut write, mut read) = socket.split();
        wasm_bindgen_futures::spawn_local(async move {
            while let Some(bytes) = outgoing.next().await {
                if write.send(Message::Bytes(bytes)).await.is_err() {
                    break;
                }
            }
        });
        wasm_bindgen_futures::spawn_local(async move {
            while let Some(Ok(message)) = read.next().await {
                if let Message::Bytes(bytes) = message {
                    let _ = arrived.unbounded_send(bytes);
                }
            }
        });
    }

    Platform { kind: "web", document: session_assembly::document, peer, name: format!("Guest {}", peer % 1000), send, incoming: Rc::new(RefCell::new(Some(incoming))), now_micros, next_frame }
}

fn now_micros() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now() * 1_000.0)
}

fn next_frame() -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(async {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            if let Some(window) = web_sys::window() {
                let _ = window.request_animation_frame(&resolve);
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    })
}
