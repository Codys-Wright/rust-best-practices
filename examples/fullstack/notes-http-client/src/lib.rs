//! `Notes` over HTTP. The UI holds a `NotesRef` and never knows whether this
//! or an in-process store is behind it.

use std::sync::Arc;

use notes_api::{BoxFuture, NewNote, Note, NoteId, Notes, NotesError, NotesRef, wire};
use serde::de::DeserializeOwned;

pub struct HttpNotes {
    base: String,
    http: reqwest::Client,
}

impl HttpNotes {
    /// `origin` like `http://127.0.0.1:8080` (reqwest needs an absolute URL,
    /// in the browser too).
    pub fn new(origin: impl Into<String>) -> Self {
        Self { base: format!("{}{}", origin.into().trim_end_matches('/'), wire::NOTES), http: reqwest::Client::new() }
    }

    pub fn into_ref(self) -> NotesRef {
        Arc::new(self)
    }
}

fn unavailable(e: reqwest::Error) -> NotesError {
    NotesError::Unavailable(e.to_string())
}

/// A success body as `T`; any other status carries a `NotesError` as JSON.
async fn decode<T: DeserializeOwned>(response: Result<reqwest::Response, reqwest::Error>) -> Result<T, NotesError> {
    let response = response.map_err(unavailable)?;
    if response.status().is_success() {
        response.json::<T>().await.map_err(unavailable)
    } else {
        Err(response.json::<NotesError>().await.map_err(unavailable)?)
    }
}

impl Notes for HttpNotes {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Note>, NotesError>> {
        Box::pin(async move { decode(self.http.get(&self.base).send().await).await })
    }

    fn create(&self, input: NewNote) -> BoxFuture<'_, Result<Note, NotesError>> {
        Box::pin(async move { decode(self.http.post(&self.base).json(&input).send().await).await })
    }

    fn set_done(&self, id: NoteId, done: bool) -> BoxFuture<'_, Result<Note, NotesError>> {
        let url = format!("{}/{}/done", self.base, id.0);
        Box::pin(async move { decode(self.http.put(url).json(&done).send().await).await })
    }

    fn delete(&self, id: NoteId) -> BoxFuture<'_, Result<(), NotesError>> {
        let url = format!("{}/{}", self.base, id.0);
        Box::pin(async move { decode(self.http.delete(url).send().await).await })
    }
}
