use crate::journal::ReplayCursor;
use crate::mode::ReplayMode;
use bytes::Bytes;
use std::sync::Mutex;
use world_fs::{DirectoryRead, FsError};
use world_record::journal::{InMemoryJournal, JournalEntry};
use world_core::path::RelativePath;

/// Directory reader that replays filesystem reads from a journal.
pub struct ReplayDirectoryRead {
    cursor: Mutex<ReplayCursor>,
}

impl ReplayDirectoryRead {
    pub fn new(entries: Vec<JournalEntry>, mode: ReplayMode) -> Self {
        Self {
            cursor: Mutex::new(ReplayCursor::new(entries, mode)),
        }
    }

    pub fn from_journal(journal: &InMemoryJournal, mode: ReplayMode) -> Self {
        Self::new(journal.entries(), mode)
    }
}

impl DirectoryRead for ReplayDirectoryRead {
    type Error = FsError;

    async fn read(&self, path: &RelativePath) -> Result<Bytes, Self::Error> {
        let mut cursor = self.cursor.lock().unwrap();
        cursor
            .expect_fs_read(path.to_string().as_str())
            .map_err(|m| FsError::Other(format!("replay mismatch: {} vs {}", m.expected, m.actual)))?;
        cursor
            .next_fs_read()
            .map_err(|e| FsError::Other(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::id::{CapabilityId, LogicalTaskId};
    use world_fs::{DirectoryWrite, MemoryDirectory, WriteOptions};
    use world_record::layer::Record;

    #[tokio::test]
    async fn replay_directory_read() {
        let journal = InMemoryJournal::new();
        let dir = MemoryDirectory::new();
        let path = RelativePath::new("config.toml").unwrap();
        dir.write(&path, b"key=1", WriteOptions::new())
            .await
            .unwrap();

        let recorded = Record::new(
            dir,
            journal.clone(),
            LogicalTaskId(1),
            CapabilityId(2),
        );
        let live = recorded.read(&path).await.unwrap();
        assert_eq!(&live[..], b"key=1");

        let replay = ReplayDirectoryRead::from_journal(&journal, ReplayMode::Strict);
        let replayed = replay.read(&path).await.unwrap();
        assert_eq!(live, replayed);
    }
}
