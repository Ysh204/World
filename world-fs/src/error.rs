use world_core::error::{RecordedError, Retryability, SemanticError, WorldErrorDomain};
use world_core::id::CapabilityProtocolId;

/// Semantic file error categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FileErrorKind {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    InvalidPath,
    NoSpace,
    ReadOnly,
    Interrupted,
    Corrupt,
    Other,
}

/// Semantic constraint for filesystem errors.
pub trait FileError: SemanticError {
    fn kind(&self) -> FileErrorKind;
}

#[derive(Debug, thiserror::Error)]
pub enum FsError {
    #[error("file not found: {path}")]
    NotFound { path: String },
    #[error("permission denied: {path}")]
    PermissionDenied { path: String },
    #[error("already exists: {path}")]
    AlreadyExists { path: String },
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("read-only filesystem")]
    ReadOnly,
    #[error("operation interrupted")]
    Interrupted,
    #[error("{0}")]
    Other(String),
}

impl FileError for FsError {
    fn kind(&self) -> FileErrorKind {
        match self {
            Self::NotFound { .. } => FileErrorKind::NotFound,
            Self::PermissionDenied { .. } => FileErrorKind::PermissionDenied,
            Self::AlreadyExists { .. } => FileErrorKind::AlreadyExists,
            Self::InvalidPath(_) => FileErrorKind::InvalidPath,
            Self::ReadOnly => FileErrorKind::ReadOnly,
            Self::Interrupted => FileErrorKind::Interrupted,
            Self::Other(_) => FileErrorKind::Other,
        }
    }
}

impl SemanticError for FsError {
    fn retryability(&self) -> Retryability {
        match self {
            Self::Interrupted => Retryability::Transient,
            Self::NotFound { .. } => Retryability::Never,
            _ => Retryability::Unknown,
        }
    }

    fn is_cancellation(&self) -> bool {
        matches!(self, Self::Interrupted)
    }

    fn to_recorded(&self) -> RecordedError {
        RecordedError::new(
            WorldErrorDomain::file(),
            format!("{:?}", self.kind()),
            self.retryability(),
            self.to_string(),
        )
    }
}

pub fn protocol_id_for_read() -> CapabilityProtocolId {
    CapabilityProtocolId::DIRECTORY_READ
}
