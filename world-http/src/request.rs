use bytes::Bytes;
use world_time::MonotonicInstant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
}

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Bytes,
    pub deadline: Option<MonotonicInstant>,
}

impl HttpRequest {
    pub fn get(url: impl Into<String>) -> RequestBuilder {
        RequestBuilder::new(HttpMethod::Get, url.into())
    }
}

#[derive(Debug, Clone)]
pub struct RequestBuilder {
    request: HttpRequest,
}

impl RequestBuilder {
    pub fn new(method: HttpMethod, url: String) -> Self {
        Self {
            request: HttpRequest {
                method,
                url,
                headers: Vec::new(),
                body: Bytes::new(),
                deadline: None,
            },
        }
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.request.headers.push((name.into(), value.into()));
        self
    }

    pub fn body(mut self, body: impl Into<Bytes>) -> Self {
        self.request.body = body.into();
        self
    }

    pub fn deadline(mut self, deadline: MonotonicInstant) -> Self {
        self.request.deadline = Some(deadline);
        self
    }

    pub fn build(self) -> HttpRequest {
        self.request
    }
}
