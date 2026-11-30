# Dependency injection: Effect's model in plain Rust

In Effect, a program is an `Effect<A, E, R>`. `R` lists the services it still needs, and nothing supplies them until the very end, when `Effect.provide(layer)` runs at the program's edge. Swapping a database, a clock or a runtime means changing the layer you provide, not the program.

Rust gets the same result through the crate graph, with the compiler checking the wiring:

- **Features are written against traits**, which live in small contract crates. The trait is the `Context.Tag`.
- **Implementations live in their own crates.** Each one is a `Layer`.
- **Only the binary depends on implementations.** It builds everything at startup, so `main` plays the part of `Effect.provide`.

Because no feature crate depends on an implementation crate, changing or swapping an implementation recompiles that implementation and the binary, and no feature crate below them. This is the dependency edge the [crate graph guide](crate-graph.md) asks for. In Rust, DI and fast rebuilds are the same rule.

## The concept map

| Effect | Rust |
|---|---|
| `Effect<A, E, R>` | `async fn(…) -> Result<A, E>`, where `R` is the function's parameters or trait bounds |
| `Effect.gen` / `yield*` | `async` / `.await` / `?` (the language already has it, so no monad is needed) |
| `Context.Tag`, `Effect.Service` (the interface) | A trait in a contract crate |
| `Layer` (an implementation and what it needs) | An implementation crate's constructor: `SqliteNotes::new(cfg, &scope).await?` |
| `Layer.provide`, `Layer.merge`, `ManagedRuntime` | The composition root: plain code in `main`. The compiler rejects a missing dependency |
| Layer memoization | Build each service once in `main` and share it with `Arc` |
| `Scope`, `acquireRelease` | `Drop` for synchronous cleanup; a `Scope` of async finalizers run in reverse order (architect has one), since Rust has no async `Drop` |
| Typed errors, `catchTag` | One error enum per service boundary (`thiserror`), handled with `match` |
| `Schedule` | A retry policy value (`architect::schedule`, or `backon`) |
| Fibers, interruption | `tokio::task::JoinSet` / `tokio_util::task::TaskTracker` plus `CancellationToken`, behind a `Spawn` trait (below) |
| `TestClock`, test layers | A `Clock` trait with a manual implementation; in-memory implementations of each contract |
| `Config` | A typed config struct parsed once in `main` and passed to constructors |
| `Schema` | `facet` (the wire) or `serde` derives |

## The layout

```
crates/
  notes-api/       trait NoteRepo, Note, NoteId, RepoError        (contract)
  rt-api/          trait Clock, trait Spawn, Instant              (contract: the runtime)
  notes-archive/   the feature: archive_stale()                   depends on notes-api, rt-api
  notes-sqlite/    impl NoteRepo over sqlite                      (implementation)
  notes-memory/    impl NoteRepo in memory, for tests and demos   (implementation)
  rt-tokio/        impl Clock + Spawn on tokio                    (implementation)
  rt-manual/       impl Clock + Spawn, stepped by hand in tests   (implementation)
apps/
  server/          main: sqlite + tokio
  desktop/         main: memory + tokio
```

Here's what each change rebuilds:

| You change | Rebuilds |
|---|---|
| `notes-sqlite` (a query, its pool, its migrations) | `notes-sqlite`, `apps/server` |
| `rt-tokio` → a different runtime | the new runtime crate, the binaries that pick it |
| `notes-archive` (feature logic) | `notes-archive`, the binaries |
| `notes-api` (the contract) | everything above it, which is why contracts change rarely and on purpose |

## The contract

```rust
// crates/notes-api/src/lib.rs
use std::future::Future;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NoteId(pub u64);

#[derive(Clone, Debug)]
pub struct Note {
    pub id: NoteId,
    pub updated_at: rt_api::Instant,
}

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    #[error("note {0:?} not found")]
    NotFound(NoteId),
    #[error("storage unavailable: {0}")]
    Unavailable(String),
}

pub trait NoteRepo: Send + Sync {
    fn updated_before(
        &self,
        cutoff: rt_api::Instant,
    ) -> impl Future<Output = Result<Vec<Note>, RepoError>> + Send;

    fn archive(&self, id: NoteId) -> impl Future<Output = Result<(), RepoError>> + Send;
}
```

## The runtime is a service too

This is what makes runtimes swappable. Feature code never names `tokio`: no `tokio::spawn`, no `tokio::time::sleep`, no `Instant::now()`. Each of those ties the feature to one runtime and one clock. It asks for them as services instead:

```rust
// crates/rt-api/src/lib.rs
use std::{future::Future, pin::Pin, time::Duration};

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(pub u64); // ms since the epoch; the implementation decides where "now" comes from

pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;
    fn sleep(&self, d: Duration) -> BoxFuture<()>;
}

pub trait Spawn: Send + Sync {
    fn spawn(&self, task: BoxFuture<()>);
}
```

Runtime-bound libraries (sqlx, reqwest, axum, iroh) are fine **inside implementation crates**, because only binaries depend on those crates.

## The feature

A feature names what it needs and nothing more. There are two ways to write that, and both keep implementations out of the feature crate.

**1. Plain parameters (the default).** Use this for most functions; it's the honest signature from the `perfect-functions` skill.

```rust
// crates/notes-archive/src/lib.rs
use notes_api::{NoteRepo, RepoError};
use rt_api::{Clock, Instant};

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

pub async fn archive_stale(
    repo: &impl NoteRepo,
    clock: &impl Clock,
    max_age_ms: u64,
) -> Result<usize, ArchiveError> {
    let cutoff = Instant(clock.now().0.saturating_sub(max_age_ms));
    let stale = repo.updated_before(cutoff).await?;
    for note in &stale {
        repo.archive(note.id).await?;
    }
    Ok(stale.len())
}
```

