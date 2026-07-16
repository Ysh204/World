/// Replay mode selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReplayMode {
    /// Every operation must match the next compatible recorded operation.
    #[default]
    Strict,
    /// Independent operations may reorder if partial order permits.
    Causal,
    /// Selected capabilities replay while others use live implementations.
    Hybrid,
}
