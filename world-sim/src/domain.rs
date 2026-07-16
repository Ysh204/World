use world_core::determinism::DeterminismLevel;

/// Explicit execution domain tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionDomain {
    /// Uses an existing runtime. No deterministic scheduling guarantee.
    Native,
    /// Framework-managed task scopes are observable.
    Coordinated,
    /// All participating tasks execute under the World scheduler.
    Deterministic,
    /// Undeclared environmental effects are blocked or detected.
    Hermetic,
}

impl ExecutionDomain {
    pub const fn determinism_level(self) -> DeterminismLevel {
        match self {
            Self::Native => DeterminismLevel::D0Uncontrolled,
            Self::Coordinated => DeterminismLevel::D1Observable,
            Self::Deterministic => DeterminismLevel::D3ScheduleDeterministic,
            Self::Hermetic => DeterminismLevel::D4Hermetic,
        }
    }
}
