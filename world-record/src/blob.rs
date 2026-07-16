use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use world_core::id::{Digest, PayloadRef};

/// Content-addressed blob store for large journal payloads.
#[derive(Debug, Clone, Default)]
pub struct BlobStore {
    inner: Arc<RwLock<HashMap<Digest, Vec<u8>>>>,
}

impl BlobStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn store(&self, data: &[u8]) -> Digest {
        let digest = digest_bytes(data);
        self.inner.write().unwrap().insert(digest.clone(), data.to_vec());
        digest
    }

    pub fn get(&self, digest: &Digest) -> Option<Vec<u8>> {
        self.inner.read().unwrap().get(digest).cloned()
    }

    pub fn payload_ref(&self, data: &[u8]) -> PayloadRef {
        if data.len() <= 4096 {
            PayloadRef::Inline(data.to_vec())
        } else {
            PayloadRef::Blob(self.store(data))
        }
    }

    pub fn resolve(&self, payload: &PayloadRef) -> Option<Vec<u8>> {
        match payload {
            PayloadRef::Inline(bytes) => Some(bytes.clone()),
            PayloadRef::Blob(digest) => self.get(digest),
            PayloadRef::Redacted { .. } => None,
            PayloadRef::None => Some(Vec::new()),
        }
    }

    pub fn len(&self) -> usize {
        self.inner.read().unwrap().len()
    }
}

pub fn digest_bytes(data: &[u8]) -> Digest {
    let hash = Sha256::digest(data);
    Digest::from_bytes(hash.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_payload_becomes_blob() {
        let store = BlobStore::new();
        let data = vec![0u8; 5000];
        let payload = store.payload_ref(&data);
        assert!(matches!(payload, PayloadRef::Blob(_)));
        let resolved = store.resolve(&payload).unwrap();
        assert_eq!(resolved.len(), 5000);
    }
}
