# Service crates: built for fast iteration

The goal is developer speed under kache. An edit should invalidate as few crates as possible. Adding a feature should mean adding code, not editing shared code. Any service should be easy to fake in a test. And each service should say **which services it needs, never which implementation**, so an implementation can change at the deepest level without recompiling anything else.

## Why the shape matters under kache

Cargo rebuilds a crate when anything it depends on changes, transitively. There's no "only the interface changed" shortcut: edit a private function in crate X and every crate downstream of X gets new inputs, so every one of them misses the cache. kache makes unchanged crates free. It can't help a crate whose dependency changed.

So the rule that saves the most time is structural:

> **An implementation crate has no dependents except composition roots.**

Then editing an implementation rebuilds that crate, the assembly crate and the binaries. Everything else is a cache hit, however deep the change.

## The five pieces of a service

```
crates/<area>/<svc>/
  <svc>-api/       the contract: trait(s), types, error enum            depends on: other *-api, tiny type crates
  <svc>-<impl>/    one implementation (engine, reaper, sqlite, http…)   depends on: *-api only (+ its own libraries)
  <svc>-fake/      an in-memory implementation for tests and demos      depends on: <svc>-api
  <svc>-api/src/conformance.rs   behaviour tests any implementation must pass (feature `conformance`)
apps/<app>/assembly/   builds every service, wires them together        depends on: *-api + every chosen impl
apps/<app>/            main(): config → assembly → run                  depends on: assembly
```

### 1. The contract (`*-api`)

```rust
// transport-api/src/lib.rs
pub trait Transport: Send + Sync {
    async fn play(&self, project: ProjectId) -> Result<(), TransportError>;
    async fn position(&self, project: ProjectId) -> Result<Position, TransportError>;
}

/// The handle everything else holds. One name, used everywhere.
pub type TransportRef = std::sync::Arc<dyn DynTransport>;
```