**2. An environment, Effect's `R`.** Use this for a long-lived service with many dependencies, where passing six parameters through every call gets noisy. Each capability is a small `Has*` trait, and the feature lists the ones it needs in its bounds:

```rust
// in the contract crates, next to each trait
pub trait HasNotes { type Notes: NoteRepo; fn notes(&self) -> &Self::Notes; }
pub trait HasClock { type Clock: Clock;    fn clock(&self) -> &Self::Clock; }

// in the feature: the requirements are in the type, like Effect's R
pub async fn archive_stale_in(env: &(impl HasNotes + HasClock)) -> Result<usize, ArchiveError> {
    archive_stale(env.notes(), env.clock(), 30 * 24 * 3600 * 1000).await
}
```

Call the inner function with the pieces (`env.notes()`) rather than handing the whole `env` all the way down. Otherwise every function quietly depends on everything, the same failure as a service locator.

Both are generic, so they're compiled where they're instantiated, in the binary. A changed implementation recompiles the binary, never `notes-archive`. Where you'd rather keep the binary's compile work small, take `&dyn NoteRepo` instead (see [Rule 5](crate-graph.md#rule-5-dyn-at-crate-boundaries-generics-inside-crates)); for a `dyn` async trait, return `BoxFuture` as `Clock::sleep` does.

## The end of the chain: `main`

Every implementation crate exports a constructor: its layer. Like an Effect layer, it takes its config and the services it needs, may acquire resources, and registers their cleanup on the scope.

```rust
// crates/notes-sqlite/src/lib.rs
pub struct SqliteNotes { pool: sqlx::SqlitePool }

impl SqliteNotes {
    pub async fn new(url: &str, scope: &architect::Scope) -> Result<Self, sqlx::Error> {
        let pool = sqlx::SqlitePool::connect(url).await?;
        let closing = pool.clone();
        scope.defer(move || async move { closing.close().await });
        Ok(Self { pool })
    }
}
// impl NoteRepo for SqliteNotes { … }
```

The binary builds the whole graph in ordinary async code. The type checker is the planner: if a dependency is missing or has the wrong type, it doesn't compile.

```rust
// apps/server/src/main.rs
struct App {
    notes: SqliteNotes,
    clock: rt_tokio::SystemClock,
}
impl HasNotes for App { type Notes = SqliteNotes;           fn notes(&self) -> &SqliteNotes { &self.notes } }
impl HasClock for App { type Clock = rt_tokio::SystemClock; fn clock(&self) -> &Self::Clock { &self.clock } }

#[tokio::main]
async fn main() -> eyre::Result<()> {
    let cfg = Config::from_env()?;            // Config, parsed once
    let scope = architect::Scope::new();      // teardown, in reverse order

    let app = App {
        notes: SqliteNotes::new(&cfg.database_url, &scope).await?,
        clock: rt_tokio::SystemClock,
    };

    let archived = notes_archive::archive_stale_in(&app).await?;
    tracing::info!(archived, "archived stale notes");

    scope.close().await;
    Ok(())
}
```

The desktop binary is the same code with `NotesMemory` in place of `SqliteNotes`. A test uses `NotesMemory` and `ManualClock`:

```rust
// crates/notes-archive/tests/archive.rs   (dev-dependencies: notes-memory, rt-manual)
#[tokio::test]
async fn archives_notes_older_than_max_age() {
    let clock = rt_manual::ManualClock::at(Instant(10_000));
    let repo = notes_memory::NotesMemory::with([note(1, 1_000), note(2, 9_500)]);

    let n = notes_archive::archive_stale(&repo, &clock, 5_000).await.unwrap();

    assert_eq!(n, 1);
    assert!(repo.is_archived(NoteId(1)));
}
```

Dev-dependencies don't reach a crate's dependents, so a feature can test against any implementation without pulling it into anything above it.

## What not to do

These all turn compile errors into runtime errors, the opposite of what Effect is for:

- **Type-map containers or service locators** (`anymap`, a `HashMap<TypeId, Box<dyn Any>>`, `ctx.get::<T>()`). A missing service becomes a panic at runtime.
- **String-keyed planners for static wiring** (`requires: ["db"]`). For a graph known when the code is written, the type checker already does this. Keep a planner only for graphs that are put together at runtime, such as extensions loaded from a registry.
- **DI frameworks with macros** (for example `shaku`). They add a second language for something constructors already do.
- **A facade crate that re-exports the implementation behind a feature** (`daw/standalone`). This undoes the whole design, see [Rule 2](crate-graph.md#rule-2-no-facade-crates-that-re-export-implementations).
- **Globals and `OnceLock` singletons for services.** They are DI with the wiring hidden, and tests can't swap them.
- **Naming the runtime in feature code** (`tokio::spawn`, `tokio::time`, `std::time::Instant::now()`). Ask for `Spawn` and `Clock`.

## Checklist

- [ ] Every service a feature uses is a trait from a contract crate.
- [ ] The feature crate's `[dependencies]` list no implementation crates (tests can, under `[dev-dependencies]`).
- [ ] No `tokio::`, clock or global reads in feature code.
- [ ] Each implementation has one constructor that takes its config and dependencies and registers its cleanup on the `Scope`.
- [ ] Only `main` (or a test) calls constructors.
- [ ] Each service has its own error enum, and callers `match` on it.
