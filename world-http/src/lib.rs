//! HTTP as a semantic capability protocol over networking.

mod client;
mod error;
mod protocol;
mod request;
mod response;
mod simulated;

pub use client::HttpClient;
pub use error::{HttpError, HttpErrorKind};
pub use protocol::HttpClientProtocol;
pub use request::{HttpMethod, HttpRequest, RequestBuilder};
pub use response::HttpResponse;
pub use simulated::SimulatedHttpClient;
