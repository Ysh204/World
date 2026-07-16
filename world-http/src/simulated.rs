use crate::client::HttpClient;
use crate::error::HttpError;
use crate::request::{HttpMethod, HttpRequest};
use crate::response::HttpResponse;
use bytes::Bytes;
use std::collections::HashMap;

/// In-memory HTTP client for tests, replay, and simulation.
#[derive(Debug, Default, Clone)]
pub struct SimulatedHttpClient {
    responses: HashMap<String, HttpResponse>,
}

impl SimulatedHttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stub(mut self, url: impl Into<String>, response: HttpResponse) -> Self {
        self.responses.insert(url.into(), response);
        self
    }

    pub fn stub_ok(mut self, url: impl Into<String>, body: impl Into<Bytes>) -> Self {
        self.responses.insert(url.into(), HttpResponse::ok(body));
        self
    }
}

impl HttpClient for SimulatedHttpClient {
    async fn request(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        if request.method != HttpMethod::Get {
            return Err(HttpError::Other(format!(
                "simulated client only supports GET, got {:?}",
                request.method
            )));
        }
        self.responses
            .get(&request.url)
            .cloned()
            .ok_or_else(|| HttpError::Connection(format!("no stub for {}", request.url)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stubbed_get() {
        let client = SimulatedHttpClient::new().stub_ok("https://example.com", &b"hello"[..]);
        let resp = client.get("https://example.com").await.unwrap();
        assert!(resp.is_success());
        assert_eq!(&resp.body[..], b"hello");
    }
}
