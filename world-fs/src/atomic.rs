use crate::directory::DirectoryWrite;
use crate::error::FileError;
use crate::write::{WriteOptions, WriteOutcome};
use bytes::Bytes;
use std::future::Future;
use world_core::path::RelativePath;

/// Semantic atomic file replacement capability.
pub trait AtomicFileWriter: Send + Sync {
    type Error: FileError;

    fn replace(
        &self,
        path: &RelativePath,
        bytes: Bytes,
    ) -> impl Future<Output = Result<WriteOutcome, Self::Error>> + Send;
}

/// Adapter from DirectoryWrite to AtomicFileWriter using atomic write options.
pub struct AtomicWriter<D> {
    dir: D,
}

impl<D: DirectoryWrite> AtomicWriter<D> {
    pub fn new(dir: D) -> Self {
        Self { dir }
    }
}

impl<D: DirectoryWrite> AtomicFileWriter for AtomicWriter<D> {
    type Error = D::Error;

    fn replace(
        &self,
        path: &RelativePath,
        bytes: Bytes,
    ) -> impl Future<Output = Result<WriteOutcome, Self::Error>> + Send {
        let dir = &self.dir;
        let path = path.clone();
        async move {
            dir.write(&path, bytes.as_ref(), WriteOptions::atomic())
                .await
        }
    }
}
