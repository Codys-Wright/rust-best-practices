+++
title = "Controller and Processor"
weight = 1
+++

Anything with a real-time loop is built as two halves, made together:

- **The Processor** runs the loop. One thread owns it and calls it with `&mut self`, once per block. It never allocates, locks, waits or makes a system call that can block.
- **The Controller** is the handle everything else holds: the UI, actions, other services. It's cheap to clone and safe to use from any thread.

The two halves never share a lock. They talk through things that can't block: atomics and lock-free queues.

VST3 and CLAP split a plugin the same way (an audio processor, and a controller on the main thread). The pattern isn't about audio, though. It fits any work with a fixed time budget:

| Processor | Its unit of work | Controller |
|---|---|---|
| an audio effect | a block of samples | parameters, meters |
| the transport | a block of time | play, stop, seek; the state for the UI |
| a video effect | a frame, from a pool allocated up front | grade parameters, frame statistics |
| lighting output | a DMX universe per tick | which cue runs, intensity |
| a simulation | a fixed time step | inputs, snapshots |

## The smallest pair

A gain stage. The level goes in through an atomic, and the peak comes out through another.

```rust
use std::sync::{Arc, atomic::{AtomicU32, Ordering}};

/// One `f32` that one side writes and the other reads, without a lock.
#[derive(Clone, Default)]
pub struct Shared(Arc<AtomicU32>);

impl Shared {
    pub fn set(&self, value: f32) {
        self.0.store(value.to_bits(), Ordering::Relaxed);
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// The real-time half. Owned by the audio thread.
pub struct GainProcessor {
    level: Shared,
    peak: Shared,
    current: f32,
}

/// The control half. Clone it anywhere.
#[derive(Clone)]
pub struct GainController {
    level: Shared,
    peak: Shared,
}

/// Make the pair.
pub fn gain() -> (GainController, GainProcessor) {
    let (level, peak) = (Shared::default(), Shared::default());
    level.set(1.0);
    (GainController { level: level.clone(), peak: peak.clone() }, GainProcessor { level, peak, current: 1.0 })
}

impl GainProcessor {
    /// One block. No allocation, no locks, no waiting.
    pub fn process(&mut self, block: &mut [f32]) {
        let target = self.level.get();
        let mut peak = 0.0_f32;
        for sample in block {
            self.current += (target - self.current) * 0.01; // glide to the new level: no clicks
            *sample *= self.current;
            peak = peak.max(sample.abs());
        }
        self.peak.set(peak);
    }
}

impl GainController {
    pub fn set_level(&self, level: f32) {
        self.level.set(level);
    }
    pub fn peak(&self) -> f32 {
        self.peak.get()
    }
}

# fn main() {
let (controller, mut processor) = gain();

// The audio thread owns the processor.
let audio = std::thread::spawn(move || {
    let mut block = [0.5_f32; 256];
    processor.process(&mut block);
    block[0]
});

// Any other thread holds the controller.
controller.set_level(0.5);
# assert!(audio.join().unwrap() <= 0.5);
# assert!(controller.peak() > 0.0);
# }
```

The processor knows nothing about who controls it, and the controller can't reach the processor's state, only the two shared values. That's the whole pattern: everything else is a choice of what crosses between the halves.

## What crosses, and how

| What | Example | How it crosses | Crate |
|---|---|---|---|
| A number that changes | gain, tempo, a meter | an atomic: one side writes, the other reads the latest | `std` |
| Something to do, exactly once, in order | play, seek, load a sample | a lock-free queue, into the processor | `rtrb` |
| Something that happened | the song ended, a loop wrapped | a lock-free queue, out of the processor | `rtrb` |
| A larger value, where only the latest matters | the schedule of clips to play, a spectrum | a triple buffer: the reader always gets the latest whole value | `triple_buffer` |
| Memory to free | an old sample, a replaced graph | sent back out, and dropped on another thread | `basedrop` |

Use the crates directly. There's nothing to wrap.

## A pair with commands: the transport

daw-lite's transport takes actions in through a queue (commands: each one counts) and sends its state out through a triple buffer (a value: only the latest counts) (`examples/daw-lite/crates/transport-engine`):

```rust
use transport::{TransportAction, TransportState};

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
// 120 bpm, 64 beats long, at 48 kHz.
let (controller, mut processor) = transport_engine::transport(TransportState::new(120.0, 64.0), 48_000);
let mut state = controller.subscribe();

controller.execute(TransportAction::Play).unwrap(); // from any thread
let block = processor.process(480);                 // on the audio thread: one 10 ms block

assert!(block.playing);
assert_eq!((block.start_beats, block.end_beats), (0.0, 0.02));

state.changed().await.unwrap();                     // subscribers are woken
assert!(state.borrow().playing);
# }
```

Inside, the processor's whole job each block is short:

