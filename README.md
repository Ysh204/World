# World

##Incomplete

**World is a protocol for explicit, composable capabilities and observable effects — not one universal trait.**

Every interaction with the outside world occurs through explicit authority-bearing values whose semantics can be interpreted, observed, restricted, simulated, and replayed.

## Architecture

```
Capability protocols     →  What may be requested?
Interpretation layers    →  What does the request do?
Execution domains        →  What controls program evolution?
Journal                  →  What happened?
```

### Crate layout

| Crate | Purpose |
|-------|---------|
| `world-core` | Stable vocabulary: determinism levels, journal events, capability IDs |
| `world-time` | Monotonic and wall clock protocols |
| `world-random` | Seeded random streams and secure entropy |
| `world-fs` | Directory-oriented filesystem capabilities |
| `world-net` | DNS and TCP capabilities |
| `world-http` | Semantic HTTP client protocol |
| `world-env` | Environment and secret capabilities |
| `world-process` | Process spawn capabilities |
| `world-record` | Effect recording layers |
| `world-replay` | Strict, causal, and hybrid replay |
| `world-sim` | Deterministic simulation |
| `world-journal` | Facade over record, replay, and sim |
| `world-tokio` | Native Tokio runtime adapters |
| `world-macros` | `WorldView` derive for application bundles |
| `world-cli` | Journal inspection CLI (`world journal …`) |
| `world` | Curated facade with feature flags |

## Quick start

```rust
use world::prelude::*;

async fn sync(
    net: &impl HttpClient,
    output: &impl AtomicFileWriter,
    clock: &impl MonotonicClock,
) -> Result<(), Box<dyn std::error::Error>> {
    let response = net.get("https://example.com/data").await?;
    output
        .replace(&RelativePath::new("out.bin")?, response.body().clone())
        .await?;
    clock.sleep(std::time::Duration::from_millis(100)).await;
    Ok(())
}
```

Applications may bundle capabilities into world views — the framework does **not** impose one omniscient `World` trait:

```rust
trait SyncWorld {
    type Net: HttpClient;
    type Output: AtomicFileWriter;
    type Clock: MonotonicClock;

    fn net(&self) -> &Self::Net;
    fn output(&self) -> impl AtomicFileWriter;
    fn clock(&self) -> &Self::Clock;
}
```

## Execution modes

```rust
// Native — D0 uncontrolled
world_tokio::run_native(|world| async { /* ... */ }).await?;

// Recorded — D1 observable
let journal = InMemoryJournal::new();
let client = Record::new(real_client, journal.clone(), task_id, cap_id);

// Replay — D2 effect-deterministic
let replay = ReplayHttpClient::from_journal(&journal, ReplayMode::Strict);

// Simulated — D3 schedule-deterministic
let outcome = run_simulated(
    Simulation::from_seed(42),
    |sim| async { /* ... */ },
).await;
```

## Determinism ladder

| Level | Guarantee |
|-------|-----------|
| D0 | Capabilities explicit; escapes possible |
| D1 | Declared effects recorded |
| D2 | Same journal → same capability results |
| D3 | Scheduling and virtual time repeat |
| D4 | All external effects mediated or blocked |
| D5 | Bitwise identical (platform-specific) |

## Core principles

1. No universal mega-trait
2. Authority follows possession
3. Capabilities are narrow and splittable
4. Semantics precede adapters
5. Business logic remains ordinary Rust
6. Recording is structural, not hidden instrumentation
7. Determinism is explicitly graded, never implied
8. Replay validates requests, not just responses
9. The core does not depend on Tokio

## Examples

```bash
cargo run --example sync
cargo run --example record_replay
cargo run --example simulate
cargo test --workspace
cargo run -p world-cli -- journal info /path/to/journal.jsonl
```

## License

MIT 
