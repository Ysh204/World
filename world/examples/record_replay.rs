//! Record an HTTP interaction and replay it with request validation.

use world::prelude::*;
use world_http::SimulatedHttpClient;
use world_record::Record;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let journal = InMemoryJournal::new();
    let inner = SimulatedHttpClient::new().stub_ok("https://api.example.com/v1/status", b"ok");

    let recorded = Record::new(
        inner,
        journal.clone(),
        LogicalTaskId(1),
        CapabilityId(1),
    );

    let live_response = recorded.get("https://api.example.com/v1/status").await?;
    println!("live: {} {}", live_response.status, live_response.body.len());
    println!("recorded {} events", journal.len());

    let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Strict);
    let replayed = replay.get("https://api.example.com/v1/status").await?;
    println!("replay: {} {}", replayed.status, replayed.body.len());

    assert_eq!(live_response.body, replayed.body);

    Ok(())
}
