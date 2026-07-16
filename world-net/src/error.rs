use world_core::error::{RecordedError, Retryability, SemanticError, WorldErrorDomain};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NetErrorKind {
    Timeout,
    ConnectionRefused,
    HostNotFound,
    PermissionDenied,
    Interrupted,
    Other,
}

#[derive(Debug, thiserror::Error)]
pub enum NetError {
    #[error("connection timeout")]
    Timeout,
    #[error("connection refused")]
    ConnectionRefused,
    #[error("host not found: {0}")]
    HostNotFound(String),
    #[error("permission denied")]
    PermissionDenied,
    #[error("operation interrupted")]
    Interrupted,
    #[error("{0}")]
    Other(String),
}

impl NetError {
    pub fn kind(&self) -> NetErrorKind {
        match self {
            Self::Timeout => NetErrorKind::Timeout,
            Self::ConnectionRefused => NetErrorKind::ConnectionRefused,
            Self::HostNotFound(_) => NetErrorKind::HostNotFound,
            Self::PermissionDenied => NetErrorKind::PermissionDenied,
            Self::Interrupted => NetErrorKind::Interrupted,
            Self::Other(_) => NetErrorKind::Other,
        }
    }
}

impl SemanticError for NetError {
    fn retryability(&self) -> Retryability {
        match self {
            Self::Timeout | Self::Interrupted => Retryability::Transient,
            Self::ConnectionRefused | Self::HostNotFound(_) => Retryability::Never,
            _ => Retryability::Unknown,
        }
    }

    fn to_recorded(&self) -> RecordedError {
        RecordedError::new(
            WorldErrorDomain::network(),
            format!("{:?}", self.kind()),
            self.retryability(),
            self.to_string(),
        )
    }
}
