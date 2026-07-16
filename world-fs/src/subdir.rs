use crate::directory::{DirectoryRead, DirectoryWrite};
use crate::error::FsError;
use crate::write::{WriteOptions, WriteOutcome};
use bytes::Bytes;
use std::path::PathBuf;
use world_core::path::RelativePath;

/// Attenuated subdirectory capability — narrower authority within a namespace.
#[derive(Debug, Clone)]
pub struct SubDirectory<D> {
    inner: D,
    prefix: PathBuf,
}

impl<D> SubDirectory<D> {
    pub fn new(inner: D, prefix: &RelativePath) -> Self {
        Self {
            inner,
            prefix: prefix.as_path().to_path_buf(),
        }
    }

    fn resolve(&self, path: &RelativePath) -> Result<RelativePath, FsError> {
        RelativePath::new(self.prefix.join(path.as_path()))
            .map_err(|_| FsError::InvalidPath(path.to_string()))
    }
}

impl<D: DirectoryRead<Error = FsError>> DirectoryRead for SubDirectory<D> {
    type Error = FsError;

    async fn read(&self, path: &RelativePath) -> Result<Bytes, Self::Error> {
        let full = self.resolve(path)?;
        self.inner.read(&full).await
    }
}

impl<D: DirectoryWrite<Error = FsError>> DirectoryWrite for SubDirectory<D> {
    type Error = FsError;

    async fn write(
        &self,
        path: &RelativePath,
        bytes: &[u8],
        options: WriteOptions,
    ) -> Result<WriteOutcome, Self::Error> {
        let full = self.resolve(path)?;
        self.inner.write(&full, bytes, options).await
    }

    async fn remove(&self, path: &RelativePath) -> Result<(), Self::Error> {
        let full = self.resolve(path)?;
        self.inner.remove(&full).await
    }
}

impl<D: DirectoryRead<Error = FsError> + DirectoryWrite<Error = FsError> + Clone>
    crate::directory::DirectoryReadWrite for SubDirectory<D>
{
    fn subdir(&self, path: &RelativePath) -> Result<Self, FsError> {
        let full = self.resolve(path)?;
        Ok(SubDirectory::new(self.inner.clone(), &full))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryDirectory;
    use crate::write::WriteOptions;

    #[tokio::test]
    async fn subdir_narrows_authority() {
        let root = MemoryDirectory::new();
        let uploads = SubDirectory::new(root.clone(), &RelativePath::new("uploads").unwrap());
        let path = RelativePath::new("file.txt").unwrap();
        uploads
            .write(&path, b"data", WriteOptions::new())
            .await
            .unwrap();
        let full = RelativePath::new("uploads/file.txt").unwrap();
        let data = root.read(&full).await.unwrap();
        assert_eq!(&data[..], b"data");
    }
}
