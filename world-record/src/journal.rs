use world_core::determinism::DeterminismLevel;
use world_core::journal::EventEnvelope;
use world_core::id::{EventId, Sequence};

/// A recorded journal entry with metadata.
#[derive(Debug, Clone)]
pub struct JournalEntry {
    pub envelope: EventEnvelope,
    pub determinism: DeterminismLevel,
}

/// Append-only effect journal.
pub trait Journal: Send + Sync {
    fn append(&self, entry: JournalEntry) -> Result<EventId, JournalError>;

    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn entries(&self) -> Vec<JournalEntry>;
}

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("journal write failed: {0}")]
    WriteFailed(String),
    #[error("integrity check failed")]
    IntegrityFailed,
}

/// In-memory journal for tests and development.
#[derive(Debug, Clone, Default)]
pub struct InMemoryJournal {
    entries: std::sync::Arc<std::sync::Mutex<Vec<JournalEntry>>>,
    next_id: std::sync::Arc<std::sync::atomic::AtomicU64>,
    next_seq: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl InMemoryJournal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_event_id(&self) -> EventId {
        EventId(
            self.next_id
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        )
    }

    pub fn next_sequence(&self) -> Sequence {
        Sequence(
            self.next_seq
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        )
    }
}

impl Journal for InMemoryJournal {
    fn append(&self, entry: JournalEntry) -> Result<EventId, JournalError> {
        let id = entry.envelope.event_id;
        self.entries.lock().unwrap().push(entry);
        Ok(id)
    }

    fn len(&self) -> usize {
        self.entries.lock().unwrap().len()
    }

    fn entries(&self) -> Vec<JournalEntry> {
        self.entries.lock().unwrap().clone()
    }
}
