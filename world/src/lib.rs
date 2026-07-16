//! # World
//!
//! **World is a protocol for explicit, composable capabilities and observable effects —
//! not one universal trait.**
//!
//! Applications receive only the capabilities they need. A world assembles, governs,
//! records, and executes those capabilities.
//!
//! ## Quick start
//!
//! ```ignore
//! use world::prelude::*;
//!
//! async fn sync(
//!     net: &impl HttpClient,
//!     fs: &impl AtomicFileWriter,
//!     clock: &impl MonotonicClock,
//! ) -> Result<(), Box<dyn std::error::Error>> {
//!     let response = net.get("https://example.com/data").await?;
//!     fs.replace(&RelativePath::new("out.bin")?, response.body().clone()).await?;
//!     clock.sleep(Duration::from_millis(100)).await;
//!     Ok(())
//! }
//! ```
//!
//! See the [architecture RFC](https://github.com/world-rs/world) for design rationale.

pub mod prelude;

pub use world_core as core;

#[cfg(feature = "time")]
pub use world_time as time;
#[cfg(feature = "random")]
pub use world_random as random;
#[cfg(feature = "fs")]
pub use world_fs as fs;
#[cfg(feature = "net")]
pub use world_net as net;
#[cfg(feature = "http")]
pub use world_http as http;
#[cfg(feature = "env")]
pub use world_env as env;
#[cfg(feature = "process")]
pub use world_process as process;
#[cfg(feature = "record")]
pub use world_record as record;
#[cfg(feature = "replay")]
pub use world_replay as replay;
#[cfg(feature = "sim")]
pub use world_sim as sim;
#[cfg(feature = "journal")]
pub use world_journal as journal;
#[cfg(feature = "tokio")]
pub use world_tokio as tokio;
#[cfg(feature = "macros")]
pub use world_macros as macros;
#[cfg(feature = "test")]
pub use world_test as test;
