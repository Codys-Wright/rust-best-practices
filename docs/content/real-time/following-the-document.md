+++
title = "Playing the Shared Document"
weight = 3
+++

The timeline is [Document state](/state/kinds/): it lives in a shared document that anyone in the session can change at any moment. The audio thread has to play it, and the audio thread can't read a document. Reading one takes locks and allocates.

So playback is a [Controller/Processor pair](/real-time/controller-processor/) like any other:

- **The controller follows the document.** When the timeline changes, it works out a *schedule* (what to play, in the form the audio thread wants) and publishes it.
- **The processor plays the latest schedule.** Each block, it sends a note on where a clip starts and a note off where one ends, on the exact frame.

This is daw-lite's `clip-player` crate, 145 lines (`wc -l crates/clip-player/src/lib.rs`).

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

In code, that's one attribute. The schedule is a field marked `#[value]`, and [`#[architect::processor]`](/real-time/controller-processor/#declare-how-each-field-crosses) writes the triple buffer round it:

```rust,ignore
// examples/daw-lite/crates/clip-player/src/lib.rs
#[architect::processor(name = "clip player")]
pub struct ClipPlayer {
    #[value]
    #[init(Vec::new())]
    schedule: Vec<Voice>,
    #[measure]
    pub sounding: u32,
    #[init([None; MAX_SOUNDING])]
    voices: [Option<Voice>; MAX_SOUNDING],
}

// The control side. Allocation is fine here.
pub fn follow(&self, timeline: &Timeline) {
    self.set_schedule_with(|voices| {
        voices.clear();
        voices.extend(timeline.clips().iter().map(Voice::from));
        voices.sort_by_key(|voice| voice.id); // the processor looks clips up by id
    });
}

// The audio thread.
pub fn process(&mut self, block: &Block, out: &mut impl MidiOut) {
    let voices: &[Voice] = self.schedule.read(); // the newest schedule: a swap, not a copy
    // ...
}
```

`set_schedule_with` is generated from the field's name. It hands `follow` a buffer to fill and publishes it. The buffer is one of the three taking turns, so it holds an older schedule, not the last one: `follow` clears it and fills it, and the list's memory is reused.

`follow` can't fail and never waits for the audio thread. That's worth more than it sounds: the code that calls it has no error to handle and no "busy" case to think about.

The schedule field is private, so `follow` is the only way to change what plays. The lock inside the generated writer is between control-side callers only. The audio thread never takes it.

## Where it's called

One line, where the engine takes in a change to the document:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
Some(frame @ Frame::Doc(_)) => {
    let timeline = {
        let mut session = self.session();
        session.receive([frame]);
        session.timeline()
    };
    self.deps.playback.follow(&timeline);
    // ...
}
```

It doesn't matter who made the change or how it arrived. The engine is one more participant holding a copy of the document, and its audio thread plays whatever that copy says.

The hub doesn't know it's talking to a clip player. `playback` is a [service](/services/defining-services/) handle (`PlaybackRef`): the contract is two methods, `follow` and `sounding`, in a 36-line crate, and the clip player's controller implements it. That's what lets the hub be tested with no audio thread at all. The test hands it a `FakePlayback` and checks what it was told to follow:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
assert_eq!(rig.playback.calls(), [PlaybackCall::Follow { timeline: timeline.clone() }], "the audio thread is told to play the result");
```

And three edits put the processor on the audio thread, after the transport it follows: a field, a line where the chain is built, and this line in `process`:

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
fn process(&mut self, frames: u32, budget_nanos: u64) {
    let midi = &mut self.midi;
    let block = self.transport.timed(budget_nanos, |transport| transport.process(frames));
    self.clock.timed(budget_nanos, |clock| clock.process(&block, midi));
    self.clips.timed(budget_nanos, |clips| clips.process(&block, midi));
}
```

`timed` runs the block and records how long it took, so the clip player shows up in the engine's meters by name without anything else being written.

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

Three claims, each with a test anyone can rerun (`cargo test -p clip-player`, 0.2 s once built):

- **Sample-exact.** `a_clip_plays_from_its_first_frame_to_its_last` compares frames, as above.
- **Follows the document while playing.** `it_follows_the_document_while_playing` changes the timeline between blocks and checks every message.
- **Never touches the allocator, even while the document is changing.** A second thread publishes timelines of 0 to 199 clips as fast as it can, while the test thread runs 20,000 blocks. The allocator counts calls on the processing thread, allocations *and* frees:

```rust,ignore
// examples/daw-lite/crates/clip-player/tests/no_alloc.rs
architect::rt::count_allocations!();
// ...
let ((), calls) = architect::rt::allocator_calls(|| {
    for n in 0..20_000u64 {
        let start = (n as f64 * block_beats) % 64.0;
        processor.process(&Block { frames: 256, playing: true, start_beats: start, end_beats: start + block_beats }, &mut out);
    }
});
// ...
assert_eq!(calls, 0, "the audio thread allocated or freed");
```

## Measuring it while it runs

A test proves what the code does on the day it's written. The running engine also measures itself: every block is timed against its budget (256 frames at 48 kHz must finish in 5.3 ms), and the numbers are recorded into atomics, which is all a real-time thread is allowed to do.

```rust
use architect::rt;

// A meter: the recorder for the audio thread, the meter for anyone else.
let (meter, recorder) = rt::block_meter("clip player");

// On the audio thread, once per block: a few atomic adds.
recorder.record(3_000, 5_333_333);      // took 3 µs, budget 5.3 ms
recorder.record(9_000_000, 5_333_333);  // took 9 ms: over budget, an audible glitch

// Anywhere else, at any pace.
let stats = meter.stats();
assert_eq!((stats.blocks, stats.over_budget), (2, 1));
assert_eq!(stats.max_micros, 9_000.0);
```

Every generated processor has one of these already; `timed`, above, is what records into it.

The engine serves those numbers at `GET /stats`, and the command line prints them, one row per processor. From the engine running on this machine (`just stats`, 2026-11-30):

```text
                       load     peak       mean  99% under    longest   over  latency
audio thread         0.097%   51.92%     5.2 µs      32 µs    2769 µs      0        0
transport            0.038%   50.27%     2.0 µs      16 µs    2681 µs      0        0
midi clock           0.003%    0.62%     0.2 µs       2 µs      33 µs      0        0
clip player          0.042%   17.56%     2.3 µs      16 µs     936 µs      0        0
wake-up lateness     1.523%  219.50%    81.2 µs    1024 µs   11707 µs     10        0

blocks             15117
```

So the transport, the MIDI clock and the clip player together use about a thousandth of the budget on average, and no block went over. The peaks (half a budget, once) and the ten late wake-ups are the machine being busy with a build while a stand-in audio thread with no real-time priority waited its turn. [Observing a Real-time Thread](/observability/real-time/) reads a table like this one line by line.

## What the UI shows

Clips light up while they sound. The UI doesn't ask the engine which ones: it evaluates the same rule (is the playhead inside the clip?) on the transport model it already has. That's [Derived state](/state/kinds/). Sending "clip 7 is sounding" over the network would be slower, and a second source of truth.

## Rules

- **The audio thread never reads the document.** A controller follows the document and publishes what the processor needs.
- **Commands cross in a queue; values cross in a triple buffer or an atomic.** Ask which one it is before writing the pair.
- **Publishing can't fail and doesn't wait.** If the control side needs a "busy" case, the wrong mechanism is in use.
- **Memory is allocated and freed on the control side.** The test counts frees as well as allocations.
- **Mid-note changes are part of the design**, and each case has a test.
- **Each claim has a test, and the running engine has a number.**
