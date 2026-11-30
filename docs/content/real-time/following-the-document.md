+++
title = "Playing the Shared Document"
weight = 3
+++

The timeline is [Document state](/state/kinds/): it lives in a shared document that anyone in the session can change at any moment. The audio thread has to play it, and the audio thread can't read a document. Reading one takes locks and allocates.

So playback is a [Controller/Processor pair](/real-time/controller-processor/) like any other:

- **The controller follows the document.** When the timeline changes, it works out a *schedule* (what to play, in the form the audio thread wants) and publishes it.
- **The processor plays the latest schedule.** Each block, it sends a note on where a clip starts and a note off where one ends, on the exact frame.

This is daw-lite's `clip-player` crate, 143 lines.

## The whole thing, from the outside

```rust
use clip_player::{FIRST_NOTE, VELOCITY, clip_player};
use midi::MidiEvent;
use timeline::{Clip, ClipId, Timeline};
use transport::Block;

let (controller, mut processor) = clip_player();

// The control side, whenever the document changes: one clip, from beat 1 to beat 1.5.
controller.follow(&Timeline::from_clips([Clip { id: ClipId(1), track: 0, start_beats: 1.0, length_beats: 0.5 }]));

// The audio thread: 200 blocks of 256 frames, playing at 120 bpm and 48 kHz.
let block_beats = 256.0 / 48_000.0 * 2.0;
let mut sent = Vec::new();
for n in 0..200u64 {
    let block = Block { frames: 256, playing: true, start_beats: n as f64 * block_beats, end_beats: (n + 1) as f64 * block_beats };
    processor.process(&block, &mut |event: MidiEvent| sent.push((n * 256 + u64::from(event.frame), event.bytes().to_vec())));
}

// Beat 1 is frame 24,000 and beat 1.5 is frame 36,000. Neither is a block boundary.
assert_eq!(sent, [(24_000, vec![0x90, FIRST_NOTE, VELOCITY]), (36_000, vec![0x80, FIRST_NOTE, 0])]);
```

No device, no thread and no sleep: the test calls `process` by hand and compares frames. Any closure is a MIDI output, so collecting what was sent is one line.

## A value, not a command: the triple buffer

There are two ways across to the audio thread, and picking the wrong one is the usual mistake:

| What crosses | Example | Use | Because |
|---|---|---|---|
| **A command**: do this once, in order | play, seek, cut here | a queue (`rtrb`) | each one matters, and so does their order |
| **A value**: this is how things are now | the schedule, a tempo map, a mix | a triple buffer, or an atomic | only the latest matters |

The schedule is a value. If the document changes ten times during one block (a hundred people are editing), the audio thread wants the tenth and none of the others. A queue would make it work through all ten, and would fill up if the audio thread stalled.

