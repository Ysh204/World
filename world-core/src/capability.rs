use crate::id::CapabilityProtocolId;

/// A versioned capability protocol identity.
///
/// Third parties can define new protocols without editing world-core by implementing
/// this trait in their own crates.
pub trait CapabilityProtocol {
    const ID: CapabilityProtocolId;
    const VERSION: ProtocolVersion;
    const NAME: &'static str;
}

/// Semantic version for capability protocol evolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
}

impl ProtocolVersion {
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    pub const V1_0: Self = Self::new(1, 0);

    pub const fn is_compatible_with(self, recorded: Self) -> bool {
        self.major == recorded.major && self.minor >= recorded.minor
    }
}

impl std::fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// Marker trait for capability types — authority follows possession.
pub trait Capability: Send + Sync {}

impl<T: Send + Sync + ?Sized> Capability for T {}

/// A capability that can derive narrower authority.
pub trait Attenuate: Sized {
    type Error;

    fn read_only(self) -> Result<Self, Self::Error>;
}
