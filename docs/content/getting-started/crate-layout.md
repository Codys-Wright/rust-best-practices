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
| **Assembly** (`apps/<app>/<platform>-assembly`) | Builds every service and hands each its dependencies, for one app on one platform | Everything it wires | That app's binaries |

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
    src/main.rs          config, then the assembly's build(), then run
    desktop-assembly/    builds every service, wires them together
```

An app on several platforms has an assembly per platform, and several apps share the crates in `crates/` (or `features/`): see [Several apps, several platforms](#several-apps-several-platforms).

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

## Several apps, several platforms

A product family (Studio's is four apps: FastTrackStudio, Session, Ignition and Signal, each on desktop, the web and iOS) is the same layout, repeated per app, over one shared set of features:

```text
features/<area>/<feature>/…     every contract, implementation and screen. Shared by any app that wants it
apps/
  session/                      the app: one binary package, Dioxus.toml, main() per platform
    desktop-assembly/           names the desktop implementations       (package session-desktop-assembly)
    ios-assembly/               names the iOS ones
    web-assembly/               names the web ones
    web-engine/                 another program Session ships: the AudioWorklet engine, kind app
  ignition/
    desktop-assembly/  ios-assembly/  web-assembly/
  signal/ …
  fasttrackstudio/ …
```

Each choice, and why:

**An assembly per app *and* per platform, as its own crate,** not one assembly with a cargo feature per platform.

- *A crate's edges are checked; a feature's aren't.* `session-web-assembly` depending on `sound-card` is a line in its manifest the layout tool reads. In a single assembly behind `#[cfg(feature = "web")]` it's an optional dependency nobody can see is wrong.
- *Features unify.* `cargo check --workspace` and `--all-features` turn on every feature at once, so one assembly with `desktop` and `web` tries to build the native and the browser implementations together. Separate crates are built only for the target that asks for them.
- *It costs no extra rebuilds.* You build one app on one platform at a time, and in that build an edit to an implementation recompiles the implementation, one assembly and the binary either way.
- *An agent finds it.* "How is Session wired on the web?" has one answer: `apps/session/web-assembly/`.

Platforms that are wired the same share an assembly, named for what it covers (`native-assembly` for desktop and iOS). A small difference goes inside it as `#[cfg(target_os = "ios")]`; a second assembly is worth it once the lists differ.

**One binary package per app, its platform chosen by the target.** The app is `apps/<app>/`, with its `Dioxus.toml`, so `dx bundle --platform web|ios|desktop` builds it from one place. Its manifest takes each assembly for its target only:

```toml
# apps/session/Cargo.toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
session-web-assembly.workspace = true
[target.'cfg(target_os = "ios")'.dependencies]
session-ios-assembly.workspace = true
[target.'cfg(not(any(target_arch = "wasm32", target_os = "ios")))'.dependencies]
session-desktop-assembly.workspace = true
```

and `main` is a few lines per platform under the same `cfg`s. Another program the app ships (a web worker, a page served beside the app, a helper process) is a sibling folder, `apps/<app>/<program>/`, of kind app, on the same assemblies.

**Shared features live by domain, never by app.** The song document, the transport and the sync between devices are Session's domain, so they're `features/session/…`: Ignition and Signal depend on their contracts, and their assemblies name the implementation they want (the follower on a phone, the leader on the stage computer). Nothing in `features/` is named after the app that first needed it, and an app's own screens are ui crates in `features/` like any other. `apps/` holds wiring and binaries only, so "is this shared?" never depends on where it was written.

**One app embeds another through a contract the host defines.** Signal loads inside Session as a track insert. Session says what an insert is (a contract, `track-insert`); Signal implements it in a feature crate (`signal-insert`, an implementation over Signal's own contracts) and offers its screen as a ui crate. Session's assemblies name `signal-insert` and the implementations it needs, as they name anything else. Session never depends on `apps/signal/` (not its binary, not its assemblies), so Signal's wiring can change without Session noticing, and Session's build carries only the part of Signal it hosts. The cost is that two assemblies list the same implementations. A list is cheap, and the tool holds both builds to the same limit.

**What one edit costs, per build.** An implementation that four apps use sits under four assemblies and four binaries in the workspace: eight crates when you run `cargo check --workspace`. In the build you're running it's two: its assembly and the binary. So the tool caps the second number (`impl-recompile-limit`, measured in each app's build) and records the first in the budget, where a rise still needs a reason. Two things push the per-build number over: an app built on another app, and an assembly built on another assembly, which are the two shortcuts a split into apps is tempted by.

The tool checks all of it when the workspace turns on folders: an assembly sits in `apps/<app>/`, named `<platform>-assembly`; an app uses only the assemblies in its own folder; and an implementation recompiles at most `impl-recompile-limit` crates in any one app's build.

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
| **Folders**, when the workspace turns it on: `foundation/<crate>`, `features/<area>/<feature>/<crate>`, `apps/<app>` for an app, `apps/<app>/<platform>-assembly` for its wiring | a crate in a folder that says it's something else; an assembly no app owns |
| **Own wiring.** With folders on, an app uses only the assemblies in its own folder | Ignition built on Session's desktop wiring instead of a contract |
| **Conformance.** Whoever implements a contract's trait runs `<contract>-conformance`'s `suite!` in its tests, or the trait says `// conformance:none.` and why | a second implementation that quietly keeps different promises |
| **The budget.** How many crates each crate recompiles is recorded, and may only go up on purpose | the slow widening nobody decided on |
| **The cap**, when the workspace sets `impl-recompile-limit`: an implementation recompiles at most that many crates in any one app's build | an app on an app, an assembly on an assembly |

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

A fake is also allowed in anyone's tests, and a conformance suite only there. An implementation is allowed in nobody's but an assembly's, tests included. An app's assemblies are its own: the ones in its folder.

**The budget** is a file, `layout-budget.txt`, written by `cargo xtask layout --record`: one line per crate with how many others recompile when it's edited. From then on the check fails when a number goes up. Two things it caught in daw-lite, both by making the mistake on purpose:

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
