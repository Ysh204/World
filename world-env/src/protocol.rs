use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct EnvironmentReadProtocol;

impl CapabilityProtocol for EnvironmentReadProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::ENVIRONMENT_READ;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.env.read";
}

pub struct SecretReadProtocol;

impl CapabilityProtocol for SecretReadProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::SECRET_READ;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.env.secret";
}
