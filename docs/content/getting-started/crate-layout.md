+++
title = "Crate Layout"
weight = 1
+++

Every capability is a **service**: a trait in a small *contract* crate. Its *implementations* live in crates of their own, and nothing depends on an implementation except the one crate that wires the app together. A service that needs another service depends on that service's contract, never on its implementation.

That one rule is what lets you rewrite an engine, swap a database or replace a runtime and recompile only the crate you changed and the app. It's also what makes every service easy to fake in a test, and what keeps each crate small enough to read in one sitting.

Rust gets this from the crate graph, and the compiler checks the wiring.

## Why the layout matters: what an edit rebuilds

Cargo rebuilds a crate when anything it depends on changes, however deep. There's no shortcut for "only a private function changed". Change one function in crate X and every crate downstream of X has new inputs, so none of them can come from the cache (kache, sccache, CI caches all miss). **A change costs as many crates as sit above it**, whatever its size.

Measured on two workspaces with the same features and the same engine (`examples/rebuild-cost` builds both), after one edit to a private function inside the engine:

| Shape | Crates rebuilt | Does testing one feature compile the engine? |
|---|---|---|
| A facade that re-exports the engine, features using it generically | **11 of 12** | yes |
| Contracts, implementations, an assembly crate | **3 of 13**: the engine, the assembly, the app | no |

In Studio before this layout, two methods added to the engine's plugin trait in `daw-standalone` rebuilt **89** workspace crates, because the `daw` crate everything used re-exported the engine behind a feature.

## The four kinds of crate

| Kind | Holds | May depend on | Depended on by |
|---|---|---|---|
| **Contract** (the bare name: `transport`) | Traits, the types they use, their error enums | Other contracts, small value-type crates, `serde`/`facet`, `thiserror` | Anyone |
| **Implementation** (`transport-engine`, `transport-reaper`, `users-sqlite`, …) | One implementation of a contract | Contracts, and self-contained libraries | **Only** the assembly crate, and its own tests |
| **Fake** (`transport-fake`) | An in-memory implementation for tests and demos | Its contract | Tests (`[dev-dependencies]`), demo apps |
| **Assembly** (`apps/<app>/assembly`) | Builds every service and hands each its dependencies | Everything it wires | The app's binaries |

A fifth kind is fine to depend on from anywhere: a **self-contained library**, such as a DSP filter, a parser or a codec. It's code, but it knows nothing about the app and rarely changes shape, so it's used directly, not as a service.

```text
crates/
  transport/
    transport/           the contract: trait Transport, Position, TransportError
    transport-engine/    impl Transport on the audio engine
    transport-fake/      impl Transport in memory, for tests
  edit/
    edit/                the contract: trait Edit, EditError
    edit-engine/         impl Edit; needs a Transport, by contract
    edit-fake/
apps/
  studio/
    assembly/            builds every service, wires them together
    src/main.rs          config, then assembly::build(), then run
```

## Naming

**The contract takes the bare name; every implementation says which one it is.** `transport` is the contract, so code reads `transport::Transport`. Its implementations are `transport-engine`, `transport-reaper`, `transport-http`, and its fake is `transport-fake`. That's how the Rust crates everyone uses are named: `log` and `env_logger`, `digest` and `sha2`, `embedded-hal` and the per-chip HALs.

| Suffix for the contract | Why not |
|---|---|
| `-api` | most readers hear an HTTP or RPC API |
| `-proto` | means a wire protocol, and Studio already uses it that way. Keep it for contracts that really are wire formats |
| `-domain` | suggests a domain model with logic in it |
| `-types` | suggests data only, but a contract also holds traits and errors |
| `-core` | means "the minimal stable part" in the ecosystem (`rand_core`), but our repos already use it for implementations (`engine-core`) |
| `-contract`, `-interface` | accurate, but long and unusual in Rust |

The bare name has one risk, and it's the one Studio hit: `daw` was bare-named, then grew a feature that re-exported the engine, and 89 crates ended up depending on the engine through it. So **a bare-named crate is a contract and nothing else**, and `boundaries.toml` marks each one `kind = "contract"` and fails the build if it depends on an implementation.

