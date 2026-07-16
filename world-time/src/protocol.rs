use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct MonotonicClockProtocol;

impl CapabilityProtocol for MonotonicClockProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::MONOTONIC_CLOCK;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.time.monotonic";
}

pub struct WallClockProtocol;

impl CapabilityProtocol for WallClockProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::WALL_CLOCK;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.time.wall";
}
