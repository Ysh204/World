use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct RandomSourceProtocol;

impl CapabilityProtocol for RandomSourceProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::RANDOM_SOURCE;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.random.source";
}

pub struct SecureEntropyProtocol;

impl CapabilityProtocol for SecureEntropyProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::SECURE_ENTROPY;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.random.secure";
}
