use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct DirectoryReadProtocol;

impl CapabilityProtocol for DirectoryReadProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::DIRECTORY_READ;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.fs.directory.read";
}

pub struct DirectoryWriteProtocol;

impl CapabilityProtocol for DirectoryWriteProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::DIRECTORY_WRITE;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.fs.directory.write";
}
