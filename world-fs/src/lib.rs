//! Filesystem capability protocols — authority over a namespace, not "the filesystem".

mod atomic;
mod directory;
mod error;
mod memory;
mod protocol;
mod subdir;
mod write;

pub use atomic::{AtomicFileWriter, AtomicWriter};
pub use directory::{DirectoryRead, DirectoryReadWrite, DirectoryWrite, ReadOnlyDir};
pub use error::{FileError, FileErrorKind, FsError};
pub use memory::MemoryDirectory;
pub use protocol::{DirectoryReadProtocol, DirectoryWriteProtocol};
pub use subdir::SubDirectory;
pub use write::{Durability, WriteOptions, WriteOutcome};
