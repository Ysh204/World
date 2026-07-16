use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Explicit revocation wrapper for capabilities that must be attenuable at runtime.
///
/// Non-revocable capabilities remain zero-cost; revocation is opt-in.
pub struct Revocable<C> {
    inner: C,
    revoked: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("capability has been revoked")]
pub struct RevocationError;

impl<C> Revocable<C> {
    pub fn new(capability: C) -> (Self, Revoker) {
        let revoked = Arc::new(AtomicBool::new(false));
        (
            Self {
                inner: capability,
                revoked: Arc::clone(&revoked),
            },
            Revoker { revoked },
        )
    }

    pub fn check(&self) -> Result<(), RevocationError> {
        if self.revoked.load(Ordering::Acquire) {
            Err(RevocationError)
        } else {
            Ok(())
        }
    }

    pub fn inner(&self) -> Result<&C, RevocationError> {
        self.check()?;
        Ok(&self.inner)
    }

    pub fn into_inner(self) -> Result<C, RevocationError> {
        self.check()?;
        Ok(self.inner)
    }
}

/// Handle that revokes a wrapped capability.
#[derive(Clone)]
pub struct Revoker {
    revoked: Arc<AtomicBool>,
}

impl Revoker {
    pub fn revoke(&self) {
        self.revoked.store(true, Ordering::Release);
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked.load(Ordering::Acquire)
    }
}
