+++
title = "Observing a Real-time Thread"
weight = 5
+++

Everything on the other pages is forbidden inside `process`. A log line formats text and takes a lock. A recorded span allocates twice and takes about 300 ns (measured on [Performance](/observability/performance/)). An exporter does network I/O. Any of them can make a block late, and a late block is a click everyone hears.

But the real-time thread is the one we most need numbers from. "The engine never misses a deadline" is the claim the whole [Controller and Processor](/real-time/controller-processor/) design exists for.

So the measuring is split the same way the work is:

- **The real-time side writes numbers into atomics** that were allocated before it started. A few adds per block. It never formats, allocates, locks or waits.
- **The control side reads them** when it likes and does everything else: events, metrics, an HTTP route.

## The recorder and the reader

One pair, made together, like any controller and processor. You don't write it: it's `architect::rt::block_meter`, and every [`#[architect::processor]`](/real-time/controller-processor/#declare-how-each-field-crosses) has one built in. This is its core, cut down to what fits on a page, because it's worth knowing what a meter costs and why its numbers can be trusted:

```rust
use std::sync::{Arc, atomic::{AtomicU64, Ordering::Relaxed}};

const BUCKETS: usize = 32;

#[derive(Default)]
struct Shared {
    blocks: AtomicU64,
    total_nanos: AtomicU64,
    max_nanos: AtomicU64,
    over_budget: AtomicU64,
    /// `buckets[n]` counts blocks that took under 2ⁿ microseconds (and not under 2ⁿ⁻¹).
    buckets: [AtomicU64; BUCKETS],
}

/// Make the pair: the recorder for the real-time thread, the reader for
/// everyone else.
pub fn block_stats() -> (Recorder, Reader) {
    let shared = Arc::new(Shared::default());
    (Recorder(shared.clone()), Reader(shared))
}

/// The real-time thread's side.
pub struct Recorder(Arc<Shared>);

impl Recorder {
    /// Record one block that took `nanos`, against a budget of
    /// `budget_nanos` (the block's own length in time). Real-time safe.
    pub fn record(&self, nanos: u64, budget_nanos: u64) {
        let shared = &self.0;
        shared.blocks.fetch_add(1, Relaxed);
        shared.total_nanos.fetch_add(nanos, Relaxed);
        shared.max_nanos.fetch_max(nanos, Relaxed);
        if nanos > budget_nanos {
            shared.over_budget.fetch_add(1, Relaxed);
        }
        let micros = nanos / 1_000;
        let bucket = (u64::BITS - micros.leading_zeros()) as usize; // 0 for under 1 µs
        shared.buckets[bucket.min(BUCKETS - 1)].fetch_add(1, Relaxed);
    }
}

/// Everyone else's side. Cheap to clone.
#[derive(Clone)]
pub struct Reader(Arc<Shared>);

/// The numbers at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub blocks: u64,
    pub mean_micros: f64,
    /// Half of all blocks took less than this.
    pub p50_micros: u64,
    /// 99 in 100 blocks took less than this.
    pub p99_micros: u64,
    pub max_micros: f64,
    /// Blocks that took longer than their budget: each is an audible glitch.
    pub over_budget: u64,
}

impl Reader {
    pub fn snapshot(&self) -> Snapshot {
        let shared = &self.0;
        let blocks = shared.blocks.load(Relaxed);
        let mut counts = [0u64; BUCKETS];
        for (count, bucket) in counts.iter_mut().zip(&shared.buckets) {
            *count = bucket.load(Relaxed);
        }
        // The upper edge of the bucket that holds the given share of blocks.
        let percentile = |share: f64| {
            let (mut seen, target) = (0u64, (blocks as f64 * share) as u64);
            for (n, count) in counts.iter().enumerate() {
                seen += count;
                if seen > target {
                    return 1u64 << n;
                }
            }
            0
        };
        Snapshot {
            blocks,
            mean_micros: if blocks == 0 { 0.0 } else { shared.total_nanos.load(Relaxed) as f64 / blocks as f64 / 1_000.0 },
            p50_micros: percentile(0.50),
            p99_micros: percentile(0.99),
            max_micros: shared.max_nanos.load(Relaxed) as f64 / 1_000.0,
            over_budget: shared.over_budget.load(Relaxed),
        }
    }
}

# fn main() {
let (recorder, reader) = block_stats();

// The real-time thread: 99 quick blocks (3 µs) and one slow one (9 ms),
// against a 5 ms budget.
let audio = std::thread::spawn(move || {
    for _ in 0..99 {
        recorder.record(3_000, 5_000_000);
    }
    recorder.record(9_000_000, 5_000_000);
});
# audio.join().unwrap();

// Anyone else, at any time:
let stats = reader.snapshot();
assert_eq!((stats.blocks, stats.over_budget), (100, 1));
assert_eq!(stats.p50_micros, 4);       // 3 µs is in the bucket "under 4"
assert_eq!(stats.max_micros, 9_000.0); // the one that was late
# }
```

Why it's shaped this way:

- **Buckets that double in width.** Block times range from a few microseconds to, on a bad day, many milliseconds. Thirty-two counters that each cover twice the last one span from 1 µs to over half an hour, and finding the bucket is one instruction (count the leading zeros). The price is precision: a percentile is the upper edge of its bucket, so it's right to within a factor of two. That's enough to tell "4 µs" from "4 ms", which is the question.
- **`over_budget` is exact.** It's the number that matters most (each one is a glitch), so it's counted directly against the block's real deadline, not read off a bucket.
- **`max` is kept separately**, because the worst block is the one a percentile hides.
- **`Relaxed` is enough.** These are independent counters, and a snapshot that's one block out of date is fine. A snapshot taken mid-block can be off by one between fields; nothing depends on them agreeing exactly.

## Where the timing happens

Not inside a processor. The loop that *calls* `process` times it, and the processors stay pure functions of their input. First the whole block, so the number covers every processor on the thread:

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs, in the audio thread's loop
let began = Instant::now();
late.record(began.saturating_duration_since(due).as_nanos() as u64, budget_nanos);
thread.time(budget_nanos, || audio.process(frames, budget_nanos));
```

`thread` and `late` are two recorders from `rt::block_meter`: one for the whole block (`time` reads the clock before and after the closure), one for how late the thread was woken.

A meter's name is its kind (`Processor::NAME`). A host that runs many of one kind, a graph with a gain on every track, says which is which with `meter.set_label("vocal gain")`; every clone of that meter reads it back with `label()`, and the real-time side never touches it.

The budget is the block's own length: 256 frames at 48 kHz is 5,333,333 ns.

Reading the clock is allowed on a real-time thread. On Linux it's answered without entering the kernel, and it never waits. What measuring costs, from `cargo bench` in `examples/observability` (details on [Performance](/observability/performance/)):

| | Median | Share of a 5.33 ms block |
|---|---|---|
| Two clock reads (`clock_twice`) | 40.5 ns | 0.0008% |
| One `record` (`record_block`) | 17.4 ns | 0.0003% |
| daw-lite's transport processing the block (`transport_block`), for scale | 10.4 ns | 0.0002% |

So every block is measured, always, in every build. There's no "profiling mode" to forget to turn on.

## Every processor on its own

A DAW's performance meter lists every track and plug-in with the CPU it uses and the delay it adds. That's what finds a bottleneck: "the audio thread is at 40%" says something is slow, and the list says what.

A processor made by `#[architect::processor]` has the stopwatch built in: the host calls `processor.timed(budget, |p| p.process(..))`, and the controller hands out the readings with `meter()`. A processor written by hand (daw-lite's MIDI clock is a plain struct) says its name, and `rt::timed` puts the same stopwatch round it:

```rust
use architect::rt::{self, Metered, Processor};

/// A processor written by hand says its name (and its delay, if it has one).
struct Doubler;
impl Processor for Doubler {
    const NAME: &'static str = "doubler";
}
impl Doubler {
    fn process(&mut self, sample: f32) -> f32 {
        sample * 2.0
    }
}

# fn main() {
let mut doubler = rt::timed(Doubler);

// On the real-time thread: one block's work, through `timed`.
let budget_nanos = 5_333_333; // 256 frames at 48 kHz
assert_eq!(doubler.timed(budget_nanos, |doubler| doubler.process(0.25)), 0.5);

// Anywhere else: the meter.
let meter = doubler.meter();
assert_eq!((meter.name(), meter.stats().blocks, meter.stats().over_budget), ("doubler", 1, 0));
assert!(meter.stats().load_percent < 1.0, "it used a tiny share of the block's time");
# }
```

In daw-lite the audio thread is three processors, two generated and one by hand, all called the same way:

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
struct AudioThread<M> {
    transport: TransportProcessor,
    clock: Timed<MidiClock>,
    clips: ClipPlayerProcessor,
    midi: M,
}

fn process(&mut self, frames: u32, budget_nanos: u64) {
    let midi = &mut self.midi;
    let block = self.transport.timed(budget_nanos, |transport| transport.process(frames));
    self.clock.timed(budget_nanos, |clock| clock.process(&block, midi));
    self.clips.timed(budget_nanos, |clips| clips.process(&block, midi));
}
```

The list the engine reports is built as the chain is: each processor is added to it in the same line that puts it in place, so the report can't list something that doesn't run, or miss something that does.

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
let mut meters = Meters::new();
meters.push(thread_meter);
let audio = AudioThread {
    transport: meters.add(transport_processor),
    clock: meters.add(rt::timed(MidiClock::default())),
    clips: meters.add(clip_processor),
    midi,
};
meters.push(late_meter);
```

So adding a fourth processor is three edits, all in this one file: a field, a line in `process`, and a line here. Its name and its delay come from the processor itself.

What each processor reports:

| | What it is | Why you want it |
|---|---|---|
| **Load** | the share of the block's time it used, on average | what a DAW calls CPU. Add them up to see where the thread's time goes |
| **Peak load** | the same for its single worst block | the average hides spikes, and one spike is a glitch |
| **Mean, 99%, longest** | block times | the 99% and the longest are the ones that threaten the deadline |
| **Over budget** | blocks that took longer than the block lasts | counted exactly. Each is audible |
| **Latency** | how many frames it delays its output by, as the processor declares it (`latency = ..` in the attribute, or `latency_frames()` on a hand-written one) | a look-ahead limiter says its look-ahead. The engine adds them up, and that total is what delay compensation shifts everything else by |

And one that isn't a processor: **wake-up lateness**, how long after a block was due the thread actually started on it. Later than a whole block is an underrun: the device ran out of audio, whatever the processors did.

All of it, from the engine behind this guide's demo (`just stats`):

```text
                       load     peak       mean  99% under    longest   over  latency
audio thread         0.185%   52.10%     9.9 µs      64 µs    2779 µs      0        0
transport            0.050%   51.43%     2.7 µs      16 µs    2743 µs      0        0
midi clock           0.003%    5.62%     0.2 µs       1 µs     300 µs      0        0
clip player          0.079%   50.18%     4.2 µs      32 µs    2677 µs      0        0
wake-up lateness     2.616%  804.88%   139.5 µs    2048 µs   42927 µs     99        0

blocks             28853
total latency      0 frames (0.00 ms)
```

That reading is worth a second look, because it found something. The processors are fine: 0.185% load, nothing over budget. But the thread was **woken late 99 times**, once by 43 ms, and blocks that normally take 10 µs took 2.7 ms. The machine was compiling at the time, and daw-lite's stand-in audio thread has no real-time priority, so the compiler was scheduled ahead of it. A real audio driver's thread wouldn't be, and this is the number that would say so if it were. Without the lateness row, the table would have read as "all good".

What can't be measured from here: time inside a plug-in that isn't ours is one number per plug-in (we time the call, not its insides), and the audio driver's own latency comes from the device, not from a meter.

## Getting the numbers out

A `Meter` is an ordinary value on the control side (`name()`, `latency_frames()`, `stats()`), so it goes wherever numbers go.

**A route and a command.** daw-lite's engine serves the snapshot, and the CLI prints it:

```sh
curl -s http://127.0.0.1:8191/stats     # or: daw stats
```

```json
{"processors":[{"name":"audio thread","latency_frames":0,"stats":{"blocks":28853,"load_percent":0.185,"peak_load_percent":52.1,"mean_micros":9.9,"p50_micros":8,"p99_micros":64,"max_micros":2779.0,"over_budget":0}},
               {"name":"transport","latency_frames":0,"stats":{"...":"..."}}],
 "latency_frames":0,"sample_rate":48000,"clips_sounding":0,"midi_messages":149}
```

That's the reading the table above was printed from (shortened here): one entry per meter, in the order the processors run.

(daw-lite's audio thread is simulated: it sleeps between blocks where a sound card would call back. The numbers describe that loop, not a real driver.)

**An event, which is also metrics.** A thread on the control side wakes now and then and reports what happened since last time. This is the step that connects a real-time thread to everything on the [Metrics](/observability/metrics/) page:

```rust
# use std::{io, sync::{Arc, Mutex}};
# #[derive(Debug, Clone, Copy, Default)]
# pub struct Snapshot { pub blocks: u64, pub p50_micros: u64, pub p99_micros: u64, pub max_micros: f64, pub over_budget: u64 }
# fn logged(work: impl FnOnce()) -> String {
#     struct Sink(Arc<Mutex<Vec<u8>>>);
#     impl io::Write for Sink {
#         fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#         fn flush(&mut self) -> io::Result<()> { Ok(()) }
#     }
#     let text = Arc::new(Mutex::new(Vec::new()));
#     let sink = text.clone();
#     let subscriber = tracing_subscriber::fmt().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().with_target(false).finish();
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
/// Say what the real-time thread did since `before`, as one event.
pub fn report(processor: &'static str, now: &Snapshot, before: &Snapshot) {
    tracing::info!(
        processor,
        monotonic_counter.processor_blocks = now.blocks - before.blocks,
        monotonic_counter.processor_blocks_over_budget = now.over_budget - before.over_budget,
        gauge.processor_block_p50_us = now.p50_micros,
        gauge.processor_block_p99_us = now.p99_micros,
        gauge.processor_block_max_us = now.max_micros,
        "processor report"
    );
}

# fn main() {
# let before = Snapshot::default();
# let now = Snapshot { blocks: 1_875, p50_micros: 4, p99_micros: 32, max_micros: 180.5, over_budget: 0 };
# let log = logged(|| {
// On the control side, every ten seconds or so:
//     let now = meter.stats();
report("audio", &now, &before);
//     before = now;
# });
# assert!(log.contains("processor report processor=\"audio\" monotonic_counter.processor_blocks=1875"), "{log}");
# assert!(log.contains("gauge.processor_block_max_us=180.5"), "{log}");
# }
```

```text
 INFO processor report processor="audio" monotonic_counter.processor_blocks=1875 monotonic_counter.processor_blocks_over_budget=0 gauge.processor_block_p50_us=4 gauge.processor_block_p99_us=32 gauge.processor_block_max_us=180.5
```

One line in the log every ten seconds, and five series on a dashboard: blocks processed, blocks over budget, and the typical, 99th-percentile and worst block time. `processor` has one value per real-time thread, so it's a safe attribute.

The alert that matters is the simplest one: **`processor_blocks_over_budget` rose.**

`report` runs in `examples/observability` (`cargo run` prints it, and exports it when a collector is configured). daw-lite's engine does the same for every meter in the table above, every ten seconds, so each number there is also a series split by `processor`: `processor_load_percent`, `processor_peak_load_percent`, `processor_block_p99_us`, `processor_blocks_over_budget`, `processor_latency_frames` and the rest. The audio thread as a whole is one line in the terminal; its parts are reported at debug level, so they're charted without filling the log.

## Events from the real-time thread

Sometimes a count isn't enough and you want the moment: "the loop wrapped", "a voice was stolen". That's a small value pushed onto the lock-free queue the processor already uses to tell the controller things (see [what crosses, and how](/real-time/controller-processor/#what-crosses-and-how)). The control side pops it and logs it there, with the block's time if it matters.

If the queue is full, the processor drops the event and counts the drop in an atomic. It never waits for room.

## Rules

**In `process`:**

- No `tracing` macro, no span, no metric, no `println!`. Not at any level, not "just while debugging".
- Numbers go into atomics that existed before the thread started. Moments go onto a preallocated lock-free queue, and are dropped (and counted) if it's full.
- Reading the clock is fine.

**Around it:**

- **Every block is timed, in every build**, by the loop that calls `process`.
- **Every processor is timed on its own**, and says how much it delays its output. A slow thread must be able to name its cause.
- **Measure how late the thread was woken**, not only how long the work took.
- **Count blocks over budget exactly.** Keep the maximum separately. Percentiles can be approximate.
- **The control side turns readings into events and metrics**, on its own schedule.
- **A real-time claim is checked against this record**, in a test where it can be and in a running app where it can't.