A [triple buffer](https://docs.rs/triple_buffer) is three copies of the value that the two sides pass around by swapping. The writer fills the one it holds and publishes it. The reader swaps to the newest whenever it looks. Nobody waits, nothing is copied, and the lists themselves are only ever grown or freed by the writer.

```rust,ignore
// examples/daw-lite/crates/clip-player/src/lib.rs

// The control side. Allocation is fine here.
pub fn follow(&self, timeline: &Timeline) {
    let mut schedule = self.schedule.lock().expect("schedule lock");
    let voices = schedule.input_buffer_mut();
    voices.clear();
    voices.extend(timeline.clips().iter().map(Voice::from));
    voices.sort_by_key(|voice| voice.id); // the processor looks clips up by id
    schedule.publish();
}

// The audio thread.
pub fn process(&mut self, block: &Block, out: &mut impl MidiOut) {
    let voices: &[Voice] = self.schedule.read(); // the newest schedule: a swap, not a copy
    // ...
}
```

`follow` can't fail and never waits for the audio thread. That's worth more than it sounds: the code that calls it has no error to handle and no "busy" case to think about.

The lock in `follow` is between control-side callers only. The audio thread never takes it.

## Where it's called

One line, where the engine takes in a change to the document:

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
Some(frame @ Frame::Doc(_)) => {
    let mut session = self.session.lock().expect("session");
    session.receive([frame]);
    let timeline = session.timeline();
    self.clips.follow(&timeline);
    // ...
}
```

It doesn't matter who made the change or how it arrived. The engine is one more participant holding a copy of the document, and its audio thread plays whatever that copy says.

And three lines to put the processor on the audio thread, after the transport it follows:

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
fn process(&mut self, frames: u32) {
    let block = self.transport.process(frames);
    self.clock.process(&block, &mut self.midi);
    self.clips.process(&block, &mut self.midi);
}
```

## What changes mid-note

The schedule can be replaced while notes are sounding, so the processor keeps its own short list of what's sounding (a fixed array, no allocation) and compares it with the new schedule each block:

| The document changed, and the sounding clip… | The processor |
|---|---|
| is still under the playhead | carries on. An edit somewhere else doesn't retrigger it |
| was removed, or moved away | sends note off at the start of the block |
| moved to another track | sends note off, then note on for the new track |
| (a new clip was dropped under the playhead) | sends note on at the start of the block |

Stopping the transport silences everything, and a seek does the same and then starts whatever is under the new position. All of these are tests in `crates/clip-player/tests/player.rs`.

## Proving it

Three claims, each with a test anyone can rerun (`cargo test -p clip-player`, 1.6 s):

- **Sample-exact.** `a_clip_plays_from_its_first_frame_to_its_last` compares frames, as above.
- **Follows the document while playing.** `it_follows_the_document_while_playing` changes the timeline between blocks and checks every message.
- **Never touches the allocator, even while the document is changing.** A second thread publishes timelines of 0 to 199 clips as fast as it can, while the test thread runs 20,000 blocks. The allocator counts calls on the processing thread, allocations *and* frees:

```rust,ignore
// examples/daw-lite/crates/clip-player/tests/no_alloc.rs
let before = ALLOCATOR_CALLS.with(Cell::get);
for n in 0..20_000u64 {
    let start = (n as f64 * block_beats) % 64.0;
    processor.process(&Block { frames: 256, playing: true, start_beats: start, end_beats: start + block_beats }, &mut out);
}
let calls = ALLOCATOR_CALLS.with(Cell::get) - before;
assert_eq!(calls, 0, "the audio thread allocated or freed");
```

## Measuring it while it runs

A test proves what the code does on the day it's written. The running engine also measures itself: every block is timed against its budget (256 frames at 48 kHz must finish in 5.3 ms), and the numbers are recorded into atomics, which is all a real-time thread is allowed to do.

```rust
// How the audio thread records, and how anything else reads.
let (recorder, reader) = rt_stats::block_stats();

// On the audio thread, once per block: a few atomic adds.
recorder.record(3_000, 5_333_333);      // took 3 µs, budget 5.3 ms
recorder.record(9_000_000, 5_333_333);  // took 9 ms: over budget, an audible glitch

// Anywhere else, at any pace.
let stats = reader.snapshot();
assert_eq!((stats.blocks, stats.over_budget), (2, 1));
assert_eq!(stats.max_micros, 9_000.0);
```

The engine serves those numbers at `GET /stats`, and the command line prints them. From the engine running on this machine, playing three clips with a desktop app and browsers connected:

```text
$ just stats
audio blocks   22390 processed, 0 over budget
block time     mean 3.6 µs, half under 4 µs, 99% under 16 µs, longest 559 µs
clips sounding 0
midi messages  1544
```

So the transport, the MIDI clock and the clip player together use about a thousandth of the budget. "Over budget" is the number to watch: each one is a glitch someone would hear. [Observability](/observability/) covers turning these into metrics.

## What the UI shows

Clips light up while they sound. The UI doesn't ask the engine which ones: it evaluates the same rule (is the playhead inside the clip?) on the transport model it already has. That's [Derived state](/state/kinds/). Sending "clip 7 is sounding" over the network would be slower, and a second source of truth.

## Rules

- **The audio thread never reads the document.** A controller follows the document and publishes what the processor needs.
- **Commands cross in a queue; values cross in a triple buffer or an atomic.** Ask which one it is before writing the pair.
- **Publishing can't fail and doesn't wait.** If the control side needs a "busy" case, the wrong mechanism is in use.
- **Memory is allocated and freed on the control side.** The test counts frees as well as allocations.
- **Mid-note changes are part of the design**, and each case has a test.
- **Each claim has a test, and the running engine has a number.**