## One service, end to end

Each module below stands for one crate from the tree above.

```rust
# use std::sync::Arc;
// ── crates/transport/transport (the contract) ───────────────────────────
pub mod transport {
    #[derive(Debug, thiserror::Error, PartialEq)]
    pub enum TransportError {
        #[error("no project is open")]
        NoProject,
    }

    pub trait Transport: Send + Sync {
        fn play(&self) -> Result<(), TransportError>;
        fn is_playing(&self) -> bool;
    }

    /// The handle everyone holds.
    pub type TransportRef = std::sync::Arc<dyn Transport>;
}

// ── crates/transport/transport-engine ───────────────────────────────────
pub mod transport_engine {
    use super::transport::{Transport, TransportError};
#     use std::sync::atomic::{AtomicBool, Ordering};

    pub struct EngineTransport {
        project_open: bool,
        playing: AtomicBool,
    }

    impl EngineTransport {
        pub fn new(project_open: bool) -> Self {
            Self { project_open, playing: AtomicBool::new(false) }
        }
    }

    impl Transport for EngineTransport {
        fn play(&self) -> Result<(), TransportError> {
            if !self.project_open {
                return Err(TransportError::NoProject);
            }
            self.playing.store(true, Ordering::Relaxed);
            Ok(())
        }
        fn is_playing(&self) -> bool {
            self.playing.load(Ordering::Relaxed)
        }
    }
}

// ── crates/transport/transport-fake ─────────────────────────────────────
pub mod transport_fake {
    use super::transport::{Transport, TransportError};
#     use std::sync::Mutex;

    /// Records what it was asked to do.
    #[derive(Default)]
    pub struct FakeTransport {
        pub plays: Mutex<u32>,
    }

    impl Transport for FakeTransport {
        fn play(&self) -> Result<(), TransportError> {
            *self.plays.lock().unwrap() += 1;
            Ok(())
        }
        fn is_playing(&self) -> bool {
            *self.plays.lock().unwrap() > 0
        }
    }
}

// ── crates/edit/edit-engine: needs a Transport, names only its contract ─
pub mod edit_engine {
    use super::transport::{TransportError, TransportRef};

    /// What this service needs. Its `R`.
    pub struct EditDeps {
        pub transport: TransportRef,
    }

    pub struct Edit {
        deps: EditDeps,
    }

    impl Edit {
        pub fn new(deps: EditDeps) -> Self {
            Self { deps }
        }

        /// Play the selection to hear it.
        pub fn audition(&self) -> Result<(), TransportError> {
            self.deps.transport.play()
        }
    }
}

// ── apps/studio/assembly: the only place an implementation is named ─────
pub mod assembly {
    use super::{edit_engine::{Edit, EditDeps}, transport::TransportRef, transport_engine::EngineTransport};
#     use std::sync::Arc;

    pub fn build() -> Edit {
        let transport: TransportRef = Arc::new(EngineTransport::new(true));
        Edit::new(EditDeps { transport })
    }
}

# fn main() {
// The app:
assert_eq!(assembly::build().audition(), Ok(()));

// A test of edit-engine, with the fake and no engine at all:
let fake = Arc::new(transport_fake::FakeTransport::default());
let edit = edit_engine::Edit::new(edit_engine::EditDeps { transport: fake.clone() });
edit.audition().unwrap();
assert_eq!(*fake.plays.lock().unwrap(), 1);
# }
```

Here's what each piece buys:

- **`edit-engine` names `TransportRef`, never `EngineTransport`.** Its `Cargo.toml` lists `transport` and nothing from the engine, so rewriting the engine never rebuilds it.
- **Services hold each other as `Arc<dyn Trait>`.** If `Edit` were generic (`Edit<T: Transport>`), `Edit<EngineTransport>` would be compiled in whichever crate names the engine, and that crate would soon be everywhere. With `dyn`, `Edit` is compiled once in its own crate. A service call costs one pointer indirection, which is too small to measure for calls made a few times per action.
- **The fake is a real implementation**, in memory and correct, not a mock with expectations. Tests build the service with it and check behaviour.
- **Only `assembly` names implementations.** Swapping the engine for REAPER, or for a headless render node, is a change there.

