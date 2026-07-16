use crate::error::HttpError;
use crate::request::{HttpRequest, RequestBuilder};
use crate::response::HttpResponse;
use std::future::Future;

/// Semantic HTTP client capability.
pub trait HttpClient: Send + Sync {
    fn request(
        &self,
        request: HttpRequest,
    ) -> impl Future<Output = Result<HttpResponse, HttpError>> + Send;

    fn get(
        &self,
        url: impl Into<String>,
    ) -> impl Future<Output = Result<HttpResponse, HttpError>> + Send {
        let request = HttpRequest::get(url).build();
        async move { self.request(request).await }
    }
}

/// Object-safe HTTP client for dynamic boundaries.
pub trait DynHttpClient: Send + Sync {
    fn request<'a>(
        &'a self,
        request: HttpRequest,
    ) -> std::pin::Pin<
        Box<dyn Future<Output = Result<HttpResponse, HttpError>> + Send + 'a>,
    >;
}

impl<C: HttpClient> DynHttpClient for C {
    fn request<'a>(
        &'a self,
        request: HttpRequest,
    ) -> std::pin::Pin<
        Box<dyn Future<Output = Result<HttpResponse, HttpError>> + Send + 'a>,
    > {
        Box::pin(self.request(request))
    }
}

/// Convenience extension for building requests from a client reference.
pub trait HttpClientExt: HttpClient {
    fn request_builder(&self, url: impl Into<String>) -> RequestBuilder {
        HttpRequest::get(url)
    }
}

impl<T: HttpClient> HttpClientExt for T {}
