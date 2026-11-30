+++
title = "One Session, Every Device"
weight = 4
+++

A session is the same on every device that joins it: a browser tab, a desktop app, the engine. Each holds the same three things, and only two things differ between them. This page is how that's arranged in daw-lite, which runs as browser tabs and a desktop app in one session today.

## What everyone holds

The `session` crate is what every participant has, whatever it runs on:

| | Kind of state | What it is |
|---|---|---|
| The timeline | [Document](/state/kinds/) | a copy of the shared document |
| Everyone's pointers, selections, drags | [Presence](/state/kinds/) | one value per person, never saved |
| Frames | | the messages participants exchange, as bytes |

Nothing in it touches a network. Two sessions are connected by handing one's frames to the other, which is what the tests do:

```rust
use session::{Cursor, Frame, Point, Presence, Tool};
use timeline::{Clip, ClipId, TimelineAction};

// A session holds "a shared timeline". The assembly picks the real one (a Loro document).
let (mut cody, mut sam) = (session_assembly::session(1), session_assembly::session(2));

// An action applies to Cody's own copy at once, and returns a frame for everyone else.
let clip = Clip { id: ClipId(7), track: 0, start_beats: 4.0, length_beats: 4.0 };
let frame = cody.execute(TimelineAction::AddClip { clip }).unwrap();

// A frame is bytes. How they travel is somebody else's job.
let bytes: Vec<u8> = frame.encode();
sam.receive(Frame::decode(&bytes));
assert_eq!(sam.timeline(), cody.timeline());

// Presence goes the same way. Cody's own presence is his to keep; the
// session turns it into a frame.
let mut me = Presence::new(1, "Cody");
me.cursor = Some(Cursor::Tracks { at: Point { row: 1.5, beats: 6.0 }, tool: Tool::Razor });
sam.receive([cody.presence_frame(&me)]);
let (_, seen) = &sam.others()[0];
assert_eq!((seen.name.as_str(), seen.tool()), ("Cody", Some(Tool::Razor)));

// Someone who joins late says what they have, and gets what they lack.
let mut lee = session_assembly::session(3);
let answer = cody.receive([lee.version()]);
lee.receive(answer);
assert_eq!(lee.timeline(), cody.timeline());
```

## The frames

| Frame | Carries | If one is lost |
|---|---|---|
| `Doc` | changes to the document | it's found and sent again (see `Version`) |
| `Presence` | one person's presence | nothing: the next one replaces it |
| `Version` | "here is what I have" | the next one, two seconds later, does the job |
| `Transport` | the engine's transport, when it changes | the engine repeats it to anyone who sends a `Version` |
| `Action` | "engine, run this transport action" | the person presses the button again |
| `Refused` | the engine's reason for refusing, as the error itself | |
| `Perf` | one screen's frame rates, for the engine to report | the next one, a second later |

The encoding is derived (MessagePack, through `serde`), so adding a kind of message is adding a variant. Every `match` on a frame names every variant, with no catch-all arm, so the compiler lists each place that has to decide what the new one means.

`Version` is the repair. Every participant sends it every two seconds. Whoever has something the sender lacks answers with it. So a lost message, a participant who was offline for an hour and a newcomer with nothing are all the same case, and none needs special code.

## What differs: the carrier

A *carrier* moves bytes between participants. To the session it's two channels: bytes out, bytes in.

| Carrier | Used by | Crate |
|---|---|---|
| A WebSocket to the engine | browser tabs | `web`, and the engine's `/link` route |
| iroh-gossip, peer to peer | desktop apps, the engine | `gossip-link` |
| A `Vec` | tests | none |

The gossip carrier is 151 lines, most of them comments:

```rust,ignore
use gossip_link::{Reach, join};

// The first peer starts the session. Its invite holds its id and addresses.
let first = join("my-session", &[], Reach::Internet).await?;
// Everyone else joins with an invite from anyone already in.
let second = join("my-session", &[first.invite.clone()], Reach::Internet).await?;

second.send.unbounded_send(frame.encode()).ok();
```

`Reach::Internet` uses iroh's public relay and lookup servers to find peers on other networks. `Reach::Local` contacts no outside server and connects only to the addresses in the invite: the same machine, the local network, a VPN. The carrier's own test uses it, so two peers join and exchange messages in 0.04 s with no network.

