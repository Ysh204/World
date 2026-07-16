//! End-to-end record and replay integration test.

use world_core::id::{CapabilityId, LogicalTaskId};
use world_http::HttpClient;
use world_http::SimulatedHttpClient;
use world_journal::{run_recorded, ReplayHttpClient, ReplayMode};
use world_record::journal::InMemoryJournal;

#[tokio::test]
async fn journal_run_recorded_and_replay() {
    let journal = InMemoryJournal::new();
    let inner = SimulatedHttpClient::new().stub_ok("https://example.com/data", b"payload");

    let outcome = run_recorded(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
        |client| async move { client.get("https://example.com/data").await.unwrap() },
    )
    .await;

    assert_eq!(&outcome.value.body[..], b"payload");

    let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Strict);
    let replayed = replay.get("https://example.com/data").await.unwrap();
    assert_eq!(outcome.value.body, replayed.body);
}
