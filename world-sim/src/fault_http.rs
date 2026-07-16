use crate::fault::FaultPolicy;
use std::sync::Mutex;
use world_http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use world_random::ChoiceStream;
use world_time::{MonotonicClock, VirtualClock};

/// HTTP layer that injects faults (drops, delays) using a seeded choice stream.
pub struct FaultHttpClient<I> {
    inner: I,
    policy: FaultPolicy,
    choices: Mutex<ChoiceStream>,
    clock: Option<VirtualClock>,
}

impl<I> FaultHttpClient<I> {
    pub fn new(inner: I, policy: FaultPolicy, choices: ChoiceStream) -> Self {
        Self {
            inner,
            policy,
            choices: Mutex::new(choices),
            clock: None,
        }
    }

    pub fn with_clock(mut self, clock: VirtualClock) -> Self {
        self.clock = Some(clock);
        self
    }
}

impl<I: HttpClient> HttpClient for FaultHttpClient<I> {
    async fn request(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let url = request.url.clone();
        let should_drop = {
            let mut choices = self.choices.lock().unwrap();
            self.policy.should_drop(&mut choices, &format!("drop:{url}"))
        };
        if should_drop {
            return Err(HttpError::Connection(format!("simulated drop for {url}")));
        }

        if self.policy.delay_ms > 0 {
            if let Some(clock) = &self.clock {
                clock
                    .sleep(std::time::Duration::from_millis(self.policy.delay_ms))
                    .await;
            } else {
                tokio::time::sleep(std::time::Duration::from_millis(self.policy.delay_ms)).await;
            }
        }

        self.inner.request(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_http::simulated::SimulatedHttpClient;
    use world_random::SeededRandom;

    #[tokio::test]
    async fn always_drop_policy() {
        let inner = SimulatedHttpClient::new().stub_ok("https://x.com", &b"ok"[..]);
        let choices = SeededRandom::from_seed(1).branch("test");
        let policy = FaultPolicy {
            drop_probability: 1.0,
            delay_ms: 0,
        };
        let client = FaultHttpClient::new(inner, policy, choices);
        assert!(client.get("https://x.com").await.is_err());
    }
}
