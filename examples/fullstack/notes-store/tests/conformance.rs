#[tokio::test]
async fn memory_store_conforms() {
    notes_api::conformance::run(&notes_store::MemoryNotes::new().into_ref()).await;
}
