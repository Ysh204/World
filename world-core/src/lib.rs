//! # world-core
//!
//! Stable vocabulary for explicit, composable capabilities and observable effects.
//!
//! This crate contains no runtime adapters, no Tokio dependency, and no OS-specific code.
//! It defines the contracts that capability protocols, journals, and execution domains share.

pub mod cancellation;
pub mod capability;
pub mod determinism;
pub mod error;
pub mod id;
pub mod journal;
pub mod layer;
pub mod path;
pub mod revocable;

pub use cancellation::{CancellationClass, CancellationPolicy};
pub use capability::{CapabilityProtocol, ProtocolVersion};
pub use determinism::DeterminismLevel;
pub use error::{RecordedError, Retryability, WorldErrorDomain};
pub use id::{
    CapabilityId, CapabilityProtocolId, Digest, EventId, LogicalTaskId, OperationKind,
    PayloadRef, ResourceId, SchemaVersion, SecurityLabel, Sequence,
};
pub use journal::{EventEnvelope, EventPhase, LogicalTime, OperationDescriptor};
pub use layer::LayerOrder;
pub use path::RelativePath;
pub use revocable::{Revocable, RevocationError, Revoker};
