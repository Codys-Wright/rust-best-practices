//! The notes screens.
//!
//! - [`use_notes`] is the one place Dioxus meets the client state: it takes
//!   the [`NotesRef`] the app root provided as context, keeps a
//!   [`NotesState`] in a signal, and turns each user action into
//!   `begin_*` → request → `settle`. The optimistic logic itself is in
//!   `notes-state`, tested without Dioxus.
//! - The components take plain props (rows, callbacks), so they render the
//!   same in the app, in a test (`dioxus-ssr`) or in a story.
//!
//! This crate depends on the contract, the state crate and Dioxus. Never on
//! an implementation: the HTTP client, the store or a fake is chosen by the
//! app root (or the test) and arrives through context.

use dioxus::prelude::*;
use notes_api::{NewNote, NoteId, NotesError, NotesRef};
use notes_state::{Key, Load, NotesState, Row, RowStatus};

// ── state ────────────────────────────────────────────────────────────────

/// A `Copy` handle to the notes screen's state and service, for event
/// handlers to capture.
#[derive(Clone, Copy)]
pub struct NotesModel {
    pub state: Signal<NotesState>,
    service: CopyValue<NotesRef>,
}

/// The notes state for this component tree. Loads once on mount.
pub fn use_notes() -> NotesModel {
    let service: NotesRef = use_context();
    // Starts as Loading, so the first frame already says so.
    let state = use_signal(|| {
        let mut s = NotesState::default();
        s.begin_load();
        s
    });
    let service = use_hook(|| CopyValue::new(service));
    let model = NotesModel { state, service };
    use_hook(move || {
        spawn(async move { model.fetch().await });
    });
    model
}

impl NotesModel {
    fn service(&self) -> NotesRef {
        self.service.cloned()
    }

    /// Fetch the list again (on a button, a reconnect, a focus event).
    pub fn reload(mut self) {
        self.state.write().begin_load();
        spawn(async move { self.fetch().await });
    }

    async fn fetch(mut self) {
        let result = self.service().list().await;
        self.state.write().loaded(result);
    }

    pub fn create(mut self, title: String) {
        let input = NewNote { title };
        let Ok(op) = self.state.write().begin_create(input.clone()) else { return };
        let service = self.service();
        spawn(async move {
            let result = service.create(input).await;
            self.state.write().settle_create(op, result);
        });
    }

    pub fn set_done(mut self, id: NoteId, done: bool) {
        let op = self.state.write().begin_set_done(id, done);
        let service = self.service();
        spawn(async move {
            let result = service.set_done(id, done).await;
            self.state.write().settle_set_done(op, result);
        });
    }

    pub fn delete(mut self, id: NoteId) {
        let op = self.state.write().begin_delete(id);
        let service = self.service();
        spawn(async move {
            let result = service.delete(id).await;
            self.state.write().settle_delete(op, id, result);
        });
    }

    pub fn dismiss_error(mut self, index: usize) {
        self.state.write().dismiss_error(index);
    }
}

// ── components ───────────────────────────────────────────────────────────

const CSS: &str = r#"
.notes { font-family: system-ui, sans-serif; max-width: 34rem; margin: 2rem auto; padding: 0 1rem; }
.notes form { display: flex; gap: .5rem; margin-bottom: 1rem; }
.notes input[type=text] { flex: 1; padding: .5rem; }
.notes ul { list-style: none; padding: 0; }
.notes li { display: flex; align-items: center; gap: .5rem; padding: .4rem 0; border-bottom: 1px solid #ddd; }
.notes li.pending { opacity: .55; }
.notes li .title { flex: 1; }
.notes li.done .title { text-decoration: line-through; }
.notes .status { font-size: .8rem; color: #777; }
.notes .error { background: #fde8e8; color: #8a1c1c; padding: .5rem; margin-bottom: .5rem; display: flex; }
.notes .error span { flex: 1; }
"#;

/// The whole screen. Needs a `NotesRef` in context.
#[component]
pub fn NotesApp() -> Element {
    let model = use_notes();
    let (rows, errors, load, in_flight) = {
        let s = model.state.read();
        (s.rows(), s.errors().to_vec(), s.load_state(), s.in_flight())
    };
    rsx! {
        style { {CSS} }
        main { class: "notes",
            h1 { "Notes" }
            NewNoteForm { on_create: move |title| model.create(title) }
            ErrorList { errors, on_dismiss: move |i| model.dismiss_error(i) }
            if load == Load::Loading && rows.is_empty() {
                p { class: "status", "Loading…" }
            }
            NoteList {
                rows,
                on_toggle: move |(id, done)| model.set_done(id, done),
                on_delete: move |id| model.delete(id),
            }
            if in_flight > 0 {
                p { class: "status", "Saving {in_flight}…" }
            }
        }
    }
}

#[component]
pub fn NewNoteForm(on_create: EventHandler<String>) -> Element {
    let mut title = use_signal(String::new);
    rsx! {
        form {
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_create.call(title.take());
            },
            input {
                r#type: "text",
                placeholder: "A new note (try one containing \"fail\")",
                value: "{title}",
                oninput: move |e| title.set(e.value()),
            }
            button { r#type: "submit", "Add" }
        }
    }
}

#[component]
pub fn ErrorList(errors: Vec<NotesError>, on_dismiss: EventHandler<usize>) -> Element {
    rsx! {
        for (i, error) in errors.into_iter().enumerate() {
            div { class: "error", key: "{i}",
                span { "{error}" }
                button { onclick: move |_| on_dismiss.call(i), "Dismiss" }
            }
        }
    }
}

#[component]
pub fn NoteList(rows: Vec<Row>, on_toggle: EventHandler<(NoteId, bool)>, on_delete: EventHandler<NoteId>) -> Element {
    rsx! {
        ul {
            for row in rows {
                NoteRow { key: "{row.key:?}", row, on_toggle, on_delete }
            }
        }
    }
}

#[component]
fn NoteRow(row: Row, on_toggle: EventHandler<(NoteId, bool)>, on_delete: EventHandler<NoteId>) -> Element {
    let id = match row.key {
        Key::Saved(id) => Some(id),
        Key::Pending(_) => None,
    };
    let editable = row.editable();
    let class = format!(
        "{} {}",
        if row.status == RowStatus::Saved { "" } else { "pending" },
        if row.done { "done" } else { "" },
    );
    let status = match row.status {
        RowStatus::Saved => "",
        RowStatus::Creating => "Creating…",
        RowStatus::Saving => "Saving…",
    };
    rsx! {
        li { class,
            input {
                r#type: "checkbox",
                checked: row.done,
                disabled: !editable,
                onchange: move |_| if let Some(id) = id { on_toggle.call((id, !row.done)) },
            }
            span { class: "title", "{row.title}" }
            span { class: "status", "{status}" }
            button {
                disabled: !editable,
                onclick: move |_| if let Some(id) = id { on_delete.call(id) },
                "Delete"
            }
        }
    }
}
