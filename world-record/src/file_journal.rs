use crate::journal::{InMemoryJournal, Journal, JournalEntry, JournalError};
use crate::writer::{JsonJournalWriter, JournalWriter};
use std::fs::{File, OpenOptions};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use world_core::id::EventId;

/// Journal that persists each entry as JSON-lines to a file.
#[derive(Clone)]
pub struct FileJournal {
    memory: InMemoryJournal,
    path: PathBuf,
    file: Arc<Mutex<File>>,
}

impl FileJournal {
    pub fn create(path: impl AsRef<Path>) -> Result<Self, JournalError> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&path)
            .map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        Ok(Self {
            memory: InMemoryJournal::new(),
            path,
            file: Arc::new(Mutex::new(file)),
        })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, JournalError> {
        let path = path.as_ref().to_path_buf();
        let memory = if path.exists() && path.metadata().map(|m| m.len()).unwrap_or(0) > 0 {
            let reader = BufReader::new(
                File::open(&path).map_err(|e| JournalError::WriteFailed(e.to_string()))?,
            );
            let entries = crate::writer::read_json_lines(reader)?;
            let mem = InMemoryJournal::new();
            for entry in entries {
                mem.append(entry)?;
            }
            mem
        } else {
            InMemoryJournal::new()
        };
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        Ok(Self {
            memory,
            path,
            file: Arc::new(Mutex::new(file)),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn memory(&self) -> &InMemoryJournal {
        &self.memory
    }

    pub fn flush(&self) -> Result<(), JournalError> {
        use std::io::Write;
        self.file
            .lock()
            .unwrap()
            .flush()
            .map_err(|e| JournalError::WriteFailed(e.to_string()))
    }
}

impl Journal for FileJournal {
    fn append(&self, entry: JournalEntry) -> Result<EventId, JournalError> {
        let id = self.memory.append(entry.clone())?;
        let writer = JsonJournalWriter::new(AppendFile {
            file: Arc::clone(&self.file),
        });
        writer.write(&entry)?;
        Ok(id)
    }

    fn len(&self) -> usize {
        self.memory.len()
    }

    fn entries(&self) -> Vec<JournalEntry> {
        self.memory.entries()
    }
}

struct AppendFile {
    file: Arc<Mutex<File>>,
}

impl std::io::Write for AppendFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.file.lock().unwrap().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.lock().unwrap().flush()
    }
}
