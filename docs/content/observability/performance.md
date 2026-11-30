+++
title = "Performance: Proving a Claim"
weight = 4
+++

"It's fast", "it doesn't allocate", "it scales to a hundred people" are claims. A claim in a commit message or on a docs page has to come with a number, and the number with the command that produced it, so anyone can run it again and so we notice when it stops being true.

**A claim needs a number. A number needs a command.**

| The claim | The number comes from | Section |
|---|---|---|
| "this function takes N ns" | a benchmark | [Benchmarks](#benchmarks) |
| "this doesn't allocate" | an allocator that counts | [Counting allocations](#counting-allocations) |
| "this edit rebuilds 3 crates, not 89" | cargo's own report of what it rebuilt | [Build time](#build-time) |
| "this command takes N seconds" | `hyperfine` | [Whole commands](#whole-commands) |
| "the time goes into X" | a profile | [Finding where the time goes](#finding-where-the-time-goes) |
| "it holds in a running app" | a metric or a span | [Metrics](/observability/metrics/), [Tracing](/observability/tracing/) |
| "the audio thread keeps its deadline" | its own block-time record | [Observing a Real-time Thread](/observability/real-time/) |

## Benchmarks

We use [`divan`](https://docs.rs/divan). A benchmark is a function with an attribute, like a test, and the same run reports allocations next to time, which matters to us as often as speed does.

```rust,ignore
// examples/observability/benches/costs.rs
use divan::{AllocProfiler, Bencher, black_box};

// Counts allocations in every benchmark, next to its time.
#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

/// daw-lite's transport: one 256-frame block while playing.
#[divan::bench]
fn transport_block(bencher: Bencher) {
    // Set up outside the measurement...
    let (controller, mut processor) = transport_engine::transport(TransportState::new(120.0, 1.0e9), 48_000);
    controller.execute(TransportAction::Play).unwrap();
    // ...and measure only this.
    bencher.bench_local(|| black_box(processor.process(black_box(256))));
}
```

```toml
# Cargo.toml
[dev-dependencies]
divan = "0.1"

[[bench]]
name = "costs"
harness = false
```

`black_box` hides a value from the optimiser, so it can't work the answer out at compile time and measure nothing.

What that file measures, as run for this page:

```sh
cd examples/observability && cargo bench
```

| Benchmark | What it is | Median | Allocations |
|---|---|---|---|
| `transport_block` | daw-lite's transport processing one 256-frame block | 10.4 ns | 0 |
| `record_block` | recording one block's duration on the real-time thread | 17.4 ns | 0 |
| `clock_twice` | reading the clock at the start and end of a block | 40.5 ns | 0 |
| `span_nobody_listening` | calling an instrumented function with no subscriber | 3.1 ns | 0 |
| `span_recorded` | the same call, with the span formatted by the terminal layer | 317 ns | 2 |
| `metric_as_event` | a counter written as a field on an event | 105 ns | 0 |
| `metric_as_instrument` | the same counter through an instrument held in a variable | 41 ns | 0 |

Machine: AMD Ryzen 9 9950X3D, Linux 6.18, rustc 1.99.1, 2026-11-30, with other builds running at the time (load average about 17 on 32 threads). The allocation column is from the first run of the same file that day.

What those numbers let us say, and nothing more:

- An audio block of 256 frames at 48 kHz lasts 5,333,333 ns. The transport uses 10 ns of it, and measuring the block (two clock reads and one record) costs about 58 ns.
- Instrumenting a function is free until someone listens (3 ns), so library code is instrumented without asking whether it's worth it.
- A recorded span costs a few hundred nanoseconds and allocates. That's fine for an action and it's the measured reason spans don't go inside `process`.

They don't say how any of it behaves on a phone, in a browser or under a real audio driver. Those need their own runs.

**Benchmark the claim, not the code.** A benchmark exists because a sentence somewhere depends on it. When the sentence goes, so does the benchmark.

## Counting allocations

"Doesn't allocate" is a yes-or-no claim, so it's a test, and it fails the build when it stops being true. One line installs an allocator that counts, and `assert_no_alloc` runs the code and fails if the calling thread allocated **or freed** anything:

```rust,ignore
// examples/daw-lite/crates/transport-engine/tests/no_alloc.rs
architect::rt::count_allocations!();

#[test]
fn processing_allocates_nothing() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 4.0), 48_000);
    controller.execute(Play).unwrap();
    // ...
    let beats = architect::rt::assert_no_alloc(|| {
        let mut beats = 0.0;
        for n in 0..2_000 {
            // ...
            beats = processor.process(256).end_beats;
        }
        beats
    });
    assert_eq!(beats, 4.0, "it played to the end and stopped");
}
```

Three things about it:

- **It counts per thread**, so other tests running at the same time don't disturb it, and a test can change things from a second thread while the first is measured.
- **It can't pass by accident.** If the test file forgot `count_allocations!()`, nothing would be counting and "zero" would mean nothing. `assert_no_alloc` checks first that an allocation is noticed, and fails with a message saying which line to add.
- **Each such test is its own file in `tests/`**, because a program has one global allocator.

Use the benchmark's allocation column to explore, and a test like this to hold the line.

## Build time

Build time is a performance claim like any other, and the [crate layout](/getting-started/crate-layout/) rests on one: *an edit inside an implementation rebuilds only that crate and what assembles it.* We don't estimate it. Cargo reports which crates it rebuilt:

```sh
# What did that edit rebuild?
cargo build --message-format=json 2>/dev/null \
  | jq -r 'select(.reason=="compiler-artifact" and .fresh==false) | .target.name' | sort -u
```

`examples/rebuild-cost/measure.sh` does this for two shapes of the same workspace (one with a facade crate, one with services) after the same one-line edit, and prints how many crates each rebuilt. The numbers and what they mean for CI are on [Builds](/getting-started/builds/).

Count **crates rebuilt**, not seconds. Seconds depend on the machine and on what the cache holds. The number of crates depends only on the dependency graph, which is the thing we control.

## Whole commands

For "how long does this command take", [`hyperfine`](https://github.com/sharkdp/hyperfine) runs it several times and reports the spread. It's in the dev shell.

```sh
cd examples/daw-lite
hyperfine --warmup 1 --runs 5 'cargo test -q -p timeline-doc --test hundred_peers'
```

```text
Time (mean ± σ):      3.461 s ±  0.056 s    [User: 16.625 s, System: 0.829 s]
Range (min … max):    3.376 s …  3.512 s    5 runs
```

That's the 100-person convergence test from [A Hundred People in One Session](/collaboration/scaling/), on the machine above. "User" is nearly five times the wall time because the simulated devices import on separate threads.

Always warm up once, so you measure the command and not a cold disk cache, and report the range with the mean. One run is an anecdote.

## Finding where the time goes

A benchmark says how long. A profile says where. That same test first took six minutes, and guessing would have had us rewrite the wrong part. `perf` showed where the time was:

```sh
# Build the test with symbols, then sample it while it runs.
cargo test -p timeline-doc --test hundred_peers --no-run
perf record --call-graph dwarf -- target/debug/deps/hundred_peers-*  # the path cargo printed
perf report --no-children --sort symbol
```

The report put nearly all the time inside Loro's import, and inside that in merging version records, once per incoming change. So the fixes were about *how we call import* (optimised dependencies, one batch per frame, peers in parallel), not about our own code. Each step was measured before the next one was tried; the table is on [the scaling page](/collaboration/scaling/#what-importing-costs-and-how-to-keep-it-small).

The order that works:

1. **Measure the whole thing**, so you know the starting number.
2. **Profile**, and read where the time is before changing anything.
3. **Change one thing.**
4. **Measure again**, and write the number down next to the change.

For time spent *waiting* (a lock, the network, another process), a profile shows nothing, because the program isn't running. That's what [traces](/observability/tracing/) are for: a span's `time.idle` is exactly that waiting.

## Writing a result down

A number without its conditions can't be checked or compared. Every result we publish has four things:

| | Example |
|---|---|
| **The command** | `cd examples/observability && cargo bench` |
| **The machine and toolchain** | AMD Ryzen 9 9950X3D, Linux 6.18, rustc 1.99.1 |
| **The date** | 2026-11-30 |
| **What it was compared with** | "one at a time: 333 ms; as one batch: 7 ms" |

Results live next to what they're about: in the docs page that makes the claim, or in the commit message of the change that made it true ("the 100-peer test runs in 3 seconds, was 6 minutes"). A comparison is two numbers from the same machine on the same day. Never set today's run beside last month's.

## Keeping a claim true

A measurement taken once goes stale. A claim that matters is turned into something that fails:

- **A yes-or-no claim is a test.** No allocations; every copy ends up identical; one import per frame.
- **A claim about time is a test with a generous bound**, wide enough that a busy CI machine never trips it and tight enough that a real regression does. The 100-person test takes about 3.5 seconds; a version that took 60 would mean batching had been lost.

```rust
use std::time::{Duration, Instant};

/// Stand-in for the work under test.
fn converge(peers: u32) -> u32 {
    (0..peers).map(|peer| peer % 7).sum()
}

# fn main() {
let began = Instant::now();
let result = converge(100);
let took = began.elapsed();

assert_eq!(result, 295);
// Far more than it takes today. Loose on purpose: this catches
// "it got ten times slower", not "it got ten percent slower".
assert!(took < Duration::from_secs(1), "took {took:?}");
# }
```

- **A claim about a running app is a metric with an alert**, or a number someone looks at: `processor_blocks_over_budget` staying at zero.

Small slowdowns (ten percent) can't be caught by a test on a shared machine; the noise is bigger than the signal. Those are found by running the benchmark before and after a change, on one quiet machine, when the change is one that could matter.

## Rules

- **No performance claim without a number, and no number without the command, the machine and the date.**
- **Benchmarks use `divan`**, live in `benches/`, and each one backs a sentence somewhere.
- **"Doesn't allocate" is a test** with a counting allocator, one file per test.
- **Build cost is counted in crates rebuilt**, from cargo's own output.
- **Whole commands are timed with `hyperfine`**, warmed up, with the range reported.
- **Profile before optimising, change one thing, measure again.**
- **Compare only runs from the same machine and the same day.**
- **A claim that matters becomes a test or a metric**, with a bound loose enough never to fail by accident.
