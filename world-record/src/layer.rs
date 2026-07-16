use crate::journal::{Journal, JournalEntry};
use world_core::determinism::DeterminismLevel;
use world_core::id::CapabilityProtocolId;
use world_core::journal::{EventPhase, OperationDescriptor};
use world_core::id::{CapabilityId, EventId, LogicalTaskId, PayloadRef, SecurityLabel};
use world_core::layer::Layer;
use world_fs::{DirectoryRead, DirectoryWrite, WriteOptions, WriteOutcome};
use world_http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use bytes::Bytes;
use world_core::path::RelativePath;

/// Recording layer wrapper — composable with other layers.
pub struct RecordLayer<I, J: Journal> {
    inner: I,
    journal: J,
    task_id: LogicalTaskId,
    capability_id: CapabilityId,
    determinism: DeterminismLevel,
}

impl<I, J: Journal> RecordLayer<I, J> {
    pub fn new(
        inner: I,
        journal: J,
        task_id: LogicalTaskId,
        capability_id: CapabilityId,
        determinism: DeterminismLevel,
    ) -> Self {
        Self {
            inner,
            journal,
            task_id,
            capability_id,
            determinism,
        }
    }
}

impl<I, J: Journal> Layer for RecordLayer<I, J> {
    type Inner = I;

    fn inner(&self) -> &Self::Inner {
        &self.inner
    }
}

/// Convenience constructor matching RFC: `Record::new(real_client, journal)`.
pub struct Record;

impl Record {
    pub fn new<I, J: Journal>(
        inner: I,
        journal: J,
        task_id: LogicalTaskId,
        capability_id: CapabilityId,
    ) -> RecordLayer<I, J> {
        RecordLayer::new(
            inner,
            journal,
            task_id,
            capability_id,
            DeterminismLevel::D1Observable,
        )
    }
}

impl<I, J: Journal + Clone> HttpClient for RecordLayer<I, J>
where
    I: HttpClient,
{
    async fn request(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let url = request.url.clone();
        let operation = OperationDescriptor::new(CapabilityProtocolId::HTTP_CLIENT, "request")
            .with_resource(url.clone());
        let _ = self.record_event(
            operation,
            PayloadRef::Inline(url.into_bytes()),
            EventPhase::Requested,
        );

        let response = self.inner.request(request).await;

        match &response {
            Ok(resp) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::HTTP_CLIENT, "response")
                    .with_resource(resp.status.to_string());
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(resp.body.to_vec()),
                    EventPhase::Observed,
                );
            }
            Err(e) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::HTTP_CLIENT, "error");
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(e.to_string().into_bytes()),
                    EventPhase::Failed,
                );
            }
        }

        response
    }
}

impl<I, J: Journal + Clone> RecordLayer<I, J> {
    fn record_event(
        &self,
        operation: OperationDescriptor,
        payload: PayloadRef,
        phase: EventPhase,
    ) -> Result<EventId, crate::journal::JournalError> {
        let journal = &self.journal;
        let event_id = EventId(journal.len() as u64 + 1);
        let envelope = world_core::journal::EventEnvelope::builder(
            event_id,
            self.task_id,
            self.capability_id,
            operation,
            phase,
        )
        .payload(payload)
        .security_label(SecurityLabel::PUBLIC)
        .build();
        journal.append(JournalEntry {
            envelope,
            determinism: self.determinism,
        })
    }
}

impl<I, J: Journal + Clone> DirectoryRead for RecordLayer<I, J>
where
    I: DirectoryRead,
{
    type Error = I::Error;

    async fn read(&self, path: &RelativePath) -> Result<Bytes, Self::Error> {
        let operation = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_READ, "read")
            .with_resource(path.to_string());
        let _ = self.record_event(operation, PayloadRef::None, EventPhase::Requested);

        let result = self.inner.read(path).await;

        match &result {
            Ok(bytes) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_READ, "read");
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(bytes.to_vec()),
                    EventPhase::Observed,
                );
            }
            Err(e) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_READ, "error");
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(e.to_string().into_bytes()),
                    EventPhase::Failed,
                );
            }
        }

        result
    }
}

impl<I, J: Journal + Clone> DirectoryWrite for RecordLayer<I, J>
where
    I: DirectoryWrite,
{
    type Error = I::Error;

    async fn write(
        &self,
        path: &RelativePath,
        bytes: &[u8],
        options: WriteOptions,
    ) -> Result<WriteOutcome, Self::Error> {
        let operation = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_WRITE, "write")
            .with_resource(path.to_string());
        let _ = self.record_event(operation, PayloadRef::None, EventPhase::Requested);

        let result = self.inner.write(path, bytes, options).await;

        match &result {
            Ok(outcome) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_WRITE, "write")
                    .with_resource(format!("{}:{}", path, outcome.bytes_written));
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(bytes.to_vec()),
                    EventPhase::Committed,
                );
            }
            Err(e) => {
                let op = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_WRITE, "error");
                let _ = self.record_event(
                    op,
                    PayloadRef::Inline(e.to_string().into_bytes()),
                    EventPhase::Failed,
                );
            }
        }

        result
    }

    async fn remove(&self, path: &RelativePath) -> Result<(), Self::Error> {
        let operation = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_WRITE, "remove")
            .with_resource(path.to_string());
        let _ = self.record_event(operation, PayloadRef::None, EventPhase::Requested);
        let result = self.inner.remove(path).await;
        if result.is_ok() {
            let op = OperationDescriptor::new(CapabilityProtocolId::DIRECTORY_WRITE, "remove");
            let _ = self.record_event(op, PayloadRef::None, EventPhase::Completed);
        }
        result
    }
}

pub type RecordHttpClient<I, J> = RecordLayer<I, J>;
