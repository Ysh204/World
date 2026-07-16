use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct HttpClientProtocol;

impl CapabilityProtocol for HttpClientProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::HTTP_CLIENT;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.http.client";
}
