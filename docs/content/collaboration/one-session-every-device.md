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
use session::{Frame, Session, Tool};
use timeline::{Clip, ClipId, TimelineAction};

let (mut cody, mut sam) = (Session::new(1, "Cody"), Session::new(2, "Sam"));

// An action applies to Cody's own copy at once, and returns a frame for everyone else.
let clip = Clip { id: ClipId(7), track: 0, start_beats: 4.0, length_beats: 4.0 };
let frame = cody.execute(TimelineAction::AddClip { clip }).unwrap();

// A frame is bytes. How they travel is somebody else's job.
let bytes: Vec<u8> = frame.encode();
sam.receive(Frame::decode(&bytes));
assert_eq!(sam.timeline(), cody.timeline());

// Presence goes the same way.
let frame = cody.update_presence(|me| {
    me.cursor = Some((1.5, 6.0)); // rows, beats
    me.tool = Tool::Razor;
});
sam.receive(frame);
let (_, seen) = &sam.others()[0];
assert_eq!((seen.name.as_str(), seen.tool), ("Cody", Tool::Razor));

// Someone who joins late says what they have, and gets what they lack.
let mut lee = Session::new(3, "Lee");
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
| `Refused` | the engine's reason for refusing | |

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
    /// Where their pointer is: rows, beats. The ruler above the tracks has negative rows.
    pub cursor: Option<(f64, f64)>,
    /// What their pointer would do here, which is also how it's drawn.
    pub tool: Tool, // Pointer, Razor, Time, Move
    pub selected: Vec<ClipId>,
    /// While they drag their selection: how far it has moved.
    pub dragging: Option<(i32, f64)>,
    pub marquee: Option<((f64, f64), (f64, f64))>,
    pub time_selection: Option<(f64, f64)>,
}
```

Four decisions keep it working:

- **Positions are in the document's units** (rows and beats), never pixels. Everyone's window is a different size.
- **Changing presence and sending it are separate.** The pointer moves a thousand times a second. `change_presence` records the change, and a loop sends the current value 30 times a second if anything changed.
- **A drag is presence until the drop.** While someone drags clips, others see ghosts drawn from `selected` and `dragging`. The document changes once, on release, as one undo step.
- **Everything of one person's moves together.** Their pointer, marquee and ghosts all glide between updates with the same timing, so a marquee's corner stays under its owner's pointer.

Adding a tool is a variant of `Tool`, a shape, and a line of CSS that shows the shape for that variant.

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
