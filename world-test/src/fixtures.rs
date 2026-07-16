use world_core::path::RelativePath;
use world_fs::{AtomicFileWriter, AtomicWriter, DirectoryRead, MemoryDirectory};
use world_http::{HttpClient, SimulatedHttpClient};
use world_random::SeededRandom;
use world_record::journal::InMemoryJournal;
use world_time::{ManualClock, MonotonicClock};

/// Pre-built test world with in-memory capabilities.
pub struct TestWorld {
    pub clock: ManualClock,
    pub random: SeededRandom,
    pub http: SimulatedHttpClient,
    pub dir: MemoryDirectory,
    pub journal: InMemoryJournal,
}

impl TestWorld {
    pub fn new(seed: u64) -> Self {
        Self {
            clock: ManualClock::new(),
            random: SeededRandom::from_seed(seed),
            http: SimulatedHttpClient::new(),
            dir: MemoryDirectory::new(),
            journal: InMemoryJournal::new(),
        }
    }

    pub fn stub_http(mut self, url: impl Into<String>, body: impl Into<bytes::Bytes>) -> Self {
        self.http = self.http.stub_ok(url, body);
        self
    }

    pub fn output(&self) -> AtomicWriter<MemoryDirectory> {
        AtomicWriter::new(self.dir.clone())
    }
}

/// Example sync function using explicit capabilities — from the RFC.
pub async fn test_sync_world(
    net: &impl HttpClient,
    output: &impl AtomicFileWriter,
    clock: &impl MonotonicClock,
) -> Result<(), Box<dyn std::error::Error>> {
    const URL: &str = "https://example.com/data";
    const RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(100);

    let response = net.get(URL).await?;
    let path = RelativePath::new("out.bin")?;
    output.replace(&path, response.body().clone()).await?;
    clock.sleep(RETRY_DELAY).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sync_with_test_world() {
        let world = TestWorld::new(42).stub_http("https://example.com/data", b"payload".as_slice());
        test_sync_world(&world.http, &world.output(), &world.clock)
            .await
            .unwrap();
        let path = RelativePath::new("out.bin").unwrap();
        let data = world.dir.read(&path).await.unwrap();
        assert_eq!(&data[..], b"payload");
    }
}
