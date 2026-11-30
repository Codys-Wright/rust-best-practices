+++
title = "Adding a Feature, Start to Finish"
weight = 3
+++

This page is the whole guide in one walk: what you write to add something to an app built this way, in which crate, and what you never have to touch. Every example is from `examples/daw-lite`, a small collaborative timeline with a real-time engine, a browser UI, a desktop app and a command line.

The goal of the layout is that a change has **one obvious place**, the compiler tells you every other place it affects, and nothing else rebuilds.

## What you touch, by what you want

| You want | You write | In | You don't touch |
|---|---|---|---|
| Something new people can do to the document (split a clip) | a variant, one arm of the rule, one arm that writes it | `timeline`, `timeline-doc` | the session, the engine, the browser app, the desktop app, the network |
| Something new the engine can do (set the tempo) | a variant and one arm of the rule | `transport` | the command line and MCP (they list actions from the schema), the engine's routes |
| Something new people see of each other (a marquee) | a field on `Presence`, and how it's drawn | `session`, `ui` | the engine, the network |
| A new pointer tool | a variant of `Tool`, a shape, a line of CSS | `session`, `ui` | everything else |
| Something new on the audio thread (play the clips) | a Controller/Processor pair | a new crate, three lines in `assembly`, one in the engine | the UI, the document, the network |
| A new device to run on | a `Platform`: a clock, a frame timer, a connection | a new app crate (the desktop app is 98 lines) | the screen itself |
| A new way to connect | something with a `send` and an `incoming` | a new carrier crate | the session, the UI |
| A new measurement | an atomic in the pair, read where it's wanted | the pair's crate | the audio thread's rules |

## A worked example: a new action

Say clips need resizing. Start in the contract crate, with the name of the thing:

```rust,ignore
// crates/timeline/src/lib.rs
pub enum TimelineAction {
    AddClip { clip: Clip },
    MoveClip { id: ClipId, track: u32, start_beats: f64 },
    RemoveClip { id: ClipId },
    /// Change how long a clip is.
    ResizeClip { id: ClipId, length_beats: f64 },
}
```

That's the only step you have to remember. The compiler lists the rest:

```text
error[E0004]: non-exhaustive patterns: `TimelineAction::ResizeClip { .. }` not covered
   --> crates/timeline/src/lib.rs:96:15
    |
 96 |         match action {
    |               ^^^^^^ pattern `TimelineAction::ResizeClip { .. }` not covered
```

**1. The rule** (`Timeline::apply`, in the contract). What the action does, and when it's refused. It's a pure function of plain values, so its test needs nothing: no document, no network, no engine.

```rust
use timeline::{Clip, ClipId, Timeline, TimelineAction, TimelineError};

let timeline = Timeline::from_clips([Clip { id: ClipId(1), track: 0, start_beats: 0.0, length_beats: 8.0 }]);

// What an action does.
let after = timeline.apply(TimelineAction::SplitClip { id: ClipId(1), at_beats: 3.0, new_id: ClipId(2) }).unwrap();
assert_eq!(after.clips().len(), 2);

// When it's refused, and why.
let refused = timeline.apply(TimelineAction::SplitClip { id: ClipId(1), at_beats: 9.0, new_id: ClipId(2) });
assert_eq!(refused, Err(TimelineError::NotInsideClip));
```

**2. How it's stored** (`TimelineDoc::write`, in `timeline-doc`). Fix the first error and the compiler reports the same one here: one more arm, which writes the fields the action changes into the shared document. The rule isn't repeated. `execute` already runs `apply` before it writes anything.

**3. The gesture** (`ui`). A handler builds the action and runs it:

```rust,ignore
// apps/ui/src/lib.rs
run(&[TimelineAction::SplitClip { id: clip.id, at_beats: (beats * 4.0).round() / 4.0, new_id: id }]);
```

That's all three steps. What you got without writing it:

- It applies on your own screen in the same frame, and works offline.
- Everyone else in the session gets it, in a browser or the desktop app, over a WebSocket or gossip.
- It's one undo step for the person who did it, and only for them.
- If two people do conflicting things at once, every copy ends up the same.
- The engine's audio thread plays the result, from the next block.
- A refused action comes back as a typed error, with a sentence a person can read.

None of those are in the feature's code. They come from where the code is: see [Actions](/actions/), [Local-first Documents](/collaboration/documents/), [Undo](/state/undo/) and [Playing the Shared Document](/real-time/following-the-document/).

## What the loop costs

Measured on this repository (a warm build, `examples/daw-lite`, 19 crates). After editing one file, rebuilding the engine:

| You edited | Crates rebuilt | Time |
|---|---|---|
| `clip-player` (an implementation) | 3 | 0.8 s |
| `session` | 2 | 0.5 s |
| `timeline` (a contract) | 6 | 0.7 s |
| `transport` (a contract) | 8 | 1.0 s |
| `gossip-link` (the network carrier) | 2 | 0.4 s |

```sh
touch crates/clip-player/src/lib.rs && cargo build -p server   # and so on
```

Every test in the workspace (43 of them, including 100 simulated people editing over a network that loses a fifth of its messages) runs in 5.5 seconds: `just test`. One crate's tests run in under 2.

Those numbers are small because of the layout, not because the example is. An implementation is depended on by the assembly crate and nothing else, so editing one rebuilds itself, the assembly and the app. [Builds, kache and CI](/getting-started/builds/) has the measurements at 89 crates.

## The commands

One file lists them all (`examples/daw-lite/justfile`):

```text
just test       every test
just check      lints for native and the browser, and the crate layout rules
just engine     build the browser UI and run the engine at http://localhost:8191
just desktop    open the desktop app; it joins the engine's session
just stats      how long audio blocks take, what's sounding
just actions    every action the engine accepts
just do seek beats=8
```

## Where a mistake gets caught

| Mistake | Caught by |
|---|---|
| A new action with no rule, or not stored | the compiler (`match` is exhaustive) |
| A contract that depends on an implementation, or an app that skips the assembly | `cargo xtask layout` |
| A rule that's wrong | the contract's own tests, with plain values |
| Two devices disagreeing after a merge | the convergence tests in `timeline-doc` |
| Allocating on the audio thread | a test that counts allocator calls on that thread |
| A note on the wrong frame | a test that calls `process` by hand and compares frames |
| A slow block | `just stats`: the count of blocks over budget |
| A screen that stopped updating | the panic banner (see [Showing Errors in the UI](/error-management/showing-errors-in-the-ui/)) |

## What's still awkward

Honest gaps, so nobody assumes they're solved:

- **A new `TransportAction` isn't checked against the command line's list.** The list comes from the schema, and a variant the schema describes in an unusual shape would be skipped silently. A test that counts both would close it.
- **Document fields are named twice**, once when written and once when read (`"start"`, `"length"`). A typo there is found by the convergence tests, not the compiler.
- **Presence is one JSON value per person.** Fine at this size. At a hundred people it should send only the fields that changed.
- **The engine holds the timeline in memory.** Restart it and browsers must reload; nothing is saved to disk yet.

## Rules

- **Start in the contract crate**: name the action, then follow the compiler.
- **A rule is written once**, as a pure function, and everything else calls it.
- **A feature has no network code, no undo code and no sync code.** If you're writing some, it's in the wrong place.
- **Measure the loop.** If editing an implementation rebuilds more than itself, the assembly and the app, something depends on the wrong crate.
- **Every command is in the `justfile`.**
