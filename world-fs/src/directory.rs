use crate::error::FileError;
use crate::write::{WriteOptions, WriteOutcome};
use bytes::Bytes;
use std::future::Future;
use world_core::path::RelativePath;

/// Read authority within a bounded directory namespace.
pub trait DirectoryRead: Send + Sync {
    type Error: FileError;

    fn read(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Bytes, Self::Error>> + Send;

    fn exists(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        async move {
            match self.read(path).await {
                Ok(_) => Ok(true),
                Err(e) if e.kind() == crate::error::FileErrorKind::NotFound => Ok(false),
                Err(e) => Err(e),
            }
        }
    }
}

/// Write authority within a bounded directory namespace.
pub trait DirectoryWrite: Send + Sync {
    type Error: FileError;

    fn write(
        &self,
        path: &RelativePath,
        bytes: &[u8],
        options: WriteOptions,
    ) -> impl Future<Output = Result<WriteOutcome, Self::Error>> + Send;

    fn remove(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

/// Combined read/write directory capability.
pub trait DirectoryReadWrite: DirectoryRead<Error = <Self as DirectoryWrite>::Error> + DirectoryWrite {
    fn subdir(&self, path: &RelativePath) -> Result<Self, <Self as DirectoryWrite>::Error>
    where
        Self: Sized;
}

/// Attenuate write capability to read-only view.
pub struct ReadOnlyDir<D> {
    inner: D,
}

impl<D: DirectoryRead> ReadOnlyDir<D> {
    pub fn new(inner: D) -> Self {
        Self { inner }
    }

    pub fn into_inner(self) -> D {
        self.inner
    }
}

impl<D: DirectoryRead> DirectoryRead for ReadOnlyDir<D> {
    type Error = D::Error;

    fn read(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Bytes, Self::Error>> + Send {
        self.inner.read(path)
    }
}
