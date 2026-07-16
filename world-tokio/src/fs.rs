use world_fs::{DirectoryRead, DirectoryWrite, FsError, Durability, WriteOptions, WriteOutcome};
use bytes::Bytes;
use std::path::{Component, PathBuf};
use world_core::path::RelativePath;

/// Tokio-backed directory capability rooted at a specific path.
#[derive(Debug, Clone)]
pub struct TokioDirectory {
    root: PathBuf,
    read_only: bool,
}

impl TokioDirectory {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, FsError> {
        let root = root.into();
        if !root.is_absolute() {
            return Err(FsError::InvalidPath("root must be absolute".into()));
        }
        Ok(Self {
            root,
            read_only: false,
        })
    }

    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    fn resolve(&self, path: &RelativePath) -> Result<PathBuf, FsError> {
        let mut resolved = self.root.clone();
        for component in path.as_path().components() {
            match component {
                Component::Normal(part) => resolved.push(part),
                Component::CurDir => {}
                _ => return Err(FsError::InvalidPath(path.to_string())),
            }
        }
        if !resolved.starts_with(&self.root) {
            return Err(FsError::PermissionDenied {
                path: path.to_string(),
            });
        }
        Ok(resolved)
    }
}

impl DirectoryRead for TokioDirectory {
    type Error = FsError;

    async fn read(&self, path: &RelativePath) -> Result<Bytes, Self::Error> {
        let full = self.resolve(path)?;
        tokio::fs::read(&full)
            .await
            .map(Bytes::from)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    FsError::NotFound {
                        path: path.to_string(),
                    }
                } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                    FsError::PermissionDenied {
                        path: path.to_string(),
                    }
                } else {
                    FsError::Other(e.to_string())
                }
            })
    }
}

impl DirectoryWrite for TokioDirectory {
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
        let full = self.resolve(path)?;
        if let Some(parent) = full.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
        }

        if options.atomic {
            let tmp = full.with_extension("world-tmp");
            tokio::fs::write(&tmp, bytes)
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
            tokio::fs::rename(&tmp, &full)
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
        } else {
            tokio::fs::write(&full, bytes)
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
        }

        if matches!(options.durability, Durability::Fsync) {
            let mut file = tokio::fs::OpenOptions::new()
                .write(true)
                .open(&full)
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
            file.sync_all()
                .await
                .map_err(|e| FsError::Other(e.to_string()))?;
        }

        Ok(WriteOutcome {
            bytes_written: bytes.len(),
            durable: matches!(options.durability, Durability::Fsync),
        })
    }

    async fn remove(&self, path: &RelativePath) -> Result<(), Self::Error> {
        if self.read_only {
            return Err(FsError::ReadOnly);
        }
        let full = self.resolve(path)?;
        tokio::fs::remove_file(&full).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                FsError::NotFound {
                    path: path.to_string(),
                }
            } else {
                FsError::Other(e.to_string())
            }
        })
    }
}
