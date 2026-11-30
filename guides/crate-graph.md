# Crate graph: where code lives decides what rebuilds

A change's rebuild cost depends on how many crates sit downstream of it, not on how big the change is. An edit to a leaf crate rebuilds that crate and the binary. An edit to a crate near the bottom of the graph rebuilds everything above it, and the cache can't help with any of it, because every one of those crates has new inputs.

## What went wrong in Studio

On 2026-11-30 an agent added `bind_timeline` and `ready_offline` to the plugin trait in `daw-standalone`. Here's how many workspace crates rebuild when each touched crate changes:

| Crate | What it is | Downstream crates |
|---|---|---|
| `daw-proto` | shared DAW types and interfaces | 106 |
| `daw-standalone` | the engine **implementation** | 89 |
| `keyflow-annotate` | where the MIDI contract was put | 70 |
| `signal-fx` | where the new `FTS Library` FX went | 1 |

`signal-fx` is the shape to aim for. `daw-standalone` is the shape to avoid: an implementation with 89 crates downstream. That happened like this:

```toml
# crates/studio-engine/daw/daw/Cargo.toml
daw-standalone = { workspace = true, optional = true }

[features]
standalone = ["dep:daw-standalone"]
standalone-audio = ["standalone", "daw-standalone/audio"]
# …a dozen more standalone-* features
```

`daw` is the API that everything uses to talk to the DAW, and behind a feature it re-exports the engine as `daw::standalone::*`. Cargo unifies features across every crate in a build, so once one crate turns on `daw/standalone`, every crate that depends on `daw` in that build depends on the engine as well. Code then reaches through the facade into the implementation, and nothing stops it.

## Rule 1: three kinds of crate

| Kind | Holds | Who may depend on it |
|---|---|---|
| **Contract** (`foo-api`, `foo-proto`) | Traits, wire types, error enums, IDs. No I/O, no runtime, no heavy dependencies | Anyone |
| **Implementation** (`foo-engine`, `foo-sqlite`, `foo-native`) | The code behind a contract: engines, storage, plugin hosting, session state | **Only** composition roots, its own tests, benches and examples, and adapters for that specific implementation |
| **Composition root** (`apps/*`, `bin` targets) | `main`: picks implementations and connects them | Nothing. It's a leaf |

A fourth kind is fine to depend on: a **self-contained library** such as a DSP filter, the sampler's voice engine or the MusicXML parser. It's an implementation, but it knows nothing about the app and rarely changes shape. The crates to keep away from are the ones that **assemble the app**: the engine runtime, project and session state, plugin hosting and transports.

The test: *if I change a private function in this crate, what should rebuild?* For an implementation crate the answer should be "this crate and the binaries", and nothing else.

## Rule 2: no facade crates that re-export implementations

A crate that says "here is the interface, and with `--features impl` here's the engine too" is the `daw` problem. Split it instead:

```
daw-api        traits + types; what features, actions and views use
daw-engine     impl daw_api::* for the standalone engine
daw-reaper     impl daw_api::* for REAPER
studio (bin)   depends on daw-api + daw-engine and connects them
```

If you need a convenience constructor such as `build_in_process_daw()`, put it in the implementation crate or in a small `daw-bootstrap` crate that only binaries depend on.

