//! Environment configuration and secret capabilities — secrets are not ordinary strings.

mod env;
mod error;
mod protocol;
mod secret;

pub use env::{EnvironmentRead, MapEnvironment, PrefixedEnvironment};
pub use error::EnvError;
pub use protocol::{EnvironmentReadProtocol, SecretReadProtocol};
pub use secret::{Secret, SecretRead, ZeroizingSecret};
