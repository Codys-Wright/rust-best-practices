//! An in-memory `Notes`. The server stores notes here, and tests use it as
//! the fake. A database-backed store would be a sibling crate implementing
//! the same trait and passing the same conformance suite; nothing else
//! would change.

use std::sync::{Arc, Mutex};

use notes_api::{BoxFuture, NewNote, Note, NoteId, Notes, NotesError, NotesRef};

#[derive(Default)]
struct Inner {
    next: u64,
    notes: Vec<Note>,
}

#[derive(Default)]
pub struct MemoryNotes {
    inner: Mutex<Inner>,
    /// For demos: refuse titles containing this text, to show a rollback.
    refuse: Option<String>,
}

impl MemoryNotes {
    pub fn new() -> Self {
        Self::default()
    }

    /// Refuse any title containing `text` ("fail", in the demo server).
    pub fn refusing(text: impl Into<String>) -> Self {
        Self { refuse: Some(text.into()), ..Self::default() }
    }

    pub fn into_ref(self) -> NotesRef {
        Arc::new(self)
    }

    fn with<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        f(&mut self.inner.lock().expect("notes lock poisoned"))
    }
}

impl Notes for MemoryNotes {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Note>, NotesError>> {
        let notes = self.with(|s| s.notes.clone());
        Box::pin(async move { Ok(notes) })
    }

    fn create(&self, input: NewNote) -> BoxFuture<'_, Result<Note, NotesError>> {
        let result = notes_api::validate(&input).and_then(|()| {
            if let Some(word) = self.refuse.as_deref().filter(|w| input.title.contains(*w)) {
                return Err(NotesError::Rejected(format!("the server refuses titles containing \"{word}\"")));
            }
            Ok(self.with(|s| {
                s.next += 1;
                let note = Note { id: NoteId(s.next), title: input.title.trim().to_owned(), done: false };
                s.notes.push(note.clone());
                note
            }))
        });
        Box::pin(async move { result })
    }

    fn set_done(&self, id: NoteId, done: bool) -> BoxFuture<'_, Result<Note, NotesError>> {
        let result = self.with(|s| {
            let note = s.notes.iter_mut().find(|n| n.id == id).ok_or(NotesError::NotFound(id))?;
            note.done = done;
            Ok(note.clone())
        });
        Box::pin(async move { result })
    }

    fn delete(&self, id: NoteId) -> BoxFuture<'_, Result<(), NotesError>> {
        let result = self.with(|s| {
            let before = s.notes.len();
            s.notes.retain(|n| n.id != id);
            if s.notes.len() == before { Err(NotesError::NotFound(id)) } else { Ok(()) }
        });
        Box::pin(async move { result })
    }
}
