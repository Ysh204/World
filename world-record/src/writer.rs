use crate::journal::{InMemoryJournal, Journal, JournalEntry, JournalError};
use world_core::determinism::DeterminismLevel;
use world_core::journal::{EventEnvelope, EventPhase, OperationDescriptor};
use world_core::id::{CapabilityId, EventId, LogicalTaskId, PayloadRef};

/// Writes journal entries to persistent storage.
pub trait JournalWriter: Send + Sync {
    fn write(&self, entry: &JournalEntry) -> Result<(), JournalError>;
    fn flush(&self) -> Result<(), JournalError> {
        Ok(())
    }
}

/// JSON-lines journal writer.
pub struct JsonJournalWriter<W: std::io::Write + Send> {
    writer: std::sync::Mutex<W>,
}

impl<W: std::io::Write + Send> JsonJournalWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: std::sync::Mutex::new(writer),
        }
    }
}

#[derive(serde::Serialize)]
struct SerializableEntry<'a> {
    envelope: &'a EventEnvelope,
    determinism: DeterminismLevel,
}

impl<W: std::io::Write + Send> JournalWriter for JsonJournalWriter<W> {
    fn write(&self, entry: &JournalEntry) -> Result<(), JournalError> {
        let line = SerializableEntry {
            envelope: &entry.envelope,
            determinism: entry.determinism,
        };
        let json = serde_json::to_string(&line)
            .map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        let mut w = self.writer.lock().unwrap();
        use std::io::Write;
        writeln!(w, "{json}").map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        Ok(())
    }

    fn flush(&self) -> Result<(), JournalError> {
        let mut w = self.writer.lock().unwrap();
        use std::io::Write;
        w.flush()
            .map_err(|e| JournalError::WriteFailed(e.to_string()))
    }
}

/// Read journal entries from JSON-lines format.
pub fn read_json_lines<R: std::io::BufRead>(
    reader: R,
) -> Result<Vec<JournalEntry>, JournalError> {
    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        #[derive(serde::Deserialize)]
        struct Parsed {
            envelope: EventEnvelope,
            determinism: DeterminismLevel,
        }
        let parsed: Parsed = serde_json::from_str(&line)
            .map_err(|e| JournalError::WriteFailed(e.to_string()))?;
        entries.push(JournalEntry {
            envelope: parsed.envelope,
            determinism: parsed.determinism,
        });
    }
    Ok(entries)
}

/// Helper to record a completed operation into a journal.
pub fn record_operation(
    journal: &InMemoryJournal,
    task_id: LogicalTaskId,
    capability_id: CapabilityId,
    operation: OperationDescriptor,
    payload: PayloadRef,
    determinism: DeterminismLevel,
) -> Result<EventId, JournalError> {
    let event_id = journal.next_event_id();
    let envelope = EventEnvelope::builder(
        event_id,
        task_id,
        capability_id,
        operation,
        EventPhase::Completed,
    )
    .sequence(journal.next_sequence())
    .payload(payload)
    .build();
    journal.append(JournalEntry {
        envelope,
        determinism,
    })
}
