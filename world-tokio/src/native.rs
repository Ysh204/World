use crate::clock::{SystemClock, TokioMonotonicClock};
use crate::fs::TokioDirectory;
use crate::http::TokioHttpClient;
use world_core::determinism::DeterminismLevel;
use world_fs::{AtomicFileWriter, AtomicWriter, DirectoryRead, FsError};
use world_http::HttpClient;
use world_random::RandomSource;
use world_random::SeededRandom;
use world_time::{MonotonicClock, WallClock};
use std::future::Future;
use std::path::PathBuf;

/// Native world bundling Tokio-backed capabilities for application ergonomics.
pub struct NativeWorld {
    pub clock: TokioMonotonicClock,
    pub wall: SystemClock,
    pub http: TokioHttpClient,
    pub data: Option<TokioDirectory>,
    pub random: SeededRandom,
}

impl NativeWorld {
    pub fn new() -> Self {
        Self {
            clock: TokioMonotonicClock,
            wall: SystemClock,
            http: TokioHttpClient::new(),
            data: None,
            random: SeededRandom::from_seed(rand_seed()),
        }
    }

    pub fn with_data_dir(mut self, path: impl Into<PathBuf>) -> Result<Self, FsError> {
        self.data = Some(TokioDirectory::new(path)?);
        Ok(self)
    }

    pub fn data(&self) -> Option<&TokioDirectory> {
        self.data.as_ref()
    }

    pub fn output(&self) -> Option<AtomicWriter<TokioDirectory>> {
        self.data.as_ref().map(|dir| AtomicWriter::new(dir.clone()))
    }

    pub fn determinism(&self) -> DeterminismLevel {
        DeterminismLevel::D0Uncontrolled
    }
}

impl Default for NativeWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn rand_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Application-defined world view for sync example.
pub trait SyncWorld {
    type Net: HttpClient;
    type Fs: DirectoryRead + AtomicFileWriter;
    type Clock: MonotonicClock;

    fn net(&self) -> &Self::Net;
    fn fs(&self) -> &Self::Fs;
    fn clock(&self) -> &Self::Clock;
}

/// Bundled capabilities for applications that prefer a world view.
pub struct SyncBundle<F, C, N> {
    pub fs: F,
    pub clock: C,
    pub net: N,
}

impl<F, C, N> SyncWorld for SyncBundle<F, C, N>
where
    N: HttpClient,
    F: DirectoryRead + AtomicFileWriter,
    C: MonotonicClock,
{
    type Net = N;
    type Fs = F;
    type Clock = C;

    fn net(&self) -> &Self::Net {
        &self.net
    }

    fn fs(&self) -> &Self::Fs {
        &self.fs
    }

    fn clock(&self) -> &Self::Clock {
        &self.clock
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("runtime error: {0}")]
    Runtime(String),
}

/// Run an application in the native Tokio execution domain.
pub async fn run_native<F, Fut, T>(app: F) -> Result<T, RunError>
where
    F: FnOnce(NativeWorld) -> Fut,
    Fut: Future<Output = T>,
{
    let world = NativeWorld::new();
    Ok(app(world).await)
}

/// World view for the synchronize example from the RFC.
pub trait SynchronizeWorld {
    type Clock: MonotonicClock;
    type Random: RandomSource;
    type Http: HttpClient;
    type Output: AtomicFileWriter;

    fn clock(&self) -> &Self::Clock;
    fn random(&mut self) -> &mut Self::Random;
    fn http(&self) -> &Self::Http;
    fn output(&self) -> &Self::Output;
}
