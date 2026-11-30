+++
title = "Testing"
weight = 50
+++

A test is how a claim stays true after the person who made it has moved on. So each kind of crate has the tests its kind can break, they run in seconds, and none of them needs a device, a network or a sleep.

## What each kind of crate owes

| Kind | Its tests | They prove |
|---|---|---|
| **Contract** | one test per action for what it does, and one for each way it's refused; property tests where an invariant is cheap to state | the rule, with plain values |
| **Library** | known input, known output; the references it was built against (a null test against the original, a file it must round-trip) | the algorithm |
| **Implementation** | the contract's *conformance* suite (below); its own edge cases | it does what the contract says, the same as every other implementation |
| **Processor** | `process` called by hand, compared frame by frame; a run with the allocator counting; its declared latency measured with an impulse | exact timing, no allocation, honest latency |
| **Fake** | written by hand: the same conformance suite the real implementation runs. Generated: none, since it has no behaviour of its own | tests that use it are testing something true |
| **Screen** | every gesture as a pure function; what it would draw for a given state | behaviour, with no browser |
| **Assembly** | every kind of item and every processor has all its parts registered; the engine starts | nothing was forgotten in the wiring |
| **App** | it starts, does the one thing it's for end to end, and its meters show nothing over budget | the pieces fit |

## Conformance: one set of tests, every implementation

A contract with more than one implementation (the real one and a fake, or a Loro document and a file) has one set of tests that takes "a way to make one" and checks the contract's promises. Each implementation runs it. Then a fake can't drift from the real thing, and swapping an implementation is safe by construction.

### Where the promises live

In a library beside the contract, named for it: `timeline-conformance`. Each promise is a function that takes a way to make one, and panics when it's broken:

```rust,ignore
// examples/daw-lite/crates/timeline-conformance/src/lib.rs
/// A step with a refused action in it changes nothing: the same timeline,
/// the same version, and the first refusal as the error.
pub fn a_refused_step_changes_nothing<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let mut copy = new(1);
    copy.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }, AddClip { clip: clip(2, 1, 0.0) }]).expect("two new clips");
    let (view, version) = (copy.view(), copy.version());

    let refused = copy.execute_all(&[MoveClip { id: ClipId(1), track: 3, start_beats: 4.0 }, RemoveClip { id: ClipId(9) }, RemoveClip { id: ClipId(8) }]);

    assert_eq!(refused, Err(TimelineError::NoSuchClip { id: ClipId(9) }), "the first refusal is the error");
    assert_eq!(copy.view(), view, "none of the step happened, not even the move before the refusal");
    assert_eq!(copy.version(), version, "and there's nothing new to send");
}
```

The crate's `suite!` macro makes one `#[test]` per promise, named after it. An implementation runs them all with one line in a test file:

```rust,ignore
// examples/daw-lite/crates/timeline-fake/tests/conformance.rs
timeline_conformance::suite!(timeline_fake::FakeTimeline::new);
```

So a failure names the promise that was broken:

```text
test conformance::undo_takes_back_your_own_last_step_only ... FAILED
```

Why a crate of its own, and not a module in the contract behind a feature:

- **The contract doesn't change.** Nothing is added to it in any build, so `cargo build` and `cargo test` share one build of it. A feature that tests turn on would build the contract twice, and everything downstream of it twice.
- **Editing a promise rebuilds the suite and the tests that run it.** In the contract, it would rebuild every crate that depends on the contract, in every test build: eleven for `timeline`.
- **A suite can use what tests use** (std, an executor) without touching the contract's `no_std` or its allow-list.

What it costs: one small crate per contract, and the contract's count in `layout-budget.txt` goes up by one for each suite that names it (`timeline` went from 11 to 13: its own suite, and playback's). Nothing but tests depends on a suite, so building the apps after editing a contract rebuilds what it did before. `touch crates/transport/src/lib.rs && cargo build -p server -p cli` rebuilds nine crates, and none of them is a suite.

