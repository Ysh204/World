use world_core::determinism::DeterminismLevel;
use world_core::id::{CapabilityId, LogicalTaskId};
use world_http::HttpClient;
use world_record::journal::{InMemoryJournal, Journal};
use world_record::layer::Record;
use std::future::Future;

/// Outcome of a recorded execution.
#[derive(Debug)]
pub struct RecordedOutcome<T, J> {
    pub value: T,
    pub journal: J,
    pub determinism: DeterminismLevel,
}

/// Run an application with a recorded HTTP client, returning the journal.
///
/// Matches the RFC composition-root pattern:
///
/// ```ignore
/// run_recorded(app, real_client, InMemoryJournal::new()).await?;
/// ```
pub async fn run_recorded<F, Fut, T, I, J>(
    inner: I,
    journal: J,
    task_id: LogicalTaskId,
    capability_id: CapabilityId,
    app: F,
) -> RecordedOutcome<T, J>
where
    F: FnOnce(RecordLayerHttp<I, J>) -> Fut,
    Fut: Future<Output = T>,
    I: HttpClient,
    J: Journal + Clone,
{
    let client = Record::new(inner, journal.clone(), task_id, capability_id);
    let value = app(client).await;
    RecordedOutcome {
        value,
        journal,
        determinism: DeterminismLevel::D1Observable,
    }
}

/// Type alias for the recorded HTTP client layer.
pub type RecordLayerHttp<I, J> = world_record::layer::RecordLayer<I, J>;

#[cfg(test)]
mod tests {
    use super::*;
    use world_http::SimulatedHttpClient;

    #[tokio::test]
    async fn run_recorded_captures_http() {
        let journal = InMemoryJournal::new();
        let inner = SimulatedHttpClient::new().stub_ok("https://example.com", b"data");

        let outcome = run_recorded(
            inner,
            journal.clone(),
            LogicalTaskId(1),
            CapabilityId(1),
            |client| async move {
                client.get("https://example.com").await.unwrap()
            },
        )
        .await;

        assert_eq!(&outcome.value.body[..], b"data");
        assert!(journal.len() >= 2);
        assert_eq!(outcome.determinism, DeterminismLevel::D1Observable);
    }
}
