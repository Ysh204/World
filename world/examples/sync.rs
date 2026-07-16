//! Sync example from the World Architecture RFC.

use std::time::Duration;
use world::prelude::*;
use world_test::TestWorld;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let world = TestWorld::new(42).stub_http("https://example.com/data", b"hello, world");

    sync(&world.http, &world.output(), &world.clock).await?;

    let path = RelativePath::new("snapshot.bin")?;
    let data = world.dir.read(&path).await?;
    println!("wrote {} bytes", data.len());

    Ok(())
}

async fn sync(
    net: &impl HttpClient,
    output: &impl AtomicFileWriter,
    clock: &impl MonotonicClock,
) -> Result<(), Box<dyn std::error::Error>> {
    const URL: &str = "https://example.com/data";
    const RETRY_DELAY: Duration = Duration::from_millis(100);

    let response = net.get(URL).await?;
    let path = RelativePath::new("snapshot.bin")?;
    output.replace(&path, response.body().clone()).await?;
    clock.sleep(RETRY_DELAY).await;
    Ok(())
}

trait SyncWorld {
    type Net: HttpClient;
    type Output: AtomicFileWriter;
    type Clock: MonotonicClock;

    fn net(&self) -> &Self::Net;
    fn output(&self) -> Self::Output;
    fn clock(&self) -> &Self::Clock;
}

async fn sync_world(world: &impl SyncWorldHelper) -> Result<(), Box<dyn std::error::Error>> {
    sync(world.net(), &world.output(), world.clock()).await
}

trait SyncWorldHelper {
    fn net(&self) -> &impl HttpClient;
    fn output(&self) -> impl AtomicFileWriter;
    fn clock(&self) -> &impl MonotonicClock;
}

impl SyncWorldHelper for TestWorld {
    fn net(&self) -> &impl HttpClient {
        &self.http
    }

    fn output(&self) -> impl AtomicFileWriter {
        self.output()
    }

    fn clock(&self) -> &impl MonotonicClock {
        &self.clock
    }
}

#[allow(dead_code)]
async fn demo_world_view(world: &TestWorld) -> Result<(), Box<dyn std::error::Error>> {
    sync_world(world).await
}
