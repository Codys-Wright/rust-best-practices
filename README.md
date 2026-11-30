<img src="assets/icon.svg" width="64" height="64" alt="">

# Rust best practices

The Rust style guide for FastTrackStudios repos (Studio, Signal, architect, Task, Drive and the rest). Each guide gives a rule, the reason for it, and how to check that code follows it.

## Guides

| Guide | Covers |
|---|---|
| [Crate graph](guides/crate-graph.md) | Where code lives, so a change rebuilds only what it has to. Contract, implementation and app crates, no facade crates, extension traits, the iteration loop |
| [Dependency injection](guides/dependency-injection.md) | Effect's ideas (services, layers, scopes, typed errors, test layers) written as plain Rust, with the compiler checking the wiring |
| [Service crates](guides/service-crates.md) | The pattern for fast iteration: contract, implementation, fake, conformance tests and one assembly crate. Services hold `Arc<dyn …>` handles, so editing an implementation rebuilds only it and the binaries |
| [Studio and Drive service lists](recommendations/studio-and-drive-services.md) | The contract crates each repo should have, what shouldn't be a service, and the order of work |
| [Expressing R](guides/expressing-r.md) | Six ways to write a program's requirements in Rust, from parameters to Effect's shrinking type-level list, each built and tested in [`examples/r-patterns`](examples/r-patterns) |
| [Lessons from tokio, axum and tower](guides/lessons-from-tokio-axum-tower.md) | What those codebases do about contracts, state and runtimes, and which parts apps should copy |
| [Evaluation of architect](evaluations/architect.md) | Which parts of architect's `Layer`/`Resource`/`Scope` to keep, change or drop, measured against the two guides above |

## The short version

1. **Depend on interfaces; wire in implementations at the top.** Only binaries (and an implementation's own tests and adapters) depend on an implementation crate.
2. **Contracts are small, rarely change, and changes to them are reviewed.** A trait at the bottom of the graph is a promise to everything above it.
3. **Grow by adding traits, not by adding methods to core traits.**
4. **DI is constructors and parameters.** A service is a trait. Its implementation is a struct whose `new` takes what it needs. `main` builds the graph, and the compiler checks it. No containers, no string keys, no runtime planners for wiring that is known when the code is written.
5. **Errors are typed at every boundary**, one enum per service, matched rather than formatted into strings.
6. **While iterating, test the narrowest crate.** Build the deliverable once those tests pass.

## Why this repo exists

On 2026-11-30, during the MOJO horns work in Studio, one edit made a build take much longer than it should have. Two methods were added to the plugin trait in `daw-standalone`, the engine implementation, and that rebuilt 89 workspace crates. A contract tweak in `keyflow-annotate` rebuilt 70. The cause was structural, not the size of the edit: most of the workspace depends on the engine's implementation through the `daw` crate's `standalone` feature. The [crate graph guide](guides/crate-graph.md) is about never building that shape again. The [DI guide](guides/dependency-injection.md) is the same idea seen from the code side.