### A way to make one

For the timeline, it's a function from a peer id to a new copy. When an implementation does its work somewhere else, on the audio thread a block later, the suite takes a *rig* instead: the thing under test, and a way to let time pass.

```rust,ignore
// examples/daw-lite/crates/transport-conformance/src/lib.rs
pub trait Rig {
    type Transport: Transport;

    /// The transport under test.
    fn transport(&self) -> &Self::Transport;

    /// Let at least `micros` of the transport's clock pass, and return once
    /// everything it has accepted has taken effect and `state()` says so.
    /// `advance(0)` only does the second part. It must not sleep: a rig
    /// moves a clock, or runs the real-time side by hand.
    fn advance(&mut self, micros: Micros);
}
```

The promises only ever say "a second passes" or "let it take effect". The fake moves its clock:

```rust,ignore
// examples/daw-lite/crates/transport-fake/tests/conformance.rs
fn advance(&mut self, micros: Micros) {
    self.0.advance(micros);
}
```

The real-time pair runs blocks by hand, then waits on the channel subscribers use until it carries the state the processor set:

```rust,ignore
// examples/daw-lite/crates/transport-engine/tests/conformance.rs
fn advance(&mut self, micros: Micros) {
    // The audio thread's part: at least one block, so what's queued is applied.
    let until = self.controller.now() + micros;
    loop {
        self.processor.process(BLOCK);
        if self.controller.now() >= until {
            break;
        }
    }
    // The state pump's part: wait until subscribers have what the processor set.
    let (set, mut published) = (self.processor.state(), self.controller.subscribe());
    self.runtime.block_on(async {
        while *published.borrow_and_update() != set {
            let changed = tokio::time::timeout(Duration::from_secs(2), published.changed()).await;
            changed.expect("the state pump publishes within two seconds").expect("the state pump is running");
        }
    });
}
```

Nothing sleeps. The blocks run as fast as the processor can go, and the wait ends the moment the state is published. The timeout is there so a broken pump fails instead of hanging. Against the fake or the engine, the five promises run in about a millisecond (the whole test binary, measured over 200 runs).

For this, the processor tells a test what it last set (`TransportProcessor::state()`), so the rig knows what to wait for.

### What daw-lite runs

| Contract | Its suite | Promises | Run by |
|---|---|---|---|
| `timeline` (`SharedTimeline`) | `timeline-conformance` | 8 | `timeline-doc`, `timeline-fake` |
| `transport` (`Transport`) | `transport-conformance` | 5 | `transport-engine` (the controller), `transport-fake` |
| `playback` (`Playback`) | `playback-conformance` | 5 | `clip-player` |

The first time the timeline suite ran against `timeline-fake`, it failed. The fake's `undo` returned nothing ("tests of undo belong with the real document"), so code tested against the fake could rely on undo and never find out it was broken. The fake now keeps the promise: an undo is a step that names the step it takes back.

Each suite was then seen to fail for the right reason, by breaking one implementation at a time:

| Broken on purpose | The promise that failed |
|---|---|
| `timeline-fake` takes changes only in order | `copies_that_saw_the_same_changes_agree`: the tablet's copy is missing clip 2 |
| `timeline-doc` never stores a removal | `every_action_does_what_the_rule_says`: after `RemoveClip`, clip 1 is still there |
| `transport-engine` checks an action against the published state | `each_action_is_checked_against_the_ones_before`: a second Play is accepted |
| `transport-fake` doesn't stop at the end of the song | `the_end_of_the_song_stops_it` |
| `clip-player` ignores a stopped transport | `stopping_silences_everything`: two clips still sounding |

A suite holds what the contract promises, and nothing one implementation does beyond it. The document keeps two edits to different fields of one clip; the fake replays whole actions and can't. That test stays in `timeline-doc`.

### A generated fake doesn't run it

