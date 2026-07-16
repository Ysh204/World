/// Classification of whether an operation can be safely cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CancellationClass {
    /// Cancellation leaves no observable partial effect.
    Safe,
    /// Either completes fully or leaves no effect.
    Atomic,
    /// Partial commits are possible; replay must record commit points.
    MayPartiallyCommit,
    /// Cannot be cancelled after a commit point.
    NonCancellableAfterCommit,
}

/// Documents cancellation semantics for a capability operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancellationPolicy {
    pub class: CancellationClass,
    pub documented: bool,
}

impl CancellationPolicy {
    pub const fn new(class: CancellationClass) -> Self {
        Self {
            class,
            documented: true,
        }
    }

    pub const SAFE: Self = Self::new(CancellationClass::Safe);
    pub const ATOMIC: Self = Self::new(CancellationClass::Atomic);
    pub const MAY_PARTIAL: Self = Self::new(CancellationClass::MayPartiallyCommit);
    pub const NON_CANCELLABLE: Self = Self::new(CancellationClass::NonCancellableAfterCommit);
}