## The manifests

```toml
# crates/edit/edit-engine/Cargo.toml
[dependencies]
edit = { workspace = true }
transport = { workspace = true }         # the contract, never transport-engine

[dev-dependencies]
transport-fake = { workspace = true }    # tests only; never reaches dependents
```

```toml
# apps/studio/assembly/Cargo.toml: the one crate that names implementations
[dependencies]
transport = { workspace = true }
transport-engine = { workspace = true }
edit-engine = { workspace = true }
```

## What each kind of change rebuilds

| You change | Rebuilds |
|---|---|
| A function inside an implementation | that implementation, the assembly, the binaries |
| Swap or rewrite an implementation | the new implementation, the assembly, the binaries |
| A new feature in a new crate | that crate, the assembly, the binaries |
| A new trait in a contract crate | that contract and its dependents |
| A new method on a widely used trait | its dependents and every implementation (rare, and reviewed) |
| A shared value type (`ProjectId`) | everything above it. Keep these crates tiny and stable |

## Enforcing the layout

A layout that's only written down erodes one reasonable-looking dependency at a time. So it's checked, by `cargo xtask layout`, in every workspace that follows this guide. The rules are one shared tool (`tools/layout` in the style guide's repository), so every repository runs the same check.

Each crate says what it is:

```toml
[package.metadata.style]
kind = "contract"   # contract | library | impl | fake | conformance | ui | assembly | app | tool
```

and the check fails on any of these:

| Rule | What it stops |
|---|---|
| **Edges.** A kind may depend only on the kinds its row allows (below) | a screen depending on DSP, an app naming an implementation |
| **Contracts** are `#![no_std]` and `#![forbid(unsafe_code)]`, with outside dependencies from an allow-list | a contract that quietly needs a runtime |
| **No facades.** A crate doesn't `pub use` another workspace crate | "the API crate" that re-exports the engine |
| **No process-wide instance.** Outside apps, no `static` holding a lock or a once-cell | `Daw::get()`: a dependency no manifest shows |
| **Folders**, when the workspace turns it on: `foundation/<crate>`, `features/<area>/<feature>/<crate>`, `apps/<crate>` | a crate in a folder that says it's something else |
| **The budget.** How many crates each crate recompiles is recorded, and may only go up on purpose | the slow widening nobody decided on |
| **Conformance.** Every implementation of a contract runs the contract's suite (see [Testing](/testing/#conformance-one-set-of-tests-every-implementation)) | a fake, or a second engine, that quietly drifts from the promises |
| **A cap on implementations**, when the workspace sets `impl-recompile-limit` | an implementation that recompiles too much, even when someone recorded it |
| **A cap on assemblies**, when the workspace sets `assembly-token-limit`: an assembly's own code, in tokens | an assembly that grows logic of its own, and every test of it linking the whole program |

| A crate of kind | may depend on |
|---|---|
| contract | contracts |
| library | contracts, libraries |
| impl | contracts, libraries |
| fake | contracts, libraries |
| conformance | contracts, libraries |
| ui | contracts, libraries, ui |
| assembly | contracts, libraries, impls, fakes, ui |
| app | contracts, libraries, ui, assemblies |

A fake is also allowed in anyone's tests, and a conformance suite only in tests. An implementation is allowed in nobody's but an assembly's, tests included.

**The budget** is a file, `layout-budget.txt`, written by `cargo xtask layout --record`: one line per crate with how many others recompile when it's edited. A dev-dependency counts the crate whose tests use it and stops there, since nothing is built on a crate's tests: an implementation used only by an assembly's tests costs that assembly, not nothing. From then on the check fails when a number goes up. Two things it caught in daw-lite, both by making the mistake on purpose:

```text
$ cargo xtask layout          # after giving the screen crate a dependency on an assembly
layout: ui (ui) -> session-assembly (assembly): not allowed. A ui may depend on: contract, library, ui
layout: timeline-doc: editing it now recompiles 5 crates, was 4: desktop, server, session-assembly, ui, web. If that's intended, `cargo xtask layout --record` and say why in the commit

$ cargo xtask layout          # after one more crate started using the timeline contract
layout: timeline: editing it now recompiles 12 crates, was 11: …
```

The second one isn't forbidden. A contract gaining a user is normal. It just can't happen without someone seeing the number and recording it, which puts the change in the diff where a reviewer reads it.

```sh
cargo xtask layout              # check everything
cargo xtask layout --record     # accept the current numbers
cargo xtask layout --rebuilds   # print them, widest first
```

An exception to the facade or instance rule is marked on the line, with its reason: `// layout:allow(static) the one clock every test shares`.

The budget only stops a number going up unnoticed. A workspace that wants a hard number for implementations sets one, and the check then fails any implementation over it, recorded or not:

```toml
[workspace.metadata.style]
impl-recompile-limit = 3   # itself aside: an assembly and two apps
```

An assembly wires parts: it builds them, holds the dispatch table, starts and stops their threads. Logic in it is logic whose tests link everything. A workspace caps it with `assembly-token-limit`: an assembly whose own source has more tokens fails. Tokens, not lines, so formatting can't move the number; comments are free, so documenting never costs; a string literal is one token, and the item after each `#[cfg(test)]` isn't counted, so tests aren't penalised and can't hide code that isn't one. Set it just above the largest assembly today and lower it as logic moves out to the feature it belongs to:

```toml
[workspace.metadata.style]
assembly-token-limit = 48000   # the engine's today; lowered as it thins
```

Crates are told apart by folder, not by name, so a workspace crate called `time` is never confused with crates.io's `time`. A workspace with a rule of its own calls `layout::check_all`, which returns the problems as values, and adds its own to the list before printing them with `layout::report`. That's one load and one exit code.

The first real thing the stricter check found was in this guide's own example: the screen crate reached the document's implementation through the session. Fixing it (the session now holds the contract's `SharedTimeline`, and a small assembly picks the real document) took editing the document from recompiling five crates to recompiling itself, that assembly and the apps.

## Rules

1. **Only the assembly crate (and an implementation's own tests) depends on an implementation crate.** `boundaries.toml` enforces it: each implementation lists the crates allowed to depend on it.
2. **No facade crate re-exports an implementation behind a feature.** That's exactly how `daw/standalone` put the engine under 89 crates.
3. **A contract crate stays small, light and stable.** It holds traits, types and errors. No tokio, no runtime, no I/O, no heavy generics, no proc macros beyond derives.
4. **Grow by adding traits, not methods.** A new capability is a new trait, in a new or existing contract crate, not another method on a trait everything uses.
5. **Services hold each other as `Arc<dyn Trait>`**, passed in through a `Deps` struct (see [Defining and Using a Service](/services/defining-services/)). Generics are for hot paths inside one crate.
6. **Every service has a fake**, and tests use it.
7. **While iterating, test the crate you're changing**: `cargo test -p edit-engine`. That compiles the crate and the contracts it uses, never the engine. Build the app once those pass.

## Where a service doesn't make sense

A service is a seam you swap: for a fake, for another implementation, across a process boundary. When nothing will ever be swapped, or the code is on a hot path, it's not a service.

- **Pure functions and algorithms** (DSP, parsers, codecs, layout, maths): call them directly and test them with inputs and outputs.
- **The real-time path** (`process()`, anything per sample or per block): no `dyn` calls, no async, no locks, no allocation. The engine is a service; the code inside its audio callback is plain code.
- **Data and snapshots** (a tempo map, a timeline state, a parsed file): values you pass around, not something you query call by call.
- **UI components**: props and context. Views get service handles from context; components don't call services.
- **Telemetry**: `tracing` already separates the API from where logs go. Don't wrap it.
- **Config**: a typed struct, parsed once in `main` and passed to constructors.
- **A private helper inside one crate.** A trait with one implementation and no fake is just indirection.
