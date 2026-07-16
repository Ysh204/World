use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct ProcessSpawnProtocol;

impl CapabilityProtocol for ProcessSpawnProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::PROCESS_SPAWN;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.process.spawn";
}
