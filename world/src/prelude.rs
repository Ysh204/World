//! Commonly used World types and traits.

pub use world_core::{
    determinism::DeterminismLevel,
    journal::{EventEnvelope, EventPhase},
    path::RelativePath,
    CapabilityId, CapabilityProtocolId, EventId, LogicalTaskId,
};

#[cfg(feature = "time")]
pub use world_time::{MonotonicClock, MonotonicInstant, WallClock};

#[cfg(feature = "random")]
pub use world_random::{RandomSource, SeededRandom};

#[cfg(feature = "fs")]
pub use world_fs::{
    AtomicFileWriter, DirectoryRead, DirectoryWrite, MemoryDirectory, ReadOnlyDir,
    SubDirectory, WriteOptions,
};

#[cfg(feature = "net")]
pub use world_net::SimulatedDns;

#[cfg(feature = "record")]
pub use world_record::{BlobStore, FileJournal};

#[cfg(feature = "replay")]
pub use world_replay::ReplayDirectoryRead;

#[cfg(feature = "http")]
pub use world_http::{HttpClient, HttpRequest, HttpResponse};

#[cfg(feature = "record")]
pub use world_record::{InMemoryJournal, Journal, Record};

#[cfg(feature = "replay")]
pub use world_replay::{ReplayHttpClient, ReplayMode, ReplayWorld};

#[cfg(feature = "sim")]
pub use world_sim::{run_simulated, FaultHttpClient, Simulation};

#[cfg(feature = "journal")]
pub use world_journal::{run_recorded, RecordedOutcome};

#[cfg(feature = "tokio")]
pub use world_tokio::{run_native, NativeWorld};

#[cfg(feature = "macros")]
pub use world_macros::WorldView;
