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
| **Implementation** | the contract's *conformance* tests (below); its own edge cases | it does what the contract says, the same as every other implementation |
| **Processor** | `process` called by hand, compared frame by frame; a run with the allocator counting; its declared latency measured with an impulse | exact timing, no allocation, honest latency |
| **Fake** | the same conformance tests the real implementation passes | tests that use it are testing something true |
| **Screen** | every gesture as a pure function; what it would draw for a given state | behaviour, with no browser |
| **Assembly** | every kind of item and every processor has all its parts registered; the engine starts | nothing was forgotten in the wiring |
| **App** | it starts, does the one thing it's for end to end, and its meters show nothing over budget | the pieces fit |

## Conformance: one set of tests, every implementation

A contract with two implementations (the real one and a fake, or a Loro document and a file) has one set of tests that takes "a way to make one" and checks the contract's promises. Each implementation runs it. Then a fake can't drift from the real thing, and swapping an implementation is safe by construction.

daw-lite does this for the timeline in one direction: `timeline-doc` replays every action through the contract's `apply` and compares (`the_document_does_what_the_contract_says`). The same suite should run against `timeline-fake`. It doesn't yet, and until it does the fake is trusted, not checked.

## Ports: the old tests come first

Code moved from an older codebase isn't done when it compiles. It's done when the tests it had pass in the new place, so they're ported *before* the code:

1. Find what proved the old code right: unit tests, reference renders, null tests against another product, files it had to read.
2. Port those, and watch them fail against the empty crate.
3. Port the code until they pass.
4. Keep the reference: a render from the old engine and one from the new, compared, is the test for everything in between.

A ported crate with fewer tests than it had before is a regression, however much shorter it is.

## Where tests live: one program per crate

Every file in a crate's `tests/` folder is linked into its own program, with its own copy of the crate and every dependency. Two hundred crates with three test files each is six hundred links, and a fresh `target/debug/deps` that is mostly the same code six hundred times. So a crate's tests are **modules of the library**, compiled into the one test program the library already has:

```rust
// src/lib.rs
#[cfg(test)]
mod tests;   // src/tests.rs declares the modules; each lives in src/tests/<name>.rs
```

- Helpers shared by those tests go in `src/tests/common.rs`, not `tests/common/`.
- A test reaches the crate with `use crate::…`, and private items too.
- **The exception is a test that starts a whole app, crosses processes or machines (a relay, a phone link, two studios recording together, a sandboxed plug-in process), or takes more than a few seconds.** Those live in `tests/integration/main.rs`, one program per app crate, each marked `#[ignore = "integration: <what it needs>"]`. `just test-integration` runs them with `--run-ignored only`; `just test` leaves them out.
- A binary-only crate keeps its tests in the binary (`src/main.rs` has `mod tests;`) or moves the logic into a library.
- Only one `#[global_allocator]` exists per program, so the tests that count allocations share one, in `src/tests/`.
- Tests that share a program share its statics and threads. A test that starts a thread or an engine stops it when it ends; a leak that process exit used to hide now builds up across the whole run.

`cargo xtask layout` treats `src/tests.rs` and `src/tests/` as test code: a test plug-in there is not an implementation of its contract, and a static there is not process-wide state of the crate.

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
just check    # clippy for every target, and cargo xtask layout
```

`cargo xtask layout` is part of testing: it fails on a dependency the layout doesn't allow, and on a crate that recompiles more than it did (see [Crate Layout](/getting-started/crate-layout/#enforcing-the-layout)).

## Rules

- **Each kind of crate has the tests its kind can break**, and no others.
- **Every implementation of a contract runs the same conformance tests**, fakes included.
- **A port brings its tests first**, and isn't done until they pass.
- **Shared state has a convergence test with loss.**
- **A new check is seen to fail before it's trusted.**
- **No sleeps, devices or network.** Seconds, not minutes.
- **A claim with a number has a test with a bound.**
