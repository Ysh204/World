//! Causal replay allows matching requests out of strict linear order.

use world_core::id::{CapabilityId, LogicalTaskId};
use world_http::client::HttpClient;
use world_http::simulated::SimulatedHttpClient;
use world_record::layer::Record;
use world_record::journal::InMemoryJournal;
use world_replay::http::ReplayHttpClient;
use world_replay::mode::ReplayMode;

#[tokio::test]
async fn causal_replay_finds_request_by_url() {
    let journal = InMemoryJournal::new();
    let inner = SimulatedHttpClient::new()
        .stub_ok("https://a.example.com", &b"a"[..])
        .stub_ok("https://b.example.com", &b"b"[..]);

    let recorded = Record::new(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
    );

    recorded.get("https://a.example.com").await.unwrap();
    recorded.get("https://b.example.com").await.unwrap();

    let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Causal);
    let b = replay.get("https://b.example.com").await.unwrap();
    assert_eq!(&b.body[..], b"b");
}
