//! Client state for notes, with optimistic updates.
//!
//! The model: **what the server last confirmed** (`saved`) plus **the edits
//! still in flight** (`pending`, in the order they were made). What the
//! screen shows is always computed: `saved` with each pending edit applied
//! on top ([`NotesState::rows`]).
//!
//! That one decision gives you the hard parts for free:
//!
//! - **Instant feedback.** Starting an edit adds a pending op; the next
//!   render shows it.
//! - **Rollback without undo code.** A failed edit is dropped from
//!   `pending`; the view goes back to what the server says. Nothing has to
//!   be reversed by hand.
//! - **Reloads don't lose in-flight edits.** A fresh list replaces `saved`;
//!   pending ops still apply on top.
//! - **Overlapping edits.** Each op settles on its own, in any order.
//!
//! No Dioxus, no async, no I/O: the UI calls `begin_*` before a request and
//! [`NotesState::settle`] after it. So this logic is tested with plain
//! `cargo test -p notes-state` in a second or two, and the same state
//! could drive another UI framework.

use notes_api::{NewNote, Note, NoteId, NotesError};

/// One in-flight edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpId(u64);

/// A row on screen. `Key::Pending` rows don't exist on the server yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Saved(NoteId),
    Pending(OpId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStatus {
    /// Confirmed by the server.
    Saved,
    /// Created here, the server hasn't answered yet.
    Creating,
    /// Changed here (done toggled), the server hasn't answered yet.
    Saving,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: Key,
    pub title: String,
    pub done: bool,
    pub status: RowStatus,
}

impl Row {
    /// Only confirmed rows can be edited: a row still being created has no
    /// server id to send.
    pub fn editable(&self) -> bool {
        self.status == RowStatus::Saved
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Edit {
    Create(NewNote),
    SetDone(NoteId, bool),
    Delete(NoteId),
}

/// What the server said a settled op did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Created(Note),
    Updated(Note),
    Deleted(NoteId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    NotLoaded,
    Loading,
    Loaded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotesState {
    saved: Vec<Note>,
    pending: Vec<(OpId, Edit)>,
    next_op: u64,
    load: Load,
    errors: Vec<NotesError>,
}

impl Default for NotesState {
    fn default() -> Self {
        Self { saved: Vec::new(), pending: Vec::new(), next_op: 0, load: Load::NotLoaded, errors: Vec::new() }
    }
}

impl NotesState {
    // ── reading ─────────────────────────────────────────────────────────

    /// What the screen shows: the server's notes with every pending edit
    /// applied, in order.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = self
            .saved
            .iter()
            .map(|n| Row { key: Key::Saved(n.id), title: n.title.clone(), done: n.done, status: RowStatus::Saved })
            .collect();
        for (op, edit) in &self.pending {
            match edit {
                Edit::Create(input) => rows.push(Row {
                    key: Key::Pending(*op),
                    title: input.title.trim().to_owned(),
                    done: false,
                    status: RowStatus::Creating,
                }),
                Edit::SetDone(id, done) => {
                    if let Some(row) = rows.iter_mut().find(|r| r.key == Key::Saved(*id)) {
                        row.done = *done;
                        row.status = RowStatus::Saving;
                    }
                }
                Edit::Delete(id) => rows.retain(|r| r.key != Key::Saved(*id)),
            }
        }
        rows
    }

    pub fn load_state(&self) -> Load {
        self.load
    }

    pub fn errors(&self) -> &[NotesError] {
        &self.errors
    }

    pub fn in_flight(&self) -> usize {
        self.pending.len()
    }

    // ── loading ─────────────────────────────────────────────────────────

    pub fn begin_load(&mut self) {
        self.load = Load::Loading;
    }

    /// Replace what the server confirmed. Pending edits are kept and still
    /// apply on top.
    pub fn loaded(&mut self, result: Result<Vec<Note>, NotesError>) {
        match result {
            Ok(notes) => {
                self.saved = notes;
                self.load = Load::Loaded;
            }
            Err(e) => {
                self.load = Load::NotLoaded;
                self.errors.push(e);
            }
        }
    }

    // ── optimistic edits ────────────────────────────────────────────────

    /// Check the input with the contract's own rule, then show the note at
    /// once. On invalid input nothing is sent and the error is shown.
    pub fn begin_create(&mut self, input: NewNote) -> Result<OpId, NotesError> {
        if let Err(e) = notes_api::validate(&input) {
            self.errors.push(e.clone());
            return Err(e);
        }
        Ok(self.push(Edit::Create(input)))
    }

    pub fn begin_set_done(&mut self, id: NoteId, done: bool) -> OpId {
        self.push(Edit::SetDone(id, done))
    }

    pub fn begin_delete(&mut self, id: NoteId) -> OpId {
        self.push(Edit::Delete(id))
    }

    /// The server answered `op`. On success its change is applied to what
    /// the server confirmed; either way the pending edit goes away, so a
    /// failure rolls the view back by itself.
    pub fn settle(&mut self, op: OpId, outcome: Result<Change, NotesError>) {
        self.pending.retain(|(id, _)| *id != op);
        match outcome {
            Ok(Change::Created(note)) => self.saved.push(note),
            Ok(Change::Updated(note)) => match self.saved.iter_mut().find(|n| n.id == note.id) {
                Some(slot) => *slot = note,
                None => self.saved.push(note),
            },
            Ok(Change::Deleted(id)) => self.saved.retain(|n| n.id != id),
            Err(e) => self.errors.push(e),
        }
    }

    pub fn dismiss_error(&mut self, index: usize) {
        if index < self.errors.len() {
            self.errors.remove(index);
        }
    }

    fn push(&mut self, edit: Edit) -> OpId {
        let op = OpId(self.next_op);
        self.next_op += 1;
        self.pending.push((op, edit));
        op
    }
}

/// Settle helpers that keep the `Change` bookkeeping out of the UI.
impl NotesState {
    pub fn settle_create(&mut self, op: OpId, result: Result<Note, NotesError>) {
        self.settle(op, result.map(Change::Created));
    }

    pub fn settle_set_done(&mut self, op: OpId, result: Result<Note, NotesError>) {
        self.settle(op, result.map(Change::Updated));
    }

    /// A delete the server says was already gone counts as done.
    pub fn settle_delete(&mut self, op: OpId, id: NoteId, result: Result<(), NotesError>) {
        let outcome = match result {
            Ok(()) | Err(NotesError::NotFound(_)) => Ok(Change::Deleted(id)),
            Err(e) => Err(e),
        };
        self.settle(op, outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u64, title: &str) -> Note {
        Note { id: NoteId(id), title: title.into(), done: false }
    }

    fn loaded(notes: Vec<Note>) -> NotesState {
        let mut s = NotesState::default();
        s.begin_load();
        s.loaded(Ok(notes));
        s
    }

    fn titles(s: &NotesState) -> Vec<(String, RowStatus)> {
        s.rows().into_iter().map(|r| (r.title, r.status)).collect()
    }

    #[test]
    fn a_new_note_shows_before_the_server_answers() {
        let mut s = loaded(vec![note(1, "a")]);
        s.begin_create(NewNote { title: " b ".into() }).unwrap();
        assert_eq!(titles(&s), [("a".into(), RowStatus::Saved), ("b".into(), RowStatus::Creating)]);
    }

    #[test]
    fn confirming_a_create_swaps_in_the_server_note() {
        let mut s = loaded(vec![]);
        let op = s.begin_create(NewNote { title: "b".into() }).unwrap();
        s.settle_create(op, Ok(note(7, "b")));
        let rows = s.rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].key, Key::Saved(NoteId(7)));
        assert_eq!(rows[0].status, RowStatus::Saved);
        assert_eq!(s.in_flight(), 0);
    }

    #[test]
    fn a_failed_create_disappears_and_reports_why() {
        let mut s = loaded(vec![note(1, "a")]);
        let op = s.begin_create(NewNote { title: "b".into() }).unwrap();
        s.settle_create(op, Err(NotesError::Rejected("no".into())));
        assert_eq!(titles(&s), [("a".into(), RowStatus::Saved)]);
        assert_eq!(s.errors(), [NotesError::Rejected("no".into())]);
    }

    #[test]
    fn invalid_input_is_never_sent() {
        let mut s = loaded(vec![]);
        assert!(s.begin_create(NewNote { title: "   ".into() }).is_err());
        assert_eq!(s.in_flight(), 0);
        assert!(s.rows().is_empty());
        assert_eq!(s.errors().len(), 1);
    }

    #[test]
    fn a_delete_hides_at_once_and_comes_back_if_it_fails() {
        let mut s = loaded(vec![note(1, "a"), note(2, "b")]);
        let op = s.begin_delete(NoteId(1));
        assert_eq!(titles(&s), [("b".into(), RowStatus::Saved)]);
        s.settle_delete(op, NoteId(1), Err(NotesError::Unavailable("offline".into())));
        assert_eq!(titles(&s), [("a".into(), RowStatus::Saved), ("b".into(), RowStatus::Saved)]);
    }

    #[test]
    fn deleting_something_already_gone_counts_as_done() {
        let mut s = loaded(vec![note(1, "a")]);
        let op = s.begin_delete(NoteId(1));
        s.settle_delete(op, NoteId(1), Err(NotesError::NotFound(NoteId(1))));
        assert!(s.rows().is_empty());
        assert!(s.errors().is_empty());
    }

    #[test]
    fn a_toggle_shows_as_saving_then_saved() {
        let mut s = loaded(vec![note(1, "a")]);
        let op = s.begin_set_done(NoteId(1), true);
        let row = &s.rows()[0];
        assert!(row.done && row.status == RowStatus::Saving && !row.editable());
        s.settle_set_done(op, Ok(Note { done: true, ..note(1, "a") }));
        let row = &s.rows()[0];
        assert!(row.done && row.status == RowStatus::Saved);
    }

    #[test]
    fn edits_settle_independently_in_any_order() {
        let mut s = loaded(vec![note(1, "a")]);
        let first = s.begin_create(NewNote { title: "b".into() }).unwrap();
        let second = s.begin_create(NewNote { title: "c".into() }).unwrap();
        s.settle_create(second, Ok(note(3, "c")));
        assert_eq!(
            titles(&s),
            [("a".into(), RowStatus::Saved), ("c".into(), RowStatus::Saved), ("b".into(), RowStatus::Creating)]
        );
        s.settle_create(first, Err(NotesError::Unavailable("x".into())));
        assert_eq!(titles(&s), [("a".into(), RowStatus::Saved), ("c".into(), RowStatus::Saved)]);
    }

    #[test]
    fn a_reload_keeps_edits_still_in_flight() {
        let mut s = loaded(vec![note(1, "a")]);
        s.begin_create(NewNote { title: "b".into() }).unwrap();
        s.begin_delete(NoteId(1));
        s.loaded(Ok(vec![note(1, "a"), note(2, "from another device")]));
        assert_eq!(
            titles(&s),
            [("from another device".into(), RowStatus::Saved), ("b".into(), RowStatus::Creating)]
        );
    }
}
