//! The same conformance suite as the store, now through a real server and
//! the HTTP client: proves the adapters lose nothing, errors included.

#[tokio::test]
async fn http_client_conforms_against_a_real_server() {
    let store = notes_store::MemoryNotes::new().into_ref();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, notes_http_server::router(store)).await.unwrap() });

    let client = notes_http_client::HttpNotes::new(format!("http://{addr}")).into_ref();
    notes_api::conformance::run(&client).await;
}

#[tokio::test]
async fn an_unreachable_server_is_unavailable_not_a_panic() {
    let client = notes_http_client::HttpNotes::new("http://127.0.0.1:9").into_ref();
    assert!(matches!(client.list().await, Err(notes_api::NotesError::Unavailable(_))));
}
