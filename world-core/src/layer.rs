/// Describes the order of capability layers — order matters for semantics.
///
/// ```text
/// record(fault(real))  — records injected failures
/// fault(record(real))  — records underlying reality before fault transformation
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerOrder {
    OutermostFirst,
    InnermostFirst,
}

/// Marker trait for composable capability layers.
pub trait Layer: Sized {
    type Inner;

    fn inner(&self) -> &Self::Inner;
}

/// Wrap an inner capability with outer behavior.
pub trait LayerExt: Sized {
    type Wrapped<L: Layer<Inner = Self>>;

    fn layer<L: Layer<Inner = Self>>(self, layer: L) -> Self::Wrapped<L>;
}
