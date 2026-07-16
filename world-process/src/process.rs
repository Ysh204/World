use crate::error::ProcessError;
use bytes::Bytes;
use std::future::Future;

#[derive(Debug, Clone)]
pub struct SpawnOptions {
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

impl Default for SpawnOptions {
    fn default() -> Self {
        Self {
            args: Vec::new(),
            env: Vec::new(),
        }
    }
}

/// Process spawn capability with binary allowlist semantics.
pub trait ProcessSpawner: Send + Sync {
    type Child: ChildProcess;

    fn spawn(
        &self,
        binary: &str,
        options: SpawnOptions,
    ) -> impl Future<Output = Result<Self::Child, ProcessError>> + Send;
}

/// Handle to a spawned child process.
pub trait ChildProcess: Send {
    fn wait(&mut self) -> impl Future<Output = Result<i32, ProcessError>> + Send;

    fn stdout(&mut self) -> impl Future<Output = Result<Bytes, ProcessError>> + Send;

    fn kill(&mut self) -> impl Future<Output = Result<(), ProcessError>> + Send;
}

/// Allowlist-attenuated process spawner.
pub struct AllowedBinaries<S> {
    inner: S,
    binaries: Vec<String>,
}

impl<S: ProcessSpawner> AllowedBinaries<S> {
    pub fn new(inner: S, binaries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            inner,
            binaries: binaries.into_iter().map(|b| b.into()).collect(),
        }
    }
}

impl<S: ProcessSpawner> ProcessSpawner for AllowedBinaries<S> {
    type Child = S::Child;

    fn spawn(
        &self,
        binary: &str,
        options: SpawnOptions,
    ) -> impl Future<Output = Result<Self::Child, ProcessError>> + Send {
        let allowed = self.binaries.iter().any(|b| b == binary);
        async move {
            if !allowed {
                return Err(ProcessError::NotAllowed(binary.to_string()));
            }
            self.inner.spawn(binary, options).await
        }
    }
}
