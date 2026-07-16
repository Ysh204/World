use crate::directory::{DirectoryRead, DirectoryWrite};
use crate::error::FsError;
use crate::write::{WriteOptions, WriteOutcome};
use bytes::Bytes;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use world_core::path::RelativePath;

/// In-memory directory for tests, simulation, and replay.
#[derive(Debug, Clone, Default)]
pub struct MemoryDirectory {
    inner: Arc<RwLock<HashMap<String, Vec<u8>>>>,
    read_only: bool,
}

impl MemoryDirectory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_only(self) -> Self {
        Self {
            inner: self.inner,
            read_only: true,
        }
    }

    pub fn snapshot(&self) -> HashMap<String, Vec<u8>> {
        self.inner.read().unwrap().clone()
    }

    pub fn from_snapshot(snapshot: HashMap<String, Vec<u8>>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(snapshot)),
            read_only: false,
        }
    }
}

impl DirectoryRead for MemoryDirectory {
    type Error = FsError;

    async fn read(&self, path: &RelativePath) -> Result<Bytes, Self::Error> {
        let map = self.inner.read().unwrap();
        map.get(&path.to_string_lossy().to_string())
            .map(|v| Bytes::copy_from_slice(v))
            .ok_or_else(|| FsError::NotFound {
                path: path.to_string(),
            })
    }
}

impl DirectoryWrite for MemoryDirectory {
    type Error = FsError;

    async fn write(
        &self,
        path: &RelativePath,
        bytes: &[u8],
        options: WriteOptions,
    ) -> Result<WriteOutcome, Self::Error> {
        if self.read_only {
            return Err(FsError::ReadOnly);
        }
        let key = path.to_string_lossy().to_string();
        let mut map = self.inner.write().unwrap();
        if !options.create && !map.contains_key(&key) {
            return Err(FsError::NotFound {
                path: path.to_string(),
            });
        }
        if map.contains_key(&key) && !options.truncate && !options.create {
            // allow overwrite when truncate or create
        }
        map.insert(key, bytes.to_vec());
        Ok(WriteOutcome {
            bytes_written: bytes.len(),
            durable: matches!(options.durability, crate::write::Durability::Fsync),
        })
    }

    async fn remove(&self, path: &RelativePath) -> Result<(), Self::Error> {
        if self.read_only {
            return Err(FsError::ReadOnly);
        }
        let key = path.to_string_lossy().to_string();
        let mut map = self.inner.write().unwrap();
        map.remove(&key)
            .map(|_| ())
            .ok_or_else(|| FsError::NotFound {
                path: path.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write::WriteOptions;

    #[tokio::test]
    async fn read_write_roundtrip() {
        let dir = MemoryDirectory::new();
        let path = RelativePath::new("hello.txt").unwrap();
        dir.write(&path, b"world", WriteOptions::new())
            .await
            .unwrap();
        let data = dir.read(&path).await.unwrap();
        assert_eq!(&data[..], b"world");
    }

    #[tokio::test]
    async fn read_only_rejects_write() {
        let dir = MemoryDirectory::new().read_only();
        let path = RelativePath::new("x").unwrap();
        assert!(matches!(
            dir.write(&path, b"x", WriteOptions::new()).await,
            Err(FsError::ReadOnly)
        ));
    }
}
