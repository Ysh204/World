//! Integration tests for HTTP record/replay roundtrip.

use world_http::{HttpClient, SimulatedHttpClient};
use world_record::layer::Record;
use world_replay::http::ReplayHttpClient;
use world_replay::mode::ReplayMode;
use world_core::id::{CapabilityId, LogicalTaskId};
use world_record::journal::InMemoryJournal;

#[tokio::test]
async fn record_and_strict_replay_roundtrip() {
    let journal = InMemoryJournal::new();
    let inner = SimulatedHttpClient::new().stub_ok("https://api.example.com/v1/status", b"ok");

    let recorded = Record::new(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
    );

    let live = recorded.get("https://api.example.com/v1/status").await.unwrap();
    assert_eq!(&live.body[..], b"ok");
    assert!(journal.len() >= 2);

    let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Strict);
    let replayed = replay.get("https://api.example.com/v1/status").await.unwrap();
    assert_eq!(live.body, replayed.body);
}

#[tokio::test]
async fn replay_rejects_mismatched_url() {
    let journal = InMemoryJournal::new();
    let inner = SimulatedHttpClient::new().stub_ok("https://api.example.com/a", b"a");

    let recorded = Record::new(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
    );
    recorded.get("https://api.example.com/a").await.unwrap();

    let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Strict);
    let err = replay.get("https://api.example.com/b").await.unwrap_err();
    assert!(err.to_string().contains("replay mismatch"));
}
