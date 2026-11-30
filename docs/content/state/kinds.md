+++
title = "Kinds of State"
weight = 1
+++

These are the words we use. Each names a kind of state with its own rules.

## The kinds

**Document.** What the work *is*: the thing you'd expect to still be there tomorrow, and that a collaborator would expect to see. It's saved, shared with everyone, merged when people edit at once, and it's the only kind undo applies to. *Clips and where they sit, tracks, the tempo map, fader values, markers, a setlist's songs.*

**Presence.** What each person is doing right now. One value per person, sent live to the others, never saved, and gone when they leave. *A cursor, a selection, a clip while it's being dragged, each person's own playhead.*

**Room.** What the group is doing right now: one live value that everyone shares, never saved. *A shared transport (everyone hears the same playhead), who's leading, who everyone is following.*

**Device.** What belongs to one machine. Saved on that machine, never sent anywhere. *Which audio interface, the buffer size, MIDI port names, window layout, where the cache lives.*

**View.** What belongs to one window or one component, and dies with it. *Scroll position, zoom, which panel is open, what's hovered, text typed into a form that hasn't been submitted.*

**Derived.** Anything computed from other state. Never stored as a source of truth, never synced: every device computes it again. It can be cached, because it can always be rebuilt. *The playhead's position (from the transport model), waveform peaks, a setlist's running time, whether a button is enabled, a search index.*

**Measurement.** A reading taken from the real-time side, where only the latest value matters. Not saved, and each reader takes it at its own rate. *Meters, a spectrum, CPU load.*

**Processor state.** Private to a real-time thread, and never read from outside it. *A filter's memory, playing voices, a value mid-glide.*

## At a glance

| Kind | Saved | Who sees it | Undo | Lives in | Changes through |
|---|---|---|---|---|---|
| Document | yes | everyone | yes | a CRDT document (Loro) | actions |
| Presence | no | everyone, live | no | a presence store | direct, at frame rate |
| Room | no | everyone, live | no | a presence store, one shared key | actions |
| Device | on that machine | nobody else | no | a settings file | actions (local) |
| View | no | that window | no | UI signals | the component itself |
| Derived | no (cache at most) | computed where needed | no | a pure function | never directly |
| Measurement | no | whoever reads it | no | atomics, a triple buffer | the processor |
| Processor state | no | nobody | no | the processor's own fields | the processor |

## Which kind is it?

Ask in order, and stop at the first yes:

1. **Can it be computed from other state?** Derived. Don't store it.
2. **Is it private to a real-time loop?** Processor state. Does that loop report it outward? Measurement.
3. **Should a collaborator see it tomorrow?** Document.
4. **Should a collaborator see it right now, but not tomorrow?** Presence if each person has their own, Room if there's one for everybody.
5. **Should it survive a restart on this machine?** Device.
6. **Otherwise** it's View.

## In code

Each kind gets its own types, so a function's signature says which kind it touches. Derived state is a function, not a field:

```rust
/// Document: saved, shared, merged, undoable.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub id: u64,
    pub track: u64,
    pub start_beats: f64,
    pub length_beats: f64,
}

/// Presence: one per person, live, never saved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Presence {
    pub cursor_beats: Option<f64>,
    pub selection: Vec<u64>,
    /// A clip being dragged, and where it is right now. Not in the document until it's dropped.
    pub dragging: Option<(u64, f64)>,
}

/// Device: this machine only.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceSettings {
    pub audio_interface: String,
    pub block_frames: u32,
}

/// Derived: computed, never stored.
pub fn song_length(clips: &[Clip]) -> f64 {
    clips.iter().map(|c| c.start_beats + c.length_beats).fold(0.0, f64::max)
}

# fn main() {
let clips = [
    Clip { id: 1, track: 1, start_beats: 0.0, length_beats: 16.0 },
    Clip { id: 2, track: 2, start_beats: 8.0, length_beats: 24.0 },
];
assert_eq!(song_length(&clips), 32.0);
# let _ = (Presence::default(), DeviceSettings { audio_interface: "Scarlett".into(), block_frames: 256 });
# }
```

## One direction

Document state flows one way. Nothing downstream writes back:

```text
actions ──▶ document ──┬──▶ UI (and everything derived from it)
                       ├──▶ this machine's engine ──▶ audio
                       └──▶ other people's devices (the same picture, there)
```

The UI doesn't keep its own copy of the clips. The engine doesn't decide where a clip is. Each reads the document and follows it.

## The usual mistakes

| Mistake | What goes wrong | The kind it should be |
|---|---|---|
| The playhead in the document | thousands of saved edits a minute, and merges of something nobody "edited" | Derived, from a transport model |
| A selection or a cursor in the document | your selection is saved, shows up in undo, and conflicts with mine | Presence |
| A fader's value only inside the engine | collaborators can't see it, it isn't saved, undo can't reach it | Document (the engine follows) |
| Which audio interface, in the project file | the project opens broken on every other machine | Device |
| A total or a count stored next to the data | the two drift apart | Derived |
| The UI keeping its own copy of document state | two versions of the truth, and the UI's one is stale | read the Document |
| Every position of a drag written to the document | history fills with noise, and undo steps back one pixel at a time | Presence while dragging, one Document change on drop |
| A meter pushed through the document or an event stream | floods everything, for a value only worth reading once per frame | Measurement |

## daw-lite today

daw-lite has one machine and no document yet, and its `TransportState` mixes kinds: `bpm` and `length_beats` are Document, while `playing` and the anchor are Room (or just local) state. That's fine for one machine. When clips and collaboration arrive, the tempo moves into the document, and what's left of the transport becomes Room state.

## Rules

- **Every piece of state has exactly one kind and one owner.** If you can't name the kind, find out before writing the code.
- **Only the Document is saved, merged and undone.**
- **Anything that can be computed is Derived**, a pure function in the contract crate, shared by every device.
- **The engine and the UI follow the Document.** Neither writes back to it except through an action.
- **Presence, Room and Measurement state never enter the Document**, however convenient it would be.
- **Device state never leaves the device.**
