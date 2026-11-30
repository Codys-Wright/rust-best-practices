//! The server's composition root: pick the store, wrap it, serve it.
//!
//!   NOTES_BIND        address to listen on (default 127.0.0.1:8080)
//!   NOTES_LATENCY_MS  delay every call, to watch the optimistic UI (default 600)
//!   NOTES_DIST        the built web app to serve at / (see README)

use std::time::Duration;

use notes_api::{BoxFuture, NewNote, Note, NoteId, Notes, NotesError, NotesRef};

/// A decorator service: any `Notes`, slower. Wrapping at the root is how
/// cross-cutting behaviour (latency, retries, metrics, auth) is added
/// without touching the store or the UI.
struct Slow {
    inner: NotesRef,
    delay: Duration,
}

impl Slow {
    fn call<'a, T: Send + 'a>(&'a self, f: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        Box::pin(async move {
            tokio::time::sleep(self.delay).await;
            f.await
        })
    }
}

impl Notes for Slow {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Note>, NotesError>> {
        self.call(self.inner.list())
    }
    fn create(&self, input: NewNote) -> BoxFuture<'_, Result<Note, NotesError>> {
        self.call(self.inner.create(input))
    }
    fn set_done(&self, id: NoteId, done: bool) -> BoxFuture<'_, Result<Note, NotesError>> {
        self.call(self.inner.set_done(id, done))
    }
    fn delete(&self, id: NoteId) -> BoxFuture<'_, Result<(), NotesError>> {
        self.call(self.inner.delete(id))
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let bind = std::env::var("NOTES_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let delay = std::env::var("NOTES_LATENCY_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(600);
    let dist = std::env::var("NOTES_DIST").ok();

    let store = notes_store::MemoryNotes::refusing("fail").into_ref();
    let notes: NotesRef = std::sync::Arc::new(Slow { inner: store, delay: Duration::from_millis(delay) });

    let mut app = notes_http_server::router(notes);
    if let Some(dist) = &dist {
        app = app.fallback_service(tower_http::services::ServeDir::new(dist));
    }

    let listener = tokio::net::TcpListener::bind(&bind).await?;
    println!("notes on http://{} ({delay} ms latency{})", listener.local_addr()?,
        if dist.is_some() { ", serving the web app" } else { ", API only" });
    axum::serve(listener, app).await
}
