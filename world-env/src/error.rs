#[derive(Debug, thiserror::Error)]
pub enum EnvError {
    #[error("variable not found: {0}")]
    NotFound(String),
    #[error("permission denied")]
    PermissionDenied,
    #[error("{0}")]
    Other(String),
}
