//! Full stack: record to file journal, reload, replay.

use std::io::BufReader;
use world_core::id::{CapabilityId, LogicalTaskId};
use world_http::client::HttpClient;
use world_http::simulated::SimulatedHttpClient;
use world_record::file_journal::FileJournal;
use world_record::journal::Journal;
use world_record::layer::Record;
use world_record::writer::read_json_lines;
use world_replay::{ReplayHttpClient, ReplayMode};

#[tokio::test]
async fn file_journal_persists_and_replays() {
    let path = std::env::temp_dir().join(format!("world-test-{}.jsonl", std::process::id()));

    let journal = FileJournal::create(&path).unwrap();
    let inner = SimulatedHttpClient::new().stub_ok("https://example.com", &b"payload"[..]);
    let recorded = Record::new(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
    );
    recorded.get("https://example.com").await.unwrap();
    journal.flush().unwrap();

    let reloaded = FileJournal::open(&path).unwrap();
    assert_eq!(reloaded.len(), journal.len());

    let replay = ReplayHttpClient::new(reloaded.entries(), ReplayMode::Strict);
    let response = replay.get("https://example.com").await.unwrap();
    assert_eq!(&response.body[..], b"payload");

    let _ = std::fs::remove_file(&path);
}

#[test]
fn read_json_lines_from_buffer() {
    let journal = FileJournal::create(std::env::temp_dir().join("world-read-test.jsonl")).unwrap();
    world_record::writer::record_operation(
        journal.memory(),
        LogicalTaskId(1),
        CapabilityId(1),
        world_core::journal::OperationDescriptor::new(
            world_core::id::CapabilityProtocolId::HTTP_CLIENT,
            "ping",
        ),
        world_core::id::PayloadRef::None,
        world_core::determinism::DeterminismLevel::D1Observable,
    )
    .unwrap();
    journal.flush().unwrap();

    let file = std::fs::File::open(journal.path()).unwrap();
    let entries = read_json_lines(BufReader::new(file)).unwrap();
    assert_eq!(entries.len(), 1);
}
