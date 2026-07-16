//! Unreliable network simulation drops requests deterministically by seed.

use world::prelude::*;
use world_sim::{FaultPolicy, NetworkModel, Simulation};

#[tokio::test]
async fn unreliable_network_can_drop() {
    let sim = Simulation::builder(99)
        .with_network(NetworkModel::Unreliable(FaultPolicy {
            drop_probability: 1.0,
            delay_ms: 0,
        }))
        .stub_http("https://example.com", HttpResponse::ok(&b"ok"[..]))
        .build();

    let err = sim.http.get("https://example.com").await;
    assert!(err.is_err());
}

#[tokio::test]
async fn reliable_network_succeeds() {
    let sim = Simulation::builder(1)
        .stub_http("https://example.com", HttpResponse::ok(&b"ok"[..]))
        .build();

    let resp = sim.http.get("https://example.com").await.unwrap();
    assert_eq!(&resp.body[..], b"ok");
}
