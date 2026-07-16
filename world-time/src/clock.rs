use std::future::Future;
use std::time::{Duration, SystemTime};

/// Monotonic time instant — cannot go backwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonotonicInstant(pub Duration);

impl MonotonicInstant {
    pub const ZERO: Self = Self(Duration::ZERO);

    pub fn checked_add(self, duration: Duration) -> Option<Self> {
        self.0.checked_add(duration).map(Self)
    }

    pub fn saturating_add(self, duration: Duration) -> Self {
        Self(self.0.saturating_add(duration))
    }

    pub fn duration_since(self, earlier: Self) -> Duration {
        self.0.saturating_sub(earlier.0)
    }
}

/// Monotonic clock capability — suitable for deadlines and durations.
pub trait MonotonicClock: Send + Sync {
    fn now(&self) -> MonotonicInstant;

    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send;

    fn sleep_until(&self, deadline: MonotonicInstant) -> impl Future<Output = ()> + Send {
        async move {
            let now = self.now();
            if deadline > now {
                self.sleep(deadline.duration_since(now)).await;
            }
        }
    }
}

/// Wall clock capability — system time that may jump (NTP adjustments).
pub trait WallClock: Send + Sync {
    fn system_time(&self) -> SystemTime;
}

/// Object-safe erased monotonic clock for dynamic boundaries.
pub trait DynMonotonicClock: Send + Sync {
    fn now(&self) -> MonotonicInstant;
    fn sleep<'a>(&'a self, duration: Duration) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

impl<C: MonotonicClock> DynMonotonicClock for C {
    fn now(&self) -> MonotonicInstant {
        MonotonicClock::now(self)
    }

    fn sleep<'a>(&'a self, duration: Duration) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(MonotonicClock::sleep(self, duration))
    }
}