**The engine is in both.** Browsers can't join gossip directly, so the engine holds the WebSocket for every tab and is also a gossip peer, and passes frames each way. A desktop app's pointer reaches a browser tab through it, and a browser's edit reaches the desktop app.

One thing about gossip that cost an hour: it drops a message whose bytes it has seen in the last minute or so, to stop loops. Our messages often repeat ("here is what I have", twice in a row with nothing changed). The carrier stamps each message with its sender and a count, and removes the stamp on arrival. The session never knows.

## What differs: the platform

The screen is one crate, `ui`, and it runs unchanged in a browser and in a desktop window. What a device has to supply is small enough to be a struct:

```rust,ignore
// examples/daw-lite/apps/ui/src/lib.rs
pub struct Platform {
    /// Different for every participant.
    pub peer: u64,
    pub name: String,
    /// Frames out, to everyone else.
    pub send: UnboundedSender<Vec<u8>>,
    /// Frames in. The screen takes it once.
    pub incoming: Rc<RefCell<Option<UnboundedReceiver<Vec<u8>>>>>,
    /// This machine's clock, in microseconds.
    pub now_micros: fn() -> f64,
    /// Resolves at the next screen refresh.
    pub next_frame: fn() -> Pin<Box<dyn Future<Output = ()>>>,
}
```

| | Browser (`web`, 79 lines) | Desktop (`desktop`, 98 lines) |
|---|---|---|
| Carrier | a WebSocket back to the engine | `gossip_link::join` with the engine's invite |
| Clock | `performance.now()` | `Instant` |
| Next frame | `requestAnimationFrame` | a 60 Hz timer |

A phone app would be a third column. This is the [service pattern](/services/defining-services/) at the size of an app: the screen says what it needs, and each app supplies it.

## Presence, so it's cheap and looks right

```rust,ignore
// examples/daw-lite/apps/session/src/lib.rs
pub struct Presence {
    pub name: String,
    pub hue: u16,
    pub cursor: Option<Cursor>,
    pub selected: Vec<ClipId>,
    /// While they drag their selection.
    pub dragging: Option<Drag>,
    pub marquee: Option<Marquee>,
    pub time_selection: Option<TimeSpan>,
}

/// Where someone's pointer is, which also says how it's drawn. A razor on
/// the ruler can't be written down.
pub enum Cursor {
    /// Over the tracks, holding a tool: Pointer, Razor or Move.
    Tracks { at: Point, tool: Tool },
    /// Over the ruler, where a drag selects time and a click seeks.
    Ruler { beats: f64, down: f64 },
}

pub struct Point {
    /// Rows down from the top of the first track. 1.5 is halfway down the second.
    pub row: f64,
    pub beats: f64,
}
```

Every position has named fields. An earlier version used tuples, and `(f64, f64)` meant rows-then-beats in one place and track-then-beats in another.

Four decisions keep it working:

- **Positions are in the document's units** (rows and beats), never pixels. Everyone's window is a different size.
- **Changing presence and sending it are separate.** The pointer moves a thousand times a second. A gesture changes our presence in a signal, and a loop sends the current value 30 times a second if anything changed.
- **A drag is presence until the drop.** While someone drags clips, others see ghosts drawn from `selected` and `dragging`. The document changes once, on release, as one undo step.
- **Everything of one person's moves together.** Their pointer, marquee and ghosts all glide between updates with the same timing, so a marquee's corner stays under its owner's pointer.

Adding a tool is a variant of `Tool`, a shape, and a line of CSS that shows the shape for that variant.

## The pointer is a pure function

What a press, a drag or a release *means* is the part of a screen that's easiest to get wrong and hardest to test through a browser. So it isn't in the screen. `gesture::step` takes what the pointer just did and changes two things, the gesture in progress and our presence, and returns what should now happen:

```rust,ignore
// examples/daw-lite/apps/ui/src/gesture.rs
pub fn step(gesture: &mut Option<Gesture>, me: &mut Presence, timeline: &Timeline, length_beats: f64, input: Input, mut new_id: impl FnMut() -> ClipId) -> Outcome {
// ...

pub struct Outcome {
    /// Run these on the timeline, as one step.
    pub actions: Vec<TimelineAction>,
    /// Ask the engine to move the playhead here.
    pub seek_beats: Option<f64>,
}
```

The screen's handlers are one line each (`onmousemove: move |e| handle(Input::Move { at: point(&e), razor: razor_held(&e) })`), and every gesture is a test with plain values, run in milliseconds with no browser:

