use std::time::Duration;

/// Deterministic pseudorandom source — typically `&mut self` to avoid scheduling coupling.
pub trait RandomSource: Send {
    fn fill(&mut self, output: &mut [u8]);

    fn u64(&mut self) -> u64 {
        let mut buf = [0u8; 8];
        self.fill(&mut buf);
        u64::from_le_bytes(buf)
    }

    fn duration(&mut self, range: std::ops::Range<Duration>) -> Duration {
        let span = range.end.saturating_sub(range.start);
        if span.is_zero() {
            return range.start;
        }
        let nanos = span.as_nanos().min(u64::MAX as u128) as u64;
        let offset = self.u64() % (nanos + 1);
        range.start + Duration::from_nanos(offset)
    }
}

/// Secure entropy — separate capability from seeded simulation randomness.
pub trait SecureEntropy: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    fn try_fill(&self, output: &mut [u8]) -> Result<(), Self::Error>;
}
