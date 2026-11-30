+++
title = "What a Feature Needs"
weight = 7
+++

Code that uses several services holds them in one struct of handles. `#[derive(architect::Deps)]` gives that struct a constructor that takes the implementations themselves, and lets a function ask for only the handle it uses.

```rust
use architect::{Deps, Has};

#[architect::service]
pub trait Clock {
    fn now(&self) -> u64;
}

#[architect::service]
pub trait Names {
    fn name(&self, id: u64) -> String;
}

/// What the greeting feature needs.
#[derive(Deps)]
pub struct GreetingDeps {
    clock: ClockRef,
    names: NamesRef,
}

/// Uses both.
pub fn greet(deps: &GreetingDeps, id: u64) -> String {
    format!("{} o'clock, {}", deps.clock.now(), deps.names.name(id))
}

/// Uses one, and says so: anything that holds a clock will do.
pub fn stamp(deps: &impl Has<ClockRef>) -> u64 {
    architect::dep::<ClockRef>(deps).now()
}

# struct Noon;
# impl Clock for Noon { fn now(&self) -> u64 { 12 } }
# struct Guests;
# impl Names for Guests { fn name(&self, id: u64) -> String { format!("guest {id}") } }
# fn main() {
// Where the app is built: the one place that names implementations.
let deps = GreetingDeps::new(Noon, Guests);

assert_eq!(greet(&deps, 7), "12 o'clock, guest 7");
assert_eq!(stamp(&deps), 12);
# }
```

What the derive adds:

| | What it is |
|---|---|
| `GreetingDeps::new(clock, names)` | takes anything that implements each service, in field order, and wraps each in its handle |
| `impl Has<ClockRef> for GreetingDeps` (one per field) | "this holds a clock". `architect::dep::<ClockRef>(deps)` gets it |

The struct is still an ordinary struct. Inside its own crate, `deps.clock` is a field like any other, and a struct literal builds it.

## All of it, or it doesn't compile

Leave a service out and the compiler names it. That's the whole of "dependency injection" here: there's no container to forget to register something in, and nothing is looked up while the program runs.

```rust,compile_fail
# #[architect::service] pub trait Clock { fn now(&self) -> u64; }
# #[architect::service] pub trait Names { fn name(&self, id: u64) -> String; }
# #[derive(architect::Deps)] pub struct GreetingDeps { clock: ClockRef, names: NamesRef }
# struct Noon; impl Clock for Noon { fn now(&self) -> u64 { 12 } }
let deps = GreetingDeps::new(Noon);
// error[E0061]: this function takes 2 arguments but 1 argument was supplied
# fn main() {}
```

Two fields of the same type are refused as well, with a message saying why: `Has<ClockRef>` could only return one of them.

## `Has<T>`: ask for less

A function that takes `&GreetingDeps` can only be called by code that has all of a greeting's needs. One that takes `&impl Has<ClockRef>` can be called with any `Deps` struct that holds a clock, and its signature says exactly what it touches. Use it for helpers shared between features. For a feature's own functions, taking the feature's `Deps` struct is simpler and just as honest.

## The real one

The engine's hub needs two services:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
#[derive(Clone, architect::Deps)]
pub struct HubDeps {
    pub transport: TransportRef,
    /// Whatever plays the timeline: told whenever the document changes.
    pub playback: PlaybackRef,
}
```

The app is handed handles by the assembly crate, so it fills the struct in directly:

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
let hub = Hub::new(HubDeps { transport: engine.transport, playback: engine.playback });
```

A test has implementations (fakes), so it uses `new`:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
let hub = Hub::new(HubDeps::new(transport.clone(), playback.clone()));
```

The hub's crate depends on the two contract crates and on nothing that implements them. Change the clip player and the hub's code isn't even recompiled for its own sake: it rebuilds only because the app links the new engine (see [Adding a Feature](/getting-started/adding-a-feature/#what-the-loop-costs)).

## When a plain struct is enough

`Deps` earns its place when a struct of handles is built from implementations (tests, an assembly) or when helpers want `Has<T>`. A struct with one handle, or one that's only ever filled in from handles someone else made, can be a plain struct with a literal. The rule that matters is the same either way: what code needs is in its parameters, and the compiler can see all of it.

## Rules

- **What a feature needs is one struct of service handles**, with `#[derive(architect::Deps)]`.
- **Fields are handles (`ClockRef`), never implementations.** That's what keeps the feature's crate from rebuilding when an implementation changes.
- **`Deps::new` is called where implementations are named**: the assembly crate, and tests.
- **A shared helper takes `&impl Has<T>`** and says exactly what it uses.
- **Nothing is looked up at run time.** A missing service is a compile error.
