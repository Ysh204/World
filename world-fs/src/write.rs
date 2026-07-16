/// When a write becomes durable — semantics precede adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Durability {
    /// Visible to subsequent reads in this process; may not survive crash.
    #[default]
    ProcessLocal,
    /// Data reaches stable storage before returning.
    Fsync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WriteOptions {
    pub create: bool,
    pub truncate: bool,
    pub atomic: bool,
    pub durability: Durability,
}

impl WriteOptions {
    pub const fn new() -> Self {
        Self {
            create: true,
            truncate: true,
            atomic: false,
            durability: Durability::ProcessLocal,
        }
    }

    pub const fn atomic() -> Self {
        Self {
            create: true,
            truncate: true,
            atomic: true,
            durability: Durability::Fsync,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOutcome {
    pub bytes_written: usize,
    pub durable: bool,
}