```rust,ignore
// examples/daw-lite/crates/transport-engine/src/lib.rs
pub fn process(&mut self, frames: u32) -> Block {
    let done = self.frames.load(Ordering::Relaxed);
    let (start, end) = (micros(done, self.sample_rate), micros(done + u64::from(frames), self.sample_rate));
    let before = self.state;

    // Actions take effect on a block boundary.
    while let Ok(action) = self.actions.pop() {
        if let Ok(next) = self.state.apply(action, start) {
            self.state = next;
        }
    }
    // Reaching the end of the song stops the transport.
    if self.state.ended_at(start) {
        self.state = self.state.apply(TransportAction::Stop, start).unwrap_or(self.state);
    }
    if self.state != before {
        self.latest.write(self.state); // a swap: it can't be full, and it can't block
        self.pump.unpark(); // one wake-up, only when something changed
    }

    self.frames.store(done + u64::from(frames), Ordering::Relaxed);
    Block { frames, playing: self.state.playing, start_beats: self.state.position_at(start), end_beats: self.state.position_at(end) }
}
```

The rules for what each action does aren't in the processor at all. `apply`, `ended_at` and `position_at` are pure functions in the `transport` contract, shared with the UI and tested on their own (see [Actions](/actions/)). The processor only decides *when*: on a block boundary.

How a state change gets from that queue to everyone who cares is the next page, [Getting State Everywhere](/real-time/state-everywhere/). A pair whose input is a value, not commands, is on [Playing the Shared Document](/real-time/following-the-document/).

## Processors compose without cost

The audio thread runs several processors in order. Put them in one struct, generic over anything that varies, and the calls are static: no `dyn`, no allocation.

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
struct AudioThread<M> {
    transport: TransportProcessor,
    clock: MidiClock,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    fn process(&mut self, frames: u32) {
        let block = self.transport.process(frames);
        self.clock.process(&block, &mut self.midi);
    }
}
```

When the set of processors is chosen at run time (a plugin chain), use an enum of processors, or one `dyn` call per processor per block. Never one per sample.

## Proving it

"Doesn't allocate" is tested, not assumed. The test replaces the allocator with one that counts on the calling thread, then runs 2,000 blocks with actions arriving:

```rust,ignore
// examples/daw-lite/crates/transport-engine/tests/no_alloc.rs
let before = ALLOCATIONS.with(Cell::get);
for n in 0..2_000 {
    if n == 500 {
        controller.execute(Seek { beats: 1.0 }).unwrap();
    }
    beats = processor.process(256).end_beats;
}
assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
```

Processors are also tested without a device: call `process` by hand with known input and compare the output. Every daw-lite test runs that way, so they're exact and need no sound card.

## Where this is going: declare the kind, and the wiring follows

Today a pair is written by hand, as above. The plan is a macro, `#[architect::processor]`, where each field says which [kind of state](/state/kinds/) it is, and the plumbing for that kind is generated. This is a design, not built yet:

```rust,ignore
#[architect::processor]
pub struct Gain {
    /// Document: saved, synced to everyone in the session, undoable.
    /// Reaches the audio thread as an atomic, smoothed.
    #[document(range = -60.0..=12.0, default = 0.0, unit = "dB")]
    level: Param<f32>,

    /// Measurement: written by the processor, read by anyone at their own rate.
    #[measurement]
    peak: Meter<f32>,
}
```

From that, the controller would get:

- `set_level` as an [action](/actions/), which commits to the shared [document](/collaboration/documents/). Every device's controller follows the document and updates its own processor, so a fader moved on one machine moves on all of them;
- a gesture (`begin`, live values through presence, `end`) that lands as one change and one [undo](/state/undo/) step;
- `peak()`, read from the atomic;
- the parameter's range, unit and text form, for generic UIs and plugin formats.

So the state kinds aren't only vocabulary. They're what the macro is told, and a field can't be saved, synced or undone by accident: it is what it's declared to be.

## Rules

**In `process`:**

- No allocation: no `Vec::push`, `Box::new`, `String`, `format!`, or `collect`. Allocate in the constructor or a `prepare` step.
- No locks, no `async`, no channels that can block, no file or network I/O, no logging.
- No panics: no `unwrap` on something that can fail, no indexing that can go out of bounds.
- The one system call allowed is waking a thread that's already waiting (`Thread::unpark`), and only when something changed. It never waits.

**For the pair:**

- The processor is owned by one thread and never shared. The controller holds no reference to it.
- A change of meaning (what an action does, when it's refused) is a pure function in the contract, not code in the processor.
- A processor crate is `no_std` when it can be, so it also builds for the browser (an AudioWorklet) and for embedded.
- Heavy work that can't meet the deadline (decoding a file, loading a model) happens on the control side, and the result is handed over through a queue.
