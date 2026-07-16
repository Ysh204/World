use crate::error::NetError;
use std::future::Future;
use std::net::SocketAddr;

/// DNS resolution capability with bounded authority.
pub trait DnsResolve: Send + Sync {
    fn resolve(
        &self,
        host: &str,
    ) -> impl Future<Output = Result<Vec<SocketAddr>, NetError>> + Send;
}

/// Host allowlist-attenuated DNS resolver.
pub struct AllowedHosts<D> {
    inner: D,
    hosts: Vec<String>,
}

impl<D: DnsResolve> AllowedHosts<D> {
    pub fn new(inner: D, hosts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            inner,
            hosts: hosts.into_iter().map(|h| h.into()).collect(),
        }
    }

    fn is_allowed(&self, host: &str) -> bool {
        self.hosts.iter().any(|h| h == host)
    }
}

impl<D: DnsResolve> DnsResolve for AllowedHosts<D> {
    fn resolve(
        &self,
        host: &str,
    ) -> impl Future<Output = Result<Vec<SocketAddr>, NetError>> + Send {
        let allowed = self.is_allowed(host);
        async move {
            if !allowed {
                return Err(NetError::PermissionDenied);
            }
            self.inner.resolve(host).await
        }
    }
}

/// In-memory DNS resolver for tests and simulation.
#[derive(Debug, Default, Clone)]
pub struct SimulatedDns {
    records: std::collections::HashMap<String, Vec<SocketAddr>>,
}

impl SimulatedDns {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stub(mut self, host: impl Into<String>, addr: SocketAddr) -> Self {
        self.records.entry(host.into()).or_default().push(addr);
        self
    }
}

impl DnsResolve for SimulatedDns {
    fn resolve(
        &self,
        host: &str,
    ) -> impl Future<Output = Result<Vec<SocketAddr>, NetError>> + Send {
        let addrs = self.records.get(host).cloned();
        async move {
            addrs.ok_or_else(|| NetError::HostNotFound(host.to_string()))
        }
    }
}
