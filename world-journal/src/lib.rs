//! # world-journal
//!
//! Facade over effect recording, replay, and simulation.
//!
//! ```text
//! world-journal
//! ├── world-record   — event capture and journal writers
//! ├── world-replay   — strict, causal, and hybrid replay
//! └── world-sim      — deterministic simulation
//! ```

pub use world_record as record;
pub use world_replay as replay;
pub use world_sim as sim;

mod run;

pub use run::{run_recorded, RecordedOutcome};

pub use world_core::{
    determinism::DeterminismLevel,
    id::{CapabilityId, EventId, LogicalTaskId},
    journal::{EventEnvelope, EventPhase},
};

pub use world_record::{
    blob::{BlobStore, digest_bytes},
    file_journal::FileJournal,
    journal::{InMemoryJournal, Journal, JournalEntry},
    layer::Record,
    writer::{read_json_lines, JsonJournalWriter, JournalWriter},
};

pub use world_replay::{
    error::{ReplayError, ReplayMismatch},
    fs::ReplayDirectoryRead,
    http::ReplayHttpClient,
    mode::ReplayMode,
    world::{HybridReplayBuilder, HybridReplayWorld, ReplayWorld},
};

pub use world_sim::{
    domain::ExecutionDomain,
    fault::FaultPolicy,
    fault_http::FaultHttpClient,
    run::{run_simulated, SimulatedOutcome},
    scope::{ScopedTask, TaskScope},
    simulation::{DiskModel, NetworkModel, Simulation, SimulationBuilder},
};
