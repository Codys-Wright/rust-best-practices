//! The notes contract. Everything else depends on this crate and on nothing
//! that implements it, so an implementation can change without rebuilding
//! the UI, the client state or the other implementations.
//!
//! Dependencies: serde and thiserror. No runtime, no I/O, no UI framework.

use std::{future::Future, pin::Pin, sync::Arc};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoteId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewNote {
    pub title: String,
}

/// Every way a call can fail. Typed end to end: the UI matches on it, the
/// HTTP layer maps it to a status and back.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum NotesError {
    #[error("note {} not found", .0 .0)]
    NotFound(NoteId),
    #[error("{0}")]
    Rejected(String),
    #[error("the notes service is unavailable: {0}")]
    Unavailable(String),
}

pub const MAX_TITLE: usize = 120;

/// The rule both sides use: the client checks before an optimistic insert,
/// the server checks again before storing.
pub fn validate(input: &NewNote) -> Result<(), NotesError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(NotesError::Rejected("a note needs a title".into()));
    }
    if title.chars().count() > MAX_TITLE {
        return Err(NotesError::Rejected(format!("titles are at most {MAX_TITLE} characters")));
    }
    Ok(())
}

// ── the service ──────────────────────────────────────────────────────────

/// A boxed future, `Send` natively. In the browser nothing is `Send`
/// (reqwest's fetch futures aren't), so there it's dropped.
#[cfg(not(target_arch = "wasm32"))]
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
#[cfg(target_arch = "wasm32")]
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSendSync: Send + Sync {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + Sync + ?Sized> MaybeSendSync for T {}
#[cfg(target_arch = "wasm32")]
pub trait MaybeSendSync {}
#[cfg(target_arch = "wasm32")]
impl<T: ?Sized> MaybeSendSync for T {}

/// The notes service. Dyn-compatible (boxed futures) because services are
/// held as [`NotesRef`]: `async fn` in traits can't be `dyn`, on stable
/// 1.99.1 or nightly 2026-11-28.
pub trait Notes: MaybeSendSync {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Note>, NotesError>>;
    fn create(&self, input: NewNote) -> BoxFuture<'_, Result<Note, NotesError>>;
    fn set_done(&self, id: NoteId, done: bool) -> BoxFuture<'_, Result<Note, NotesError>>;
    fn delete(&self, id: NoteId) -> BoxFuture<'_, Result<(), NotesError>>;
}

/// The handle everything holds.
pub type NotesRef = Arc<dyn Notes>;

/// The HTTP paths, shared by the server and client adapters.
pub mod wire {
    pub const NOTES: &str = "/api/notes";
}

#[cfg(feature = "conformance")]
pub mod conformance;
