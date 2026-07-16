use serde::{Deserialize, Serialize};
use std::fmt;

/// Globally stable capability protocol identifier (reverse-domain style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CapabilityProtocolId(pub u128);

impl CapabilityProtocolId {
    pub const fn from_uuid_bytes(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }

    /// Build a stable protocol id from a 16-byte (or shorter, zero-padded) name.
    pub const fn from_name(name: &[u8]) -> Self {
        let mut bytes = [0u8; 16];
        let mut i = 0;
        while i < name.len() && i < 16 {
            bytes[i] = name[i];
            i += 1;
        }
        Self::from_uuid_bytes(bytes)
    }

    pub const MONOTONIC_CLOCK: Self = Self::from_name(b"world.time.monotonic");
    pub const WALL_CLOCK: Self = Self::from_name(b"world.time.wall");
    pub const RANDOM_SOURCE: Self = Self::from_name(b"world.random.source");
    pub const SECURE_ENTROPY: Self = Self::from_name(b"world.random.secure");
    pub const DIRECTORY_READ: Self = Self::from_name(b"world.fs.dir.read");
    pub const DIRECTORY_WRITE: Self = Self::from_name(b"world.fs.dir.write");
    pub const HTTP_CLIENT: Self = Self::from_name(b"world.http.client");
    pub const DNS_RESOLVE: Self = Self::from_name(b"world.net.dns");
    pub const TCP_CONNECT: Self = Self::from_name(b"world.net.tcp");
    pub const ENVIRONMENT_READ: Self = Self::from_name(b"world.env.read");
    pub const SECRET_READ: Self = Self::from_name(b"world.env.secret");
    pub const PROCESS_SPAWN: Self = Self::from_name(b"world.process.spawn");
}

impl fmt::Display for CapabilityProtocolId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}

/// Instance identifier for a specific capability handle within an execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CapabilityId(pub u64);

impl CapabilityId {
    pub const ROOT: Self = Self(0);

    pub fn child(self, index: u32) -> Self {
        Self(self.0.wrapping_mul(1_000_003).wrapping_add(index as u64))
    }
}

/// Stable logical resource identifier for journaling (not raw handles).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ResourceId {
    pub protocol: CapabilityProtocolId,
    pub name: String,
}

impl ResourceId {
    pub fn new(protocol: CapabilityProtocolId, name: impl Into<String>) -> Self {
        Self {
            protocol,
            name: name.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LogicalTaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Sequence(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SchemaVersion(pub u16);

impl SchemaVersion {
    pub const CURRENT: Self = Self(1);
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Digest(pub [u8; 32]);

impl Digest {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn hex(&self) -> String {
        hex::encode(self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PayloadRef {
    Inline(Vec<u8>),
    Blob(Digest),
    Redacted { hash: Digest, reason: String },
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SecurityLabel(pub u8);

impl SecurityLabel {
    pub const PUBLIC: Self = Self(0);
    pub const INTERNAL: Self = Self(1);
    pub const SECRET: Self = Self(2);
    pub const NEVER_RECORD: Self = Self(255);
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OperationKind(pub String);

impl OperationKind {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}
