//! Deterministic simulation — generates possible histories from models and choices.

mod domain;
mod fault;
mod fault_http;
mod run;
mod scope;
mod simulation;

pub use domain::ExecutionDomain;
pub use fault::FaultPolicy;
pub use fault_http::FaultHttpClient;
pub use run::{run_simulated, SimulatedOutcome};
pub use scope::{ScopedTask, TaskScope};
pub use simulation::{DiskModel, NetworkModel, Simulation, SimulationBuilder};
