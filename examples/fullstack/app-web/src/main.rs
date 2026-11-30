//! The browser's composition root: the only place that names the HTTP
//! client. A desktop root would provide `notes_store::MemoryNotes` (or a
//! database store) in-process instead, with the same `NotesApp`.

use dioxus::prelude::*;
use notes_api::NotesRef;

fn main() {
    dioxus::launch(Root);
}

#[component]
fn Root() -> Element {
    use_context_provider(|| -> NotesRef {
        // The page's own origin: app-server serves both the app and the API.
        let origin = web_sys::window().and_then(|w| w.location().origin().ok()).unwrap_or_default();
        notes_http_client::HttpNotes::new(origin).into_ref()
    });
    rsx! { notes_ui::NotesApp {} }
}
