//! The session screen as a desktop app. All this file does is the desktop's
//! part: a clock, a frame timer, and a link to the session over iroh-gossip.
//! The screen itself is `ui::App`, the same one the browser shows.
//!
//! It joins through the engine: it asks the engine for an invite over HTTP
//! once, and from then on every frame travels peer to peer.
//!
//! Environment: DAW_ENGINE (http://127.0.0.1:8191), DAW_INVITE (join with
//! this invite, asking no engine), DAW_SESSION (daw-lite), DAW_REACH
//! (internet, or "local" to contact no outside server).

use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    process::ExitCode,
    rc::Rc,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use dioxus::{desktop::{Config, LogicalSize, WindowBuilder}, prelude::*};
use gossip_link::{Link, Reach, join};
use ui::Platform;

/// The link, made before the window opens and taken by the screen once.
static LINK: Mutex<Option<Link>> = Mutex::new(None);
static STARTED: OnceLock<Instant> = OnceLock::new();

fn main() -> ExitCode {
    let var = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
    let reach: Reach = match var("DAW_REACH", "internet").parse() {
        Ok(reach) => reach,
        Err(why) => {
            eprintln!("DAW_REACH: {why}");
            return ExitCode::FAILURE;
        }
    };
    STARTED.get_or_init(Instant::now);

    // An invite, from the environment or from the engine.
    let invite = match std::env::var("DAW_INVITE") {
        Ok(invite) => invite,
        Err(_) => {
            let engine = var("DAW_ENGINE", "http://127.0.0.1:8191");
            match ureq::get(&format!("{engine}/peer")).call().map_err(|e| e.to_string()).and_then(|r| r.into_string().map_err(|e| e.to_string())) {
                Ok(invite) => invite,
                Err(why) => {
                    eprintln!("Couldn't get an invite from the engine at {engine}: {why}\nStart the engine, or set DAW_ENGINE or DAW_INVITE.");
                    return ExitCode::FAILURE;
                }
            }
        }
    };

    // The network runs on its own threads. The window keeps the main one.
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(why) => {
            eprintln!("Couldn't start: {why}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(join(&var("DAW_SESSION", "daw-lite"), &[invite], reach)) {
        Ok(link) => *LINK.lock().expect("link") = Some(link),
        Err(why) => {
            eprintln!("Couldn't join the session: {why}");
            return ExitCode::FAILURE;
        }
    }

    let _network = runtime.enter();
    let window = WindowBuilder::new().with_title("daw-lite").with_inner_size(LogicalSize::new(880.0, 520.0));
    dioxus::LaunchBuilder::desktop().with_cfg(Config::new().with_window(window)).launch(Root);
    ExitCode::SUCCESS
}

#[component]
fn Root() -> Element {
    use_context_provider(platform);
    rsx! { ui::App {} }
}

fn platform() -> Platform {
    // Different for every run: the clock and the process id.
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let peer = ((nanos ^ (u64::from(std::process::id()) << 24)) % (1 << 40)) + 2;

    let (send, incoming) = match LINK.lock().expect("link").take() {
        Some(link) => (link.send, link.incoming),
        // Only if the screen were built twice: a link to nowhere.
        None => (futures_channel::mpsc::unbounded().0, futures_channel::mpsc::unbounded().1),
    };
    Platform { kind: "desktop", document: session_assembly::document, peer, name: format!("Desktop {}", peer % 1000), send, incoming: Rc::new(RefCell::new(Some(incoming))), now_micros, next_frame }
}

fn now_micros() -> f64 {
    STARTED.get_or_init(Instant::now).elapsed().as_secs_f64() * 1_000_000.0
}

/// The webview doesn't tell us when it refreshes, so we tick at 60 Hz.
fn next_frame() -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(tokio::time::sleep(Duration::from_micros(16_667)))
}