```rust,ignore
#[test]
fn dragging_a_selection_moves_every_selected_clip_in_one_step() {
    let mut hand = Hand::on([clip(1, 0, 0.0), clip(2, 1, 8.0), clip(3, 3, 20.0)]);
    hand.does(Input::Press { at: at(0.5, 1.0), razor: false, shift: false });
    hand.does(Input::Release);
    hand.does(Input::Press { at: at(1.5, 9.0), razor: false, shift: true }); // Shift adds clip 2

    // Drag two tracks down and four beats along. Nothing happens to the document yet.
    assert_eq!(hand.does(Input::Move { at: at(3.5, 13.0), razor: false }), Outcome::default());
    assert_eq!(hand.me.dragging, Some(Drag { tracks: 2, beats: 4.0 }));

    // The drop: both clips move, as one step. Clip 3 wasn't selected.
    let dropped = hand.does(Input::Release);
    assert_eq!(dropped.actions, [
        TimelineAction::MoveClip { id: ClipId(1), track: 2, start_beats: 4.0 },
        TimelineAction::MoveClip { id: ClipId(2), track: 3, start_beats: 12.0 },
    ]);
}
```

## What re-renders

The session is not reactive state. If it were one signal, every incoming message and every mouse move would re-render the whole screen, and for a while it did: 91 times a second while the pointer moved (see [Measuring a Screen](/observability/screens/)).

What the screen *draws* from the session is reactive, in pieces that change only when their value does:

| Signal | Changes when | Who re-renders |
|---|---|---|
| the clips | the document changes | the tracks |
| everyone else's presence | someone else moves or selects | their pointers, marquees and ghosts |
| our own presence | we move, select or drag | our razor line; the rest of the screen only through a memo of what it draws (selection, marquee, drag), which a moving pointer doesn't change |

After anything that touches the session, one function compares and updates:

```rust,ignore
// examples/daw-lite/apps/ui/src/lib.rs
let mut redraw = move || {
    let (now_timeline, now_others) = {
        let session = session.read();
        (session.timeline(), session.others())
    };
    if clips.peek().as_slice() != now_timeline.clips() {
        clips.set(now_timeline.clips().to_vec());
        timeline.set(now_timeline);
    }
    if *others.peek() != now_others {
        others.set(now_others);
    }
};
```

## Three things Dioxus taught us

Each of these was a bug in daw-lite, found by a person, then fixed and written down here.

- **State every style property in every state.** Dioxus doesn't clear a property that drops out of a `style` string. An element hidden with `display: none` stayed hidden for good once its style became `left: 40%; top: 12px`. Write `display: block; left: 40%; top: 12px`.
- **Don't create and remove keyed elements conditionally inside a loop.** Rendering "this person's marquee, if they have one" per person crashed the renderer under fast changes, and the screen froze while still looking alive. Give each person one stable component that's always there, and hide what isn't in use.
- **Catch panics and say so.** A screen that has stopped updating looks exactly like a screen where nothing is happening. The browser app sets a panic hook that puts a banner across the page with a reload link.

## What's built, and what isn't

Built and checked: browser tabs and a desktop app in one session, editing one timeline, seeing each other's pointers, tools, selections, marquees, drags and time selections, with the engine playing the result. The desktop app's traffic goes over iroh-gossip.

Not yet:

- **Reconnecting.** If the engine restarts, a browser tab has to be reloaded.
- **Saving.** The engine keeps the timeline in memory.
- **Repair is a broadcast.** Every participant's `Version` goes to everyone. At a hundred people it should go to one neighbour at a time (see [A Hundred People in One Session](/collaboration/scaling/)).
- **Measured latency.** Nothing here has been timed across a real network.
- **A refusal over gossip** isn't shown to the desktop app that asked, because gossip would show it to everyone. The app already disables what the engine would refuse.

## Rules

- **Everything a participant holds is in one crate that touches no network.** Tests connect two of them with a `Vec`.
- **A frame is bytes.** A carrier moves bytes and knows nothing else.
- **Lost messages, late joiners and offline devices are one case**: say what you have, get what you lack.
- **The screen is one crate.** A device supplies a clock, a frame timer and a carrier.
- **Presence is in the document's units, sent at a steady rate, and never saved.**
- **Write down what a framework taught you**, next to the code that learned it.
