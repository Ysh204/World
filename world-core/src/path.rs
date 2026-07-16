use std::path::{Component, Path, PathBuf};
use thiserror::Error;

/// Path relative to a directory capability's authority root.
///
/// Capabilities operate on relative paths within their namespace — not ambient absolute paths.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelativePath(PathBuf);

#[derive(Debug, Error)]
pub enum PathError {
    #[error("path must be relative")]
    NotRelative,
    #[error("path contains parent directory component")]
    ContainsParent,
    #[error("path is empty")]
    Empty,
    #[error("invalid path component")]
    InvalidComponent,
}

impl RelativePath {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, PathError> {
        let path = path.as_ref();
        if path.as_os_str().is_empty() {
            return Err(PathError::Empty);
        }
        if path.is_absolute() {
            return Err(PathError::NotRelative);
        }
        for component in path.components() {
            match component {
                Component::ParentDir => return Err(PathError::ContainsParent),
                Component::RootDir | Component::Prefix(_) => return Err(PathError::NotRelative),
                Component::CurDir | Component::Normal(_) => {}
            }
        }
        Ok(Self(path.to_path_buf()))
    }

    pub fn unchecked(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn join(&self, segment: impl AsRef<Path>) -> Result<Self, PathError> {
        Self::new(self.0.join(segment))
    }

    pub fn to_string_lossy(&self) -> std::borrow::Cow<'_, str> {
        self.0.to_string_lossy()
    }
}

impl AsRef<Path> for RelativePath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl std::fmt::Display for RelativePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_components() {
        assert!(RelativePath::new("../etc/passwd").is_err());
    }

    #[test]
    fn accepts_nested_relative() {
        let p = RelativePath::new("config/app.toml").unwrap();
        assert_eq!(p.to_string(), "config/app.toml");
    }
}
