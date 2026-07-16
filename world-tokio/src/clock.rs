use world_time::{MonotonicClock, MonotonicInstant, WallClock};
use std::future::Future;
use std::time::{Duration, SystemTime};

/// Tokio-backed monotonic clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct TokioMonotonicClock;

impl MonotonicClock for TokioMonotonicClock {
    fn now(&self) -> MonotonicInstant {
        MonotonicInstant(tokio::time::Instant::now().into_std().elapsed())
    }

    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        tokio::time::sleep(duration)
    }
}

/// System wall clock via std.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl WallClock for SystemClock {
    fn system_time(&self) -> SystemTime {
        SystemTime::now()
    }
}
