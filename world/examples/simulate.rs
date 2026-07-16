//! Run application logic in a deterministic simulation.

use world::prelude::*;
use world_http::HttpResponse;
use world_sim::Simulation;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let simulation = Simulation::builder(42)
        .stub_http(
            "https://example.com/snapshot",
            HttpResponse::ok(b"simulated snapshot payload".to_vec()),
        )
        .build();

    let outcome = run_simulated(simulation, |sim| async move {
        let response = sim.http.get("https://example.com/snapshot").await?;
        let path = RelativePath::new("snapshot.bin")?;
        sim.filesystem
            .write(
                &path,
                response.body(),
                world_fs::WriteOptions::atomic(),
            )
            .await?;
        Ok::<_, world_http::HttpError>(response.body().len())
    })
    .await;

    println!(
        "simulated {} bytes at determinism {}",
        outcome.value?, outcome.determinism
    );

    Ok(())
}
