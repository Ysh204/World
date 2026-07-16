#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("binary not allowed: {0}")]
    NotAllowed(String),
    #[error("spawn failed: {0}")]
    SpawnFailed(String),
    #[error("process not found")]
    NotFound,
    #[error("{0}")]
    Other(String),
}