A fake made by `#[architect::service(fake)]` answers what each test tells it to, and records the calls. It has no behaviour of its own, so a suite has nothing to check. It can't drift from the trait, because it's generated from it, and every answer it gives is written in the test that relies on it. When a test needs a fake that *behaves*, write one by hand (see [Testing Against a Fake](/services/testing-with-a-fake/#when-to-write-a-fake-by-hand)). It runs the suite like any other implementation.

### Checked by a machine

`cargo xtask conformance`, part of `just check`, fails when:

- a crate implements a contract's trait and doesn't run the contract's suite (a dev-dependency on `<contract>-conformance`, and a `suite!` call in a test);
- a contract's trait is implemented somewhere, and the contract has no suite;
- a suite defines a promise that its `suite!` leaves out;
- anything but a test depends on a suite.

A fake that forgets:

```text
conformance: timeline-fake implements timeline::SharedTimeline but doesn't run its promises: call `timeline_conformance::suite!(<a way to make one>)` in a test file, such as tests/conformance.rs
```

A trait with nothing a shared suite could check says so where it's declared, and why:

```rust,ignore
// examples/daw-lite/crates/midi/src/lib.rs
/// Where a processor sends MIDI. Called on the audio thread, so an
/// implementation must not allocate, lock or block.
// conformance:none. A sink: nothing comes back through the trait to check.
// Its one promise (no allocation, lock or wait) is each implementation's to
// prove, with `architect::rt::assert_no_alloc`.
pub trait MidiOut {
```

## Ports: the old tests come first

Code moved from an older codebase isn't done when it compiles. It's done when the tests it had pass in the new place, so they're ported *before* the code:

1. Find what proved the old code right: unit tests, reference renders, null tests against another product, files it had to read.
2. Port those, and watch them fail against the empty crate.
3. Port the code until they pass.
4. Keep the reference: a render from the old engine and one from the new, compared, is the test for everything in between.

A ported crate with fewer tests than it had before is a regression, however much shorter it is.

## Shared state

Anything several devices hold a copy of has a convergence test: many copies, edits at random, messages lost on purpose, and every copy identical at the end. daw-lite's runs 100 copies and 600 edits with a fifth of the messages lost, in under five seconds.

## Tests that test the tests

- **Make it fail once.** Before trusting a new check, break the thing it guards and see it go red, for the reason you expect. The layout check was trusted after it failed on a bad edge made on purpose.
- **A number needs a bound.** "Doesn't allocate", "recompiles three crates", "takes under a second" are each a test with a limit, so a regression fails (see [Performance: Proving a Claim](/observability/performance/)).
- **Quoted code is checked.** Every excerpt on this site names its file, and a test fails when the two differ.

## Speed is a requirement

A suite people don't run protects nothing.

- No sleeps, no real devices, no network. Time is a parameter; a carrier in a test is a `Vec`.
- One crate's tests in about a second; a workspace's in seconds. When one is slow, measure why, and fix that (the 100-copy test went from six minutes to three seconds).
- Dependencies are built optimised even in test builds when their speed dominates.

## Every change runs

```sh
just test     # every test
just check    # clippy for every target, cargo xtask layout, cargo xtask conformance
```

`cargo xtask layout` is part of testing: it fails on a dependency the layout doesn't allow, and on a crate that recompiles more than it did (see [Crate Layout](/getting-started/crate-layout/#enforcing-the-layout)).

`cargo xtask conformance` is too: it fails when an implementation of a contract doesn't run the contract's suite (see [Conformance](#conformance-one-set-of-tests-every-implementation)).

## Rules

- **Each kind of crate has the tests its kind can break**, and no others.
- **Every implementation of a contract runs the contract's suite**, a fake written by hand included. `cargo xtask conformance` checks it.
- **A port brings its tests first**, and isn't done until they pass.
- **Shared state has a convergence test with loss.**
- **A new check is seen to fail before it's trusted.**
- **No sleeps, devices or network.** Seconds, not minutes.
- **A claim with a number has a test with a bound.**
