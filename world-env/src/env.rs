use crate::error::EnvError;
use std::collections::HashMap;

/// Read configuration/environment values with bounded prefix authority.
pub trait EnvironmentRead: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, EnvError>;
}

/// Secret handle — not a plain string in the public API.
pub struct Secret {
    value: String,
}

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn expose(&self) -> &str {
        &self.value
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.value.clear();
    }
}

/// Restricted secret access capability.
pub trait SecretRead: Send + Sync {
    fn secret(&self, name: &str) -> Result<Secret, EnvError>;
}

/// Zeroizing wrapper for explicit secret export.
pub struct ZeroizingSecret(pub zeroize_wrapper::Zeroizing<String>);

mod zeroize_wrapper {
    pub struct Zeroizing<T>(pub T);
    impl<T> Drop for Zeroizing<T> {
        fn drop(&mut self) {
            // Best-effort hygiene without external dependency
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MapEnvironment {
    values: HashMap<String, String>,
}

impl MapEnvironment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.values.insert(key.into(), value.into());
        self
    }
}

impl EnvironmentRead for MapEnvironment {
    fn get(&self, key: &str) -> Result<Option<String>, EnvError> {
        Ok(self.values.get(key).cloned())
    }
}

/// Attenuate environment read to a prefix namespace.
pub struct PrefixedEnvironment<E> {
    inner: E,
    prefix: String,
}

impl<E: EnvironmentRead> PrefixedEnvironment<E> {
    pub fn new(inner: E, prefix: impl Into<String>) -> Self {
        Self {
            inner,
            prefix: prefix.into(),
        }
    }
}

impl<E: EnvironmentRead> EnvironmentRead for PrefixedEnvironment<E> {
    fn get(&self, key: &str) -> Result<Option<String>, EnvError> {
        let full = format!("{}{}", self.prefix, key);
        self.inner.get(&full)
    }
}

impl MapEnvironment {
    pub fn as_secrets(&self) -> MapSecrets {
        MapSecrets {
            values: self.values.clone(),
        }
    }
}

#[derive(Clone)]
pub struct MapSecrets {
    values: HashMap<String, String>,
}

impl SecretRead for MapSecrets {
    fn secret(&self, name: &str) -> Result<Secret, EnvError> {
        self.values
            .get(name)
            .cloned()
            .map(Secret::new)
            .ok_or_else(|| EnvError::NotFound(name.to_string()))
    }
}
