+++
title = "Testing Against a Fake"
weight = 6
+++

Code that uses a service is tested with a fake one: no network, no audio thread, no file system, and a test that runs in microseconds. You don't write the fake. `#[architect::service(fake)]` generates it.

```rust
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum LibraryError {
    #[error("no song called {0:?}")]
    NotFound(String),
}

#[architect::service(fake)]
pub trait Library {
    async fn find(&self, title: &str) -> Option<u64>;
    async fn rename(&self, id: u64, title: String);
}

/// The code under test. It only knows the trait.
pub async fn retitle(library: &impl Library, from: &str, to: &str) -> Result<u64, LibraryError> {
    let id = library.find(from).await.ok_or_else(|| LibraryError::NotFound(from.to_string()))?;
    library.rename(id, to.to_string()).await;
    Ok(id)
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
// Say what the service answers...
let library = FakeLibrary::new();
library.on_find(|title| (title == "Silent Night").then_some(7));

// ...run the code...
assert_eq!(retitle(&library, "Silent Night", "Stille Nacht").await, Ok(7));

// ...and check what it asked for, in order.
assert_eq!(
    library.calls(),
    [
        LibraryCall::Find { title: "Silent Night".into() },
        LibraryCall::Rename { id: 7, title: "Stille Nacht".into() },
    ]
);

// The unhappy path is one more answer.
assert_eq!(retitle(&library, "Unknown", "x").await, Err(LibraryError::NotFound("Unknown".into())));
# }
```

From `trait Library` you get two more things:

| | What it is |
|---|---|
| `FakeLibrary` | implements `Library`. `on_<method>(\|args\| answer)` says what a method returns; `calls()` is everything that was called |
| `LibraryCall` | one variant per method, holding a copy of the arguments. It's `Debug`, `Clone` and `PartialEq`, so a test compares a whole list of calls in one `assert_eq!` |

How the fake behaves:

- **An answer is a closure**, given the arguments of each call. It can keep state, so "fail the first time, succeed the second" is a counter in the closure.
- **A method with no answer panics**, and the message names the method and the line to add: `FakeLibrary::find was called, but the test never said what it returns. Call fake.on_find(|..| ...) first`.
- **A method that returns nothing needs no answer.** `rename` above was never given one.
- **A [subscription](/services/subscriptions/) is answered with a `Vec`**, replayed as the stream.
- **A borrowed argument is kept as its owned form**: `&str` shows up in `LibraryCall` as a `String`.

## What can't be faked

The fake keeps a copy of each argument and hands back an answer made in advance. Two kinds of signature don't fit that, and both are compile errors that say so:

- a method that **returns a borrow** (`fn name(&self) -> &str`);
- an argument that borrows in a way that can't be copied (`&[&str]`, `&mut T`).

Mark such a method `#[fake(skip)]`. The fake still implements the trait, and panics if that method is called:

```rust
#[architect::service(fake)]
pub trait Library {
    fn count(&self) -> usize;
    /// Returns something borrowed, which an answer set in advance can't be.
    #[fake(skip)]
    fn name(&self) -> &str;
}

# fn main() {
let library = FakeLibrary::new();
library.on_count(|| 3);
assert_eq!(library.count(), 3);
# }
```

Usually the better fix is the signature: a service method that returns `String` or a small `Copy` type works through the handle, across processes, and in a fake.

## Where the fake lives

In the contract crate, next to the trait, but only in test builds and when the crate's `fake` feature is on. So it costs a normal build nothing and the contract stays `no_std`. Two lines in the contract's manifest, and one in each crate whose tests want the fake:

```toml
# examples/daw-lite/crates/transport/Cargo.toml (the contract)
[features]
fake = ["architect/fake"]

[dev-dependencies]
architect = { workspace = true, features = ["fake"] }
```

```toml
# examples/daw-lite/apps/server/Cargo.toml (a crate that tests against it)
[dev-dependencies]
transport = { workspace = true, features = ["fake"] }
```

## The real one: the engine's hub

daw-lite's engine had no tests while it held the transport and the clip player as concrete types: testing it meant starting an audio thread. Now it holds two service handles, and its tests build it over fakes:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
fn rig() -> Rig {
    let (transport, playback) = (Arc::new(FakeTransport::new()), Arc::new(FakePlayback::new()));
    transport.on_state(|| TransportState::new(120.0, 64.0)).on_now(|| 5_000);
    let hub = Hub::new(HubDeps::new(transport.clone(), playback.clone()));
    let relayed = hub.relayed();
    Rig { hub, transport, playback, relayed }
}
```

A refused action, end to end, in four lines:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
fn a_refused_action_comes_back_as_the_error_itself() {
    let rig = rig();
    rig.transport.on_execute(|_| Err(TransportError::AlreadyPlaying));

    let answer = rig.hub.take_in(SENDER, &Frame::Action(TransportAction::Play).encode());

    assert_eq!(answer, [Frame::Refused(TransportError::AlreadyPlaying)]);
}
```

And "the audio thread is told to play the result" is a comparison of calls:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
assert_eq!(rig.playback.calls(), [PlaybackCall::Follow { timeline: timeline.clone() }], "the audio thread is told to play the result");
```

Eleven tests cover every kind of frame the hub can be sent. They run in 0.00 s (`cargo test -p server`): there's no engine, no socket and no sleep in any of them.

## When to write a fake by hand

The generated fake answers and records. It has no behaviour of its own. Write one by hand, in its own `…-fake` crate, when the fake needs to *behave*:

- **a clock that moves when the test moves it** (see [Time, Randomness and Other Globals](/services/time-and-randomness/));
- **a store that really stores**, so a test can write, read back, and check a sequence of operations without scripting each answer;
- **a fake shared by many tests** that would otherwise repeat the same ten `on_…` lines;
- **a test about what an action leads to**, not about which calls were made.

daw-lite's `transport-fake` is the first and the last: an action is checked with the contract's rule and applied at once, and the clock moves when the test calls `advance`. The hub uses it to check that a newcomer is told the state a Play led to, which a scripted answer could only pretend:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
let transport = Arc::new(InstantTransport::new(TransportState::new(120.0, 64.0)));
let hub = Hub::new(HubDeps::new(transport.clone(), Arc::new(FakePlayback::new())));

hub.take_in(SENDER, &Frame::Action(TransportAction::Play).encode());
let answer = hub.take_in(9, &session_assembly::session(3).version().encode());

assert_eq!(answer, [Frame::Transport(Update { state: transport.state(), now: transport.now() })]);
assert!(transport.state().playing);
```

Both kinds implement the same trait, so the code under test can't tell which it was given. The difference is what keeps each honest:

- **A fake written by hand has behaviour, so it can drift** from the real thing. It runs the contract's conformance suite, the same promises the real implementation runs, and `cargo xtask conformance` fails if it doesn't (see [Testing: Conformance](/testing/#conformance-one-set-of-tests-every-implementation)). `transport-fake` runs the same five promises as the engine.
- **A generated fake has no behaviour, so it can't.** It's generated from the trait, and every answer it gives is written in the test that relies on it. It runs no suite.

## Rules

- **Declare a service with `#[architect::service(fake)]`**, and give its contract crate a `fake` feature.
- **Test the code that uses a service against the fake.** Check `calls()` as one list.
- **Don't give an answer the test doesn't need.** A call the test didn't expect then fails loudly, with the method's name.
- **A method that can't be faked is a sign to look at its signature** before reaching for `#[fake(skip)]`.
- **Write a fake by hand when it has to behave**, not only answer, and run the contract's conformance suite against it.
