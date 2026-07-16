use world_core::capability::{CapabilityProtocol, ProtocolVersion};
use world_core::id::CapabilityProtocolId;

pub struct DnsResolveProtocol;

impl CapabilityProtocol for DnsResolveProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::DNS_RESOLVE;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.net.dns";
}

pub struct TcpConnectProtocol;

impl CapabilityProtocol for TcpConnectProtocol {
    const ID: CapabilityProtocolId = CapabilityProtocolId::TCP_CONNECT;
    const VERSION: ProtocolVersion = ProtocolVersion::V1_0;
    const NAME: &'static str = "world.net.tcp";
}
