//! Serve any `NotesRef` over HTTP+JSON. This adapter knows the contract and
//! axum, and nothing about which store is behind the handle.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, put},
};
use notes_api::{NewNote, NoteId, NotesError, NotesRef, wire};

pub fn router(notes: NotesRef) -> Router {
    Router::new()
        .route(wire::NOTES, get(list).post(create))
        .route(&format!("{}/{{id}}", wire::NOTES), axum::routing::delete(delete))
        .route(&format!("{}/{{id}}/done", wire::NOTES), put(set_done))
        .with_state(notes)
}

/// A `NotesError` as a status code plus the error itself as JSON, so the
/// client gets the same typed error back.
struct ApiError(NotesError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            NotesError::NotFound(_) => StatusCode::NOT_FOUND,
            NotesError::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            NotesError::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        };
        (status, Json(self.0)).into_response()
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

async fn list(State(notes): State<NotesRef>) -> ApiResult<Vec<notes_api::Note>> {
    notes.list().await.map(Json).map_err(ApiError)
}

async fn create(State(notes): State<NotesRef>, Json(input): Json<NewNote>) -> ApiResult<notes_api::Note> {
    notes.create(input).await.map(Json).map_err(ApiError)
}

async fn set_done(
    State(notes): State<NotesRef>,
    Path(id): Path<u64>,
    Json(done): Json<bool>,
) -> ApiResult<notes_api::Note> {
    notes.set_done(NoteId(id), done).await.map(Json).map_err(ApiError)
}

async fn delete(State(notes): State<NotesRef>, Path(id): Path<u64>) -> ApiResult<()> {
    notes.delete(NoteId(id)).await.map(Json).map_err(ApiError)
}
