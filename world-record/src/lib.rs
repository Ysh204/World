//! Structural effect recording — not hidden global instrumentation.

mod blob;
mod file_journal;
mod journal;
mod layer;
mod writer;

pub use blob::{digest_bytes, BlobStore};
pub use file_journal::FileJournal;
pub use journal::{InMemoryJournal, Journal, JournalEntry};
pub use layer::{Record, RecordLayer};
pub use writer::{read_json_lines, JsonJournalWriter, JournalWriter};
