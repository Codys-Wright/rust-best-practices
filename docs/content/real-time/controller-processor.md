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
| Memory to free | an old sample, a replaced graph | sent back out, and dropped on another thread; the control side reserves a place first, so the way back never fills | `architect::rt::give_back` (`rtrb` inside) |

Picking the wrong row is the usual mistake, and the bugs it causes are quiet. daw-lite's transport first sent its state out through a queue. A queue can fill, so a state change could be lost, and nothing failed until someone looked at a stale screen.

## Declare how each field crosses

The gain pair above is forty lines, and most of them are wiring that looks the same in every pair. `#[architect::processor]` writes the wiring. You write a struct whose fields say which row of the table each one is:

| A field marked | Crosses | From the table |
|---|---|---|
| `#[command]` | control to real-time, each one once, in order | something to do |
| `#[value]` | control to real-time, only the newest | a larger value |
| `#[state]` | real-time to control, only the newest, and subscribers are woken | a value coming out |
| `#[measure]` | real-time to control, one number | a number that changes |
| `#[control]` | nowhere: the controller's own, shared by its clones | |
| (nothing) | nowhere: the processor's own | |

The gain stage again, with a mute command and a state added:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action { Mute, Unmute }

/// A gain stage.
#[architect::processor(name = "gain")]
pub struct Gain {
    /// Mute and unmute. Private: callers go through `execute` below.
    #[command(capacity = 16)]
    actions: Action,
    /// The level to aim for.
    #[value]
    pub level: f32,
    /// Whether it's muted.
    #[state]
    pub muted: bool,
    /// The loudest sample in the last block.
    #[measure]
    pub peak: f32,
    /// How many actions were sent (the controller's own).
    #[control]
    #[init(0)]
    sent: u64,
    /// The level right now, gliding to the target (the processor's own).
    #[init(1.0)]
    current: f32,
}

// You write what a block does...
impl GainProcessor {
    pub fn process(&mut self, block: &mut [f32]) {
        while let Some(action) = self.actions.pop() {
            self.muted.set(action == Action::Mute); // subscribers are woken, if it changed
        }
        let target = if self.muted.get() { 0.0 } else { *self.level.read() };
        let mut peak = 0.0_f32;
        for sample in block {
            self.current += (target - self.current) * 0.5;
            *sample *= self.current;
            peak = peak.max(sample.abs());
        }
        self.peak.set(peak);
    }
}

// ...and anything the controller does beyond the generated methods.
impl GainController {
    pub fn execute(&self, action: Action) -> bool {
        let mut sent = self.sent.lock(); // held across the send: one step
        let queued = self.send_actions(action).is_ok();
        *sent += u64::from(queued);
        queued
    }
}

# fn main() {
// Starting values are the arguments, in declaration order: `level`, then `muted`.
let (controller, mut processor) = Gain::pair(1.0, false);

controller.set_level(0.5);            // any thread
assert!(controller.execute(Action::Unmute));

let mut block = [1.0_f32; 4];
processor.process(&mut block);        // the real-time thread
assert_eq!(block, [0.75, 0.625, 0.5625, 0.53125]); // gliding from 1.0 towards 0.5
assert_eq!(controller.peak(), 0.75);
assert!(!controller.muted());
# }
```

From `struct Gain` you get `GainProcessor`, `GainController` (which is `Clone`), and `Gain::pair(..)`. What each field becomes:

| A field marked | In the processor | Methods on the controller |
|---|---|---|
| `#[command] actions: T` | `self.actions.pop()` | `send_actions(T)`, which hands the command back if the queue is full |
| `#[value] level: T` | `self.level.read()` | `set_level(T)`, and `set_level_with(\|buffer\| ..)` to refill a reused buffer |
| `#[state] muted: T` | `self.muted.get()`, `self.muted.set(T)` | `muted()`, `subscribe_muted()` (a `watch` channel) |
| `#[measure] peak: T` | `self.peak.set(T)` | `peak()` |
| `#[control] sent: T` | absent | none: `self.sent.lock()` in your own methods |

