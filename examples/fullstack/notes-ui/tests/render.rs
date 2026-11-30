//! The screens rendered headless with dioxus-ssr: no browser, no server, no
//! HTTP. The service is the in-memory store, provided as context the way an
//! app root provides the HTTP client.

use std::time::Duration;

use dioxus::prelude::*;
use notes_api::{NewNote, NoteId, NotesRef};
use notes_state::{Key, OpId, Row, RowStatus};

/// Two rows, one still being created. Built inside a component, because
/// event handlers need a Dioxus runtime.
#[component]
fn TwoRows() -> Element {
    let mut s = notes_state::NotesState::default();
    // OpId has no public constructor on purpose; take one from real state.
    let op: OpId = s.begin_create(NewNote { title: "draft".into() }).unwrap();
    let rows = vec![
        Row { key: Key::Saved(NoteId(1)), title: "saved".into(), done: true, status: RowStatus::Saved },
        Row { key: Key::Pending(op), title: "draft".into(), done: false, status: RowStatus::Creating },
    ];
    rsx! { notes_ui::NoteList { rows, on_toggle: |_| {}, on_delete: |_| {} } }
}

#[test]
fn a_pending_row_says_so_and_cannot_be_edited() {
    let mut dom = VirtualDom::new(TwoRows);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("saved") && html.contains("draft"), "{html}");
    assert!(html.contains("Creating…"), "{html}");
    assert!(html.contains(r#"class="pending "#), "the pending row is styled as pending: {html}");
    assert_eq!(html.matches("disabled").count(), 2, "both controls of the pending row are disabled: {html}");
}

/// Mounts the real screen on a store with two notes and lets its load run.
#[tokio::test]
async fn the_screen_loads_notes_from_whatever_service_it_is_given() {
    let store = notes_store::MemoryNotes::new().into_ref();
    store.create(NewNote { title: "from the store".into() }).await.unwrap();
    store.create(NewNote { title: "second".into() }).await.unwrap();

    // The service goes in as root context, as an app root would provide it.
    let mut dom = VirtualDom::new(notes_ui::NotesApp).with_root_context::<NotesRef>(store);
    dom.rebuild_in_place();
    assert!(dioxus_ssr::render(&dom).contains("Loading…"));

    // Let the load spawned on mount finish, then render again.
    let _ = tokio::time::timeout(Duration::from_secs(2), dom.wait_for_work()).await;
    dom.render_immediate_to_vec();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("from the store") && html.contains("second"), "{html}");
    assert!(!html.contains("Loading…"), "{html}");
}
