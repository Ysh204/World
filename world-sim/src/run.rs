use crate::simulation::Simulation;
use world_core::determinism::DeterminismLevel;
use std::future::Future;

/// Outcome of a simulated execution.
#[derive(Debug)]
pub struct SimulatedOutcome<T> {
    pub value: T,
    pub determinism: DeterminismLevel,
    pub seed: u64,
}

/// Run an application against a simulation environment.
pub async fn run_simulated<F, Fut, T>(
    mut simulation: Simulation,
    app: F,
) -> SimulatedOutcome<T>
where
    F: FnOnce(&mut Simulation) -> Fut,
    Fut: Future<Output = T>,
{
    let seed = simulation.seed;
    let value = app(&mut simulation).await;
    SimulatedOutcome {
        value,
        determinism: DeterminismLevel::D3ScheduleDeterministic,
        seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::Simulation;
    use world_http::{HttpClient, HttpResponse};

    #[tokio::test]
    async fn simulated_run() {
        let sim = Simulation::builder(42)
            .stub_http("https://example.com", HttpResponse::ok(&b"data"[..]))
            .build();

        let outcome = run_simulated(sim, |sim| async move {
            sim.http.get("https://example.com").await.unwrap()
        })
        .await;

        assert_eq!(&outcome.value.body[..], b"data");
        assert_eq!(outcome.seed, 42);
    }
}
