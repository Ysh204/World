#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("replay mismatch: {0}")]
    Mismatch(#[from] ReplayMismatch),
    #[error("journal exhausted")]
    Exhausted,
    #[error("invalid journal entry")]
    InvalidEntry,
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayMismatch {
    pub expected: String,
    pub actual: String,
}

impl ReplayMismatch {
    pub fn new(expected: impl Into<String>, actual: impl Into<String>) -> Self {
        Self {
            expected: expected.into(),
            actual: actual.into(),
        }
    }
}
