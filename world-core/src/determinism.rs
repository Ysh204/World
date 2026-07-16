use serde::{Deserialize, Serialize};

/// Graded determinism guarantees — never a single boolean.
///
/// Every replay artifact and execution domain must declare its level explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DeterminismLevel {
    /// Capabilities are explicit, but external effects and scheduling may escape.
    D0Uncontrolled = 0,
    /// Declared effects are recorded. Escapes may occur.
    D1Observable = 1,
    /// Given the same journal, declared capability results repeat.
    D2EffectDeterministic = 2,
    /// Framework-managed task scheduling and virtual time repeat.
    D3ScheduleDeterministic = 3,
    /// All reachable external effects are mediated or blocked.
    D4Hermetic = 4,
    /// Entire result and relevant state are bit-for-bit identical.
    D5BitwiseDeterministic = 5,
}

impl DeterminismLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::D0Uncontrolled => "D0-uncontrolled",
            Self::D1Observable => "D1-observable",
            Self::D2EffectDeterministic => "D2-effect-deterministic",
            Self::D3ScheduleDeterministic => "D3-schedule-deterministic",
            Self::D4Hermetic => "D4-hermetic",
            Self::D5BitwiseDeterministic => "D5-bitwise-deterministic",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::D0Uncontrolled => {
                "Capabilities are explicit, but external effects and scheduling may escape."
            }
            Self::D1Observable => "Declared effects are recorded. Escapes may occur.",
            Self::D2EffectDeterministic => {
                "Given the same journal, declared capability results repeat."
            }
            Self::D3ScheduleDeterministic => {
                "Framework-managed task scheduling and virtual time repeat."
            }
            Self::D4Hermetic => "All reachable external effects are mediated or blocked.",
            Self::D5BitwiseDeterministic => {
                "Entire result and relevant state are bit-for-bit identical."
            }
        }
    }
}

impl std::fmt::Display for DeterminismLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordering_is_monotonic() {
        assert!(DeterminismLevel::D0Uncontrolled < DeterminismLevel::D5BitwiseDeterministic);
    }
}