Also avoid an umbrella crate whose features pull in transports or servers, unless something checks per build that contract crates never turn those features on (architect's `boundaries.toml` does this for its L0 rows).

## Rule 3: grow by adding traits, not by adding methods to core traits

A new method on a core trait changes the contract crate, so everything downstream rebuilds, and every implementation has to change too. A default method still rebuilds everything downstream.

Add a capability as its own trait, in the crate that needs it, and let hosts check for it. CLAP extensions work this way:

```rust
// signal-timeline-api (new, small): the capability, not the core trait
pub trait TimelineAware {
    fn bind_timeline(&mut self, timeline: TimelineHandle);
}

pub trait OfflineReady {
    fn ready_offline(&self) -> bool;
}

// the core trait gets one stable hook, added once:
pub trait PluginInstance {
    // …existing methods…
    fn as_timeline_aware(&mut self) -> Option<&mut dyn TimelineAware> { None }
}
```

The `as_*` hook is the one deliberate contract change. After it lands, new capabilities are new leaf crates. For a more open-ended set, use a typed extension lookup (`fn extension(&self, id: TypeId) -> Option<&dyn Any>`, wrapped in a typed helper), with the same idea: the core trait stops changing.

## Rule 4: keep contract crates small, slow to change and light

- **Few dependencies.** Not tokio, not axum, not sea-orm, not dioxus. architect's L0 rule already forbids these for contracts. Every Studio contract crate should have a row in `boundaries.toml` too.
- **Little generic code.** Generic functions are compiled in each crate that uses them, so heavy generics in a contract crate push compile work into all its dependents. Keep the contract to traits and data.
- **Proc macros and heavy derives at the edges.** A derive in a contract crate runs every time that crate rebuilds, and the contract rebuilds whenever it changes.
- **A contract change is a reviewed event.** Mention it at the top of the PR. If it's only for one feature, it probably belongs in that feature's own contract crate (Rule 3).

The MIDI contract from the MOJO work is the example. It went into `keyflow-annotate`, which has 70 dependents, though only the score generator and the sampler's spec reader use it. It belongs in its own `library-midi-api` crate.

## Rule 5: `dyn` at crate boundaries, generics inside crates

| Use | When | Cost |
|---|---|---|
| `Arc<dyn Trait>` / `&dyn Trait` | Coarse services crossing crates: repos, engines, transports, clocks | A pointer call; codegen stays in the implementation crate |
| `impl Trait` / `<T: Trait>` | Hot paths (DSP, per-sample, per-event loops) and code inside one crate | Monomorphized where it's used, which pulls codegen downstream |

A coarse service is called a few times per request or per block, so dynamic dispatch costs nothing you can measure, and it keeps implementation edits out of the consumers' codegen. Make the audio inner loop generic, or concrete.

For `async` service traits that must be `dyn`: native `async fn` in traits isn't dyn-compatible on every toolchain, so check the pinned toolchain first. If it isn't, return `Pin<Box<dyn Future + Send + '_>>` at the boundary (by hand, with `async-trait`, or with `dynosaur`). architect's `#[architect::service]` already produces clients that implement the trait, so most RPC-facing services don't need this.

## Rule 6: the iteration loop

1. **While iterating:** `cargo test -p <crate> --lib`, or `cargo check -p <crate>`, on the crate that holds the logic. That compiles the crate and its dependencies, never its dependents. Write the logic where a test like that can reach it.
2. **Once those pass:** one build of the deliverable (`cargo build -p studio-engine --bin studio-engine`), at low priority on a busy host (`nice -n 19`).
3. **Before merging:** the affected-crate tests (cargo-rail selects them) and `cargo check --workspace`.

Don't run `cargo check --workspace --all-targets` as an inner loop. It is the most expensive command there is, and it answers a question you only need answered once.

## Rule 7: measure and enforce

Count the dependents of a crate:

```sh
cargo tree --workspace -i daw-standalone -e normal --prefix none \
  | awk '{print $1}' | sort -u | wc -l
```

Find long serial chains: `cargo build --timings`, then open `target/cargo-timings/cargo-timing.html`.

Enforce it, because it drifts otherwise. Add a rule to `boundaries.toml` next to the layer rules: every crate marked `kind = "impl"` lists the crates allowed to depend on it (binaries, its tests, named adapters). Anything else fails CI, and the baseline works like the others: today's count, which can only go down.

## Checklist for a PR that adds or moves code

- [ ] New code is in the crate with the fewest dependents that can hold it.
- [ ] No new non-binary dependent on an implementation crate.
- [ ] No new method on a core trait. If there is one, the PR says why an extension trait wouldn't work.
- [ ] No new heavy dependency in a contract crate.
- [ ] Logic is tested in its own crate with `cargo test -p`, not only through the app.

## Sources

- matklad, [Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html) and [Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html)
- David Drysdale, [Effective Rust, Item 25: Manage your dependency graph](https://www.lurklurk.org/effective-rust/dep-graph.html)
- corrode, [Tips for Faster Rust Compile Times](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)
- Tauri's split of `tauri-runtime` (interface) from `tauri-runtime-wry` (implementation)