The rules that make it predictable:

- **A generated method has the field's visibility.** `actions` is private above, so nothing outside the module can send a raw command: `execute` is the only way in. `level` is `pub`, so `set_level` is.
- **Starting values are `pair`'s arguments, in declaration order**, for every field that holds a value. `#[init(expr)]` gives a field its starting value in place, and may use the fields before it. A command queue starts empty and a measurement starts at zero.
- **Doc comments on a field become the docs of its methods.**
- **A type that can't cross the way it's marked is a compile error on that field.** A `#[state]` must be `Copy` (so setting it can't allocate), and a `#[measure]` is one number.
- **`#[control]` is how a controller checks and sends as one step.** While `execute` holds `self.sent.lock()`, no other clone of the controller can send.

Every generated processor also carries a stopwatch and its own name. The host runs it with `processor.timed(budget_nanos, |p| p.process(..))`, and `controller.meter()` hands out the readings (see [Observing a Real-time Thread](/observability/real-time/)). `latency = <frames>` in the attribute declares how much the processor delays its output.

### What the macro doesn't cover

- **Events coming out of the processor** ("the loop wrapped", a MIDI message to write). There's no attribute for a real-time-to-control queue, so daw-lite's `midi-port` is still written by hand: a queue, and a writer thread that makes the system calls.
- **Generic structs.** Put what varies in a field.
- **Memory to free.** A `#[value]` drops the old value on the control side for you. Anything else you hand back yourself.
- **`process` itself.** The macro can't see whether your code allocates. The test below does.

## A pair with commands: the transport

daw-lite's transport takes actions in (commands: each one counts) and sends its state out (a value: only the latest counts). The whole declaration:

```rust,ignore
// examples/daw-lite/crates/transport-engine/src/lib.rs
#[architect::processor(name = "transport")]
pub struct Transport {
    #[command(capacity = 64)]
    actions: TransportAction,
    #[state]
    pub state: TransportState,
    #[measure]
    pub now: Micros,
    #[control]
    #[init(state)]
    expected: TransportState,
    #[init(0)]
    frames: u64,
    sample_rate: u32,
}
```

`expected` is what the state will be once everything already sent has been applied. `execute` checks each action against it, so two Plays sent within one block can't both pass (see [Actions](/actions/#one-function-runs-every-action)).

From the outside:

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
    let (start, end) = (micros(self.frames, self.sample_rate), micros(self.frames + u64::from(frames), self.sample_rate));
    let mut state = self.state.get();

    // Actions take effect on a block boundary.
    while let Some(action) = self.actions.pop() {
        if let Ok(next) = state.apply(action, start) {
            state = next;
        }
    }
    // Reaching the end of the song stops the transport.
    if state.ended_at(start) {
        state = state.apply(TransportAction::Stop, start).unwrap_or(state);
    }
    self.state.set(state); // tells subscribers, and only if it changed

    self.frames += u64::from(frames);
    self.now.set(end);
    Block { frames, playing: state.playing, start_beats: state.position_at(start), end_beats: state.position_at(end) }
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
    clock: Timed<MidiClock>,
    clips: ClipPlayerProcessor,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    fn process(&mut self, frames: u32, budget_nanos: u64) {
        let midi = &mut self.midi;
        let block = self.transport.timed(budget_nanos, |transport| transport.process(frames));
        self.clock.timed(budget_nanos, |clock| clock.process(&block, midi));
        self.clips.timed(budget_nanos, |clips| clips.process(&block, midi));
    }
}
```

Each call goes through `timed`, which records how long that processor took, so a slow block names its cause. Two of the three are generated pairs. The MIDI clock is a plain struct with no controller, wrapped in `rt::Timed` so it's measured the same way.

When the set of processors is chosen at run time (a plugin chain), use an enum of processors, or one `dyn` call per processor per block. Never one per sample.

## Proving it

"Doesn't allocate" is tested, not assumed. It takes three lines: install the counting allocator, run the code inside `assert_no_alloc`, and the test fails if that thread allocated or freed anything.

```rust,ignore
// examples/daw-lite/crates/transport-engine/tests/no_alloc.rs
architect::rt::count_allocations!();
// ...
let beats = architect::rt::assert_no_alloc(|| {
    let mut beats = 0.0;
    for n in 0..2_000 {
        if n == 500 {
            controller.execute(Seek { beats: 1.0 }).unwrap();
        }
        beats = processor.process(256).end_beats;
    }
    beats
});
```

It counts on the calling thread only, so a second thread can change things meanwhile: the clip player's test publishes new schedules from another thread while 20,000 blocks run (see [Playing the Shared Document](/real-time/following-the-document/#proving-it)).

Processors are also tested without a device: call `process` by hand with known input and compare the output. Every daw-lite test runs that way, so they're exact and need no sound card.

## A controller isn't a service

They answer different questions, so a feature can have one, the other or both.

| | A service | A controller |
|---|---|---|
| It is | a trait, in a contract crate | a concrete handle, in an implementation crate |
| It answers | what may other crates ask this feature to do? | how do I reach the thread that has a deadline? |
| Who knows it | anyone who needs the feature | its own crate, and the assembly |
| It exists when | another crate calls the feature | the feature has a processor |

When a feature has both, **the controller implements the service**. daw-lite's transport is the example: `transport::Transport` is the service every front end holds, and `TransportController` (generated by the macro) implements it. The engine's server never names the controller. It holds a `TransportRef`, so its tests hand it a fake and it doesn't recompile when the engine changes.

Plenty of features have only one:

- **A service with no controller**: a media store, the project document, a file importer. Nothing in them has a deadline, so they're a trait and an ordinary implementation.
- **A controller with no service**: a meter's reader. Only the assembly touches it, so a trait would be ceremony.

And when code is neither called by other crates nor on a deadline, it's a function in a library or a rule in a contract, and needs no pattern at all.

## Where this is going

The macro knows how a field crosses a thread. It doesn't yet know what [kind of state](/state/kinds/) the field is. The next step, which is a design and not built, is for a field to say that too: a `#[value]` that is also Document state would be saved, synced to everyone in the session and undoable, with the controller following the shared [document](/collaboration/documents/) and a gesture landing as one [undo](/state/undo/) step. Today that link is written by hand, once: the engine's hub tells the clip player to `follow` the timeline whenever the document changes.

## Rules

**In `process`:**

- No allocation: no `Vec::push`, `Box::new`, `String`, `format!`, or `collect`. Allocate in the constructor or a `prepare` step.
- No locks, no `async`, no channels that can block, no file or network I/O, no logging.
- No panics: no `unwrap` on something that can fail, no indexing that can go out of bounds.
- The one system call allowed is waking a thread that's already waiting (`Thread::unpark`), and only when something changed. It never waits.

**For the pair:**

- **Declare the pair with `#[architect::processor]`.** Write one by hand only for what the macro doesn't cover, and say why in the crate's docs.
- **Ask of each field: is it a command, a value, state, or a measurement?** The answer is its attribute.
- **Keep a command field private** when actions must be checked, and give the controller one `execute`.
- **Every pair has a test with `assert_no_alloc`.**
- The processor is owned by one thread and never shared. The controller holds no reference to it.
- A change of meaning (what an action does, when it's refused) is a pure function in the contract, not code in the processor.
- A processor crate is `no_std` when it can be, so it also builds for the browser (an AudioWorklet) and for embedded.
- Heavy work that can't meet the deadline (decoding a file, loading a model) happens on the control side, and the result is handed over through a queue.