Rules:
- **Dependencies:** other `*-api` crates, `facet`/`serde`, `thiserror`, ID and value-type crates. No tokio, no runtime, no I/O, no implementation crate.
- **Size:** one domain (transport, edit, mix…), roughly 3 to 10 traits. Not one crate per method, and not 45 services in one crate (`daw-proto` today).
- **Adding a capability:** a new trait, in this crate or a new one. A new method on a widely used trait is a reviewed event (see [crate graph, Rule 3](crate-graph.md#rule-3-grow-by-adding-traits-not-by-adding-methods-to-core-traits)).

### 2. `dyn` handles at service boundaries

Services hold each other as `Arc<dyn …>`, not as generic parameters. This is what lets "requires a service" stay separate from "depends on an implementation":

| Field type | What compiles where |
|---|---|
| `struct Edit<T: Transport> { transport: T }` | `Edit<EngineTransport>` is monomorphized in whichever crate names `EngineTransport`. That crate depends on the engine, and soon everything does. This is how Studio's crates ended up depending on `daw-standalone`. |
| `struct Edit { transport: TransportRef }` | `Edit` is compiled once, in its own crate, and never again when the engine changes. |

A service call costs one pointer indirection and one boxed future. For calls made a few times per request or per UI action, that's unmeasurable. The audio thread doesn't call services at all (see "Where a service doesn't make sense" below).

**What architect needs:** its `#[architect::rpc]` / `#[architect::service]` traits use `async fn`, which isn't dyn-compatible. The macro should also emit a dyn twin. The `dynosaur` crate's approach works:

```rust
// emitted next to `trait Transport`
pub trait DynTransport: Send + Sync {
    fn play(&self, project: ProjectId) -> BoxFuture<'_, Result<(), TransportError>>;
    // …one boxed method per method
}
impl<T: Transport> DynTransport for T { /* box each future */ }
impl Transport for std::sync::Arc<dyn DynTransport> { /* forward */ }
```

The vox and HTTP clients and the in-process backends then all fit behind `TransportRef` with no extra code.

### 3. Implementations say what they need, by contract only

Each implementation has **one constructor**, taking a `Deps` struct of contract handles plus its own config:

```rust
// edit-engine/src/lib.rs        [dependencies]: edit-api, transport-api, project-api
pub struct EditDeps {
    pub transport: TransportRef,
    pub projects: ProjectsRef,
}

pub struct EngineEdit { deps: EditDeps, /* own state */ }

impl EngineEdit {
    pub fn new(deps: EditDeps, cfg: EditConfig) -> Self { … }
}

impl edit_api::Items for EngineEdit { … }
```

- The `Deps` struct is the service's `R`, readable at a glance. Adding a dependency means adding a field, and the compiler shows every place that builds one.
- `[dependencies]` lists only `*-api` crates (and self-contained libraries such as DSP or parsers). Never another implementation. A `boundaries.toml` rule enforces this.
- No `Has*` generics inside implementation crates. Generic bounds would move the compiled code to the composition root. Use the `Has*` pattern for *functions* in feature crates, if you like; services use `Deps`.

### 4. Fakes and conformance tests

```rust
// transport-api/src/conformance.rs   (behind feature "conformance", used from dev-dependencies)
pub async fn play_then_position_advances(t: &TransportRef, clock: &ManualClockRef) { … }
pub async fn stop_returns_to_start(t: &TransportRef) { … }

// transport-fake/tests/conformance.rs
#[tokio::test] async fn fake_conforms() { conformance::run_all(&fake()).await }

// transport-engine/tests/conformance.rs
#[tokio::test] async fn engine_conforms() { conformance::run_all(&engine()).await }
```

- **Fakes are real implementations**, in memory and correct, not mocks with expectations. A feature's tests build `EditDeps { transport: transport_fake::new(), … }` and test behaviour.
- **The conformance suite keeps fakes honest**: the same tests run against the fake and every real implementation. architect's greeter does this across wires (`scenario(&impl Greeter)`); this does the same across implementations.
- Only reach for an expectation mock (`mockall`) to assert *that a call happened* ("saving calls `flush` once"). That's rare.
- Testing a feature compiles the feature, the `*-api` crates and the fakes. It never compiles the engine:

```sh
cargo test -p edit-engine     # edit-engine + 3 api crates + fakes; no daw-standalone, no ort, no cpal
```

### 5. One assembly crate per app

```rust
// apps/studio/assembly/src/lib.rs
pub struct Services {
    pub transport: TransportRef,
    pub items: ItemsRef,
    // …
}

pub async fn build(cfg: &Config, scope: &Scope) -> eyre::Result<Services> {
    let engine = daw_engine::Engine::start(&cfg.audio, scope).await?;   // the only place
    let transport: TransportRef = Arc::new(engine.transport());          // engine types appear
    let projects: ProjectsRef = Arc::new(project_engine::Projects::new(…));
    let items: ItemsRef = Arc::new(edit_engine::EngineEdit::new(
        EditDeps { transport: transport.clone(), projects: projects.clone() }, cfg.edit.clone()));
    Ok(Services { transport, items, /* … */ })
}
```

- Plain code, top to bottom. The compiler checks the graph.
- Studio's 61 binaries (one dev binary per view, among others) call `assembly::build` or `assembly::build_fake`, rather than each wiring the engine itself.
- A variant (REAPER as the backend, a headless render node, a web build) is another `build_*` function in the same crate, or its own assembly crate.

## What each kind of change rebuilds

| Change | Rebuilds |
|---|---|
| A function inside an implementation | that implementation, assembly, binaries |
| Swap or rewrite an implementation (a new engine, REAPER instead of standalone) | the new implementation, assembly, binaries |
| A new feature in a new crate | that crate, assembly, binaries |
| A new trait in an `*-api` crate | that api crate and its dependents (one domain's worth) |
| A new method on a widely used trait | its dependents, and every implementation (rare, reviewed) |
| A shared value type (`ProjectId`, `Position`) | everything; keep these crates tiny and stable |

## Where a service doesn't make sense

A service is a seam you *swap* (another implementation, a fake, another process). If nothing will ever be swapped, or the call is on a hot path, it isn't a service:

- **Pure functions and algorithms**: DSP, parsers, codecs, layout, math. Call them directly. Test them with inputs and outputs.
- **The real-time path**: `AudioNode::process` and anything per sample or per block. No `dyn` service calls, no async, no locks, no allocation. Use concrete types or generics. The *engine* is a service; the node graph inside it is plain code.
- **Data and snapshots**: a tempo map, a timeline state or a project file is a value you pass, not something you query call by call.
- **Formats with one reader**: `parse(bytes) -> Model`. Use a trait only once there's a registry of several formats, and even then it's a plain trait, not a DI service.
- **UI components**: props and context. Views get service handles from context; components don't.
- **Telemetry**: `tracing` already separates the facade from its subscriber. Don't wrap it.
- **Config**: a typed struct parsed once and passed to constructors.
- **Private helpers inside one crate.** A trait with one implementation and no fake is just indirection.
