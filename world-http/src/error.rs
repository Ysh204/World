use world_core::error::{RecordedError, Retryability, SemanticError, WorldErrorDomain};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HttpErrorKind {
    Timeout,
    Connection,
    Status,
    InvalidUrl,
    BodyTooLarge,
    Cancelled,
    Other,
}

#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("request timeout")]
    Timeout,
    #[error("connection error: {0}")]
    Connection(String),
    #[error("HTTP status {status}")]
    Status { status: u16 },
    #[error("invalid URL: {0}")]
    InvalidUrl(String),
    #[error("response body too large")]
    BodyTooLarge,
    #[error("request cancelled")]
    Cancelled,
    #[error("{0}")]
    Other(String),
}

impl HttpError {
    pub fn kind(&self) -> HttpErrorKind {
        match self {
            Self::Timeout => HttpErrorKind::Timeout,
            Self::Connection(_) => HttpErrorKind::Connection,
            Self::Status { .. } => HttpErrorKind::Status,
            Self::InvalidUrl(_) => HttpErrorKind::InvalidUrl,
            Self::BodyTooLarge => HttpErrorKind::BodyTooLarge,
            Self::Cancelled => HttpErrorKind::Cancelled,
            Self::Other(_) => HttpErrorKind::Other,
        }
    }
}

impl SemanticError for HttpError {
    fn retryability(&self) -> Retryability {
        match self {
            Self::Timeout | Self::Connection(_) => Retryability::Transient,
            Self::Status { status } if (500..600).contains(status) => Retryability::Transient,
            _ => Retryability::Never,
        }
    }

    fn is_cancellation(&self) -> bool {
        matches!(self, Self::Cancelled)
    }

    fn to_recorded(&self) -> RecordedError {
        RecordedError::new(
            WorldErrorDomain::http(),
            format!("{:?}", self.kind()),
            self.retryability(),
            self.to_string(),
        )
    }
}
