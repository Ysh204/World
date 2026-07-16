//! Network capability protocols — narrow authority, not "the network".

mod dns;
mod error;
mod protocol;
mod tcp;

pub use dns::{AllowedHosts, DnsResolve, SimulatedDns};
pub use error::{NetError, NetErrorKind};
pub use protocol::{DnsResolveProtocol, TcpConnectProtocol};
pub use tcp::TcpConnect;
