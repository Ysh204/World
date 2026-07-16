use crate::clock::{MonotonicClock, MonotonicInstant};
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Manual clock for tests and simulation — time advances only when explicitly ticked.
#[derive(Debug, Clone)]
pub struct ManualClock {
    now: Arc<Mutex<MonotonicInstant>>,
    waiters: Arc<Mutex<Vec<MonotonicInstant>>>,
}

impl ManualClock {
    pub fn new() -> Self {
        Self {
            now: Arc::new(Mutex::new(MonotonicInstant::ZERO)),
            waiters: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn now(&self) -> MonotonicInstant {
        *self.now.lock().unwrap()
    }

    pub fn advance(&self, duration: Duration) {
        {
            let mut now = self.now.lock().unwrap();
            *now = MonotonicInstant(now.0.saturating_add(duration));
        }
        self.wake_ready();
    }

    pub fn set(&self, instant: MonotonicInstant) {
        *self.now.lock().unwrap() = instant;
        self.wake_ready();
    }

    fn wake_ready(&self) {
        let now = *self.now.lock().unwrap();
        let mut waiters = self.waiters.lock().unwrap();
        waiters.retain(|deadline| *deadline > now);
    }
}

impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for ManualClock {
    fn now(&self) -> MonotonicInstant {
        ManualClock::now(self)
    }

    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        let deadline = self.now().saturating_add(duration);
        ManualSleep {
            clock: self.clone(),
            deadline,
            registered: false,
        }
    }
}

struct ManualSleep {
    clock: ManualClock,
    deadline: MonotonicInstant,
    registered: bool,
}

impl Future for ManualSleep {
    type Output = ();

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        if self.clock.now() >= self.deadline {
            return std::task::Poll::Ready(());
        }
        if !self.registered {
            self.clock.waiters.lock().unwrap().push(self.deadline);
            self.registered = true;
        }
        // Re-poll when time is advanced externally.
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }
}

/// Virtual clock driven by a deterministic scheduler — same interface as ManualClock.
pub type VirtualClock = ManualClock;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn manual_clock_advances() {
        let clock = ManualClock::new();
        assert_eq!(clock.now(), MonotonicInstant::ZERO);
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.now(), MonotonicInstant(Duration::from_secs(1)));
    }
}
