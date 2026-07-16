use crate::error::NetError;
use bytes::Bytes;
use std::future::Future;
use std::net::SocketAddr;

/// TCP connection capability — not raw socket ambient authority.
pub trait TcpConnect: Send + Sync {
    type Stream: TcpStream;

    fn connect(
        &self,
        addr: SocketAddr,
    ) -> impl Future<Output = Result<Self::Stream, NetError>> + Send;
}

/// Abstract TCP stream for capability-oriented networking.
pub trait TcpStream: Send {
    fn read(
        &mut self,
        max: usize,
    ) -> impl Future<Output = Result<Bytes, NetError>> + Send;

    fn write(
        &mut self,
        data: &[u8],
    ) -> impl Future<Output = Result<usize, NetError>> + Send;

    fn close(self) -> impl Future<Output = Result<(), NetError>> + Send;
}

/// In-memory simulated TCP for tests and simulation.
#[derive(Debug, Default)]
pub struct SimulatedTcpConnect {
    pub responses: std::collections::HashMap<SocketAddr, Vec<u8>>,
}

impl SimulatedTcpConnect {
    pub fn with_response(mut self, addr: SocketAddr, body: impl Into<Vec<u8>>) -> Self {
        self.responses.insert(addr, body.into());
        self
    }
}

impl TcpConnect for SimulatedTcpConnect {
    type Stream = SimulatedStream;

    fn connect(
        &self,
        addr: SocketAddr,
    ) -> impl Future<Output = Result<Self::Stream, NetError>> + Send {
        let body = self.responses.get(&addr).cloned();
        async move {
            match body {
                Some(data) => Ok(SimulatedStream { data, pos: 0 }),
                None => Err(NetError::ConnectionRefused),
            }
        }
    }
}

pub struct SimulatedStream {
    data: Vec<u8>,
    pos: usize,
}

impl TcpStream for SimulatedStream {
    async fn read(&mut self, max: usize) -> Result<Bytes, NetError> {
        if self.pos >= self.data.len() {
            return Ok(Bytes::new());
        }
        let end = (self.pos + max).min(self.data.len());
        let chunk = Bytes::copy_from_slice(&self.data[self.pos..end]);
        self.pos = end;
        Ok(chunk)
    }

    async fn write(&mut self, data: &[u8]) -> Result<usize, NetError> {
        Ok(data.len())
    }

    async fn close(self) -> Result<(), NetError> {
        Ok(())
    }
}
