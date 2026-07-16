use crate::id::{
    CapabilityId, CapabilityProtocolId, Digest, EventId, LogicalTaskId, PayloadRef,
    SchemaVersion, SecurityLabel, Sequence,
};
use serde::{Deserialize, Serialize};

/// Logical timestamp for causal ordering within a journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LogicalTime(pub u64);

impl LogicalTime {
    pub const ZERO: Self = Self(0);

    pub fn advance(self) -> Self {
        Self(self.0 + 1)
    }
}

/// Canonical description of an effect operation for recording and replay validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationDescriptor {
    pub protocol: CapabilityProtocolId,
    pub kind: String,
    pub resource: Option<String>,
    pub input_digest: Option<Digest>,
}

impl OperationDescriptor {
    pub fn new(protocol: CapabilityProtocolId, kind: impl Into<String>) -> Self {
        Self {
            protocol,
            kind: kind.into(),
            resource: None,
            input_digest: None,
        }
    }

    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    pub fn with_input_digest(mut self, digest: Digest) -> Self {
        self.input_digest = Some(digest);
        self
    }
}

/// Phase of an operation lifecycle — a single request/response is insufficient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EventPhase {
    Requested,
    Accepted,
    Observed,
    Committed,
    Completed,
    Failed,
    Cancelled,
}

/// Event envelope for journal entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub schema_version: SchemaVersion,
    pub event_id: EventId,
    pub parent_id: Option<EventId>,
    pub task_id: LogicalTaskId,
    pub capability_id: CapabilityId,
    pub operation: OperationDescriptor,
    pub phase: EventPhase,
    pub logical_time: LogicalTime,
    pub sequence: Sequence,
    pub payload: PayloadRef,
    pub integrity: Digest,
    pub security_label: SecurityLabel,
}

impl EventEnvelope {
    pub fn builder(
        event_id: EventId,
        task_id: LogicalTaskId,
        capability_id: CapabilityId,
        operation: OperationDescriptor,
        phase: EventPhase,
    ) -> EventEnvelopeBuilder {
        EventEnvelopeBuilder {
            event_id,
            parent_id: None,
            task_id,
            capability_id,
            operation,
            phase,
            logical_time: LogicalTime::ZERO,
            sequence: Sequence(0),
            payload: PayloadRef::None,
            security_label: SecurityLabel::PUBLIC,
        }
    }
}

pub struct EventEnvelopeBuilder {
    event_id: EventId,
    parent_id: Option<EventId>,
    task_id: LogicalTaskId,
    capability_id: CapabilityId,
    operation: OperationDescriptor,
    phase: EventPhase,
    logical_time: LogicalTime,
    sequence: Sequence,
    payload: PayloadRef,
    security_label: SecurityLabel,
}

impl EventEnvelopeBuilder {
    pub fn parent_id(mut self, id: EventId) -> Self {
        self.parent_id = Some(id);
        self
    }

    pub fn logical_time(mut self, time: LogicalTime) -> Self {
        self.logical_time = time;
        self
    }

    pub fn sequence(mut self, seq: Sequence) -> Self {
        self.sequence = seq;
        self
    }

    pub fn payload(mut self, payload: PayloadRef) -> Self {
        self.payload = payload;
        self
    }

    pub fn security_label(mut self, label: SecurityLabel) -> Self {
        self.security_label = label;
        self
    }

    pub fn build(self) -> EventEnvelope {
        let mut envelope = EventEnvelope {
            schema_version: SchemaVersion::CURRENT,
            event_id: self.event_id,
            parent_id: self.parent_id,
            task_id: self.task_id,
            capability_id: self.capability_id,
            operation: self.operation,
            phase: self.phase,
            logical_time: self.logical_time,
            sequence: self.sequence,
            payload: self.payload,
            integrity: Digest::from_bytes([0; 32]),
            security_label: self.security_label,
        };
        envelope.integrity = compute_integrity(&envelope);
        envelope
    }
}

pub fn compute_integrity(envelope: &EventEnvelope) -> Digest {
    use sha2::{Digest as _, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(envelope.schema_version.0.to_le_bytes());
    hasher.update(envelope.event_id.0.to_le_bytes());
    if let Some(p) = envelope.parent_id {
        hasher.update(p.0.to_le_bytes());
    }
    hasher.update(envelope.task_id.0.to_le_bytes());
    hasher.update(envelope.capability_id.0.to_le_bytes());
    hasher.update(envelope.operation.kind.as_bytes());
    hasher.update(format!("{:?}", envelope.phase).as_bytes());
    hasher.update(envelope.logical_time.0.to_le_bytes());
    hasher.update(envelope.sequence.0.to_le_bytes());
    Digest::from_bytes(hasher.finalize().into())
}
