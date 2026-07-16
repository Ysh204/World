use serde::{Deserialize, Serialize};

/// Whether an error or operation should be retried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Retryability {
    Never,
    Transient,
    IdempotentOnly,
    Unknown,
}

/// Semantic error domain for canonical recording.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldErrorDomain(pub String);

impl WorldErrorDomain {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn file() -> Self {
        Self("file".into())
    }

    pub fn network() -> Self {
        Self("network".into())
    }

    pub fn http() -> Self {
        Self("http".into())
    }

    pub fn replay() -> Self {
        Self("replay".into())
    }
}

/// Canonical error representation for journals — not arbitrary concrete Rust errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedError {
    pub domain: WorldErrorDomain,
    pub code: String,
    pub retryability: Retryability,
    pub message_redacted: String,
    pub implementation_metadata: Option<String>,
}

impl RecordedError {
    pub fn new(
        domain: WorldErrorDomain,
        code: impl Into<String>,
        retryability: Retryability,
        message: impl Into<String>,
    ) -> Self {
        Self {
            domain,
            code: code.into(),
            retryability,
            message_redacted: message.into(),
            implementation_metadata: None,
        }
    }
}

/// Base constraint for semantic capability errors.
pub trait SemanticError: std::error::Error + Send + Sync + 'static {
    fn retryability(&self) -> Retryability;
    fn is_cancellation(&self) -> bool {
        false
    }

    fn to_recorded(&self) -> RecordedError;
}
