//! What every `Notes` implementation must do. The store runs these directly,
//! the HTTP client runs them against a real server, and a new backend runs
//! them before it's trusted. This keeps fakes and real implementations from
//! drifting apart.

use crate::{NewNote, NoteId, NotesError, NotesRef};

/// Run every check against `notes`, which must start empty.
pub async fn run(notes: &NotesRef) {
    starts_empty(notes).await;
    create_then_list(notes).await;
    set_done_round_trips(notes).await;
    delete_removes(notes).await;
    rejects_invalid_input(notes).await;
    missing_ids_are_not_found(notes).await;
}

async fn starts_empty(notes: &NotesRef) {
    assert_eq!(notes.list().await, Ok(vec![]), "a new service starts empty");
}

async fn create_then_list(notes: &NotesRef) {
    let a = notes.create(NewNote { title: "first".into() }).await.unwrap();
    let b = notes.create(NewNote { title: "second".into() }).await.unwrap();
    assert_ne!(a.id, b.id, "ids are unique");
    assert!(!a.done, "new notes are not done");
    let listed = notes.list().await.unwrap();
    assert_eq!(listed, vec![a, b], "list returns notes in creation order");
}

async fn set_done_round_trips(notes: &NotesRef) {
    let n = notes.create(NewNote { title: "toggle".into() }).await.unwrap();
    let done = notes.set_done(n.id, true).await.unwrap();
    assert!(done.done);
    let listed = notes.list().await.unwrap();
    assert!(listed.iter().any(|x| x.id == n.id && x.done), "set_done is persisted");
}

async fn delete_removes(notes: &NotesRef) {
    let n = notes.create(NewNote { title: "doomed".into() }).await.unwrap();
    notes.delete(n.id).await.unwrap();
    assert!(!notes.list().await.unwrap().iter().any(|x| x.id == n.id));
}

async fn rejects_invalid_input(notes: &NotesRef) {
    let err = notes.create(NewNote { title: "   ".into() }).await.unwrap_err();
    assert!(matches!(err, NotesError::Rejected(_)), "blank titles are rejected, got {err:?}");
}

async fn missing_ids_are_not_found(notes: &NotesRef) {
    let missing = NoteId(u64::MAX);
    assert_eq!(notes.delete(missing).await, Err(NotesError::NotFound(missing)));
    assert_eq!(notes.set_done(missing, true).await, Err(NotesError::NotFound(missing)));
}
