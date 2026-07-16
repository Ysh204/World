//! Process capability protocols — spawn is an explicit effect.

mod error;
mod process;
mod protocol;
mod simulated;

pub use error::ProcessError;
pub use process::{ChildProcess, ProcessSpawner, SpawnOptions};
pub use protocol::ProcessSpawnProtocol;
pub use simulated::SimulatedProcessSpawner;
