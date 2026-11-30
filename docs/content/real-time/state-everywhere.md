+++
title = "Getting State Everywhere"
weight = 2
+++

The transport's state has to reach a lot of places, each as early as physically possible:

- the **UI**, drawing a playhead on every screen refresh;
- **OSC**, for another application following along;
- **MIDI**, for hardware that needs clock, sample-accurately;
- later: a control surface, timecode, a second machine.

And none of them should poll. When the state changes, everyone who cares is told. Three ideas make that work.

## 1. Publish the model, not the playhead

A playhead moves all the time. If you send its position, every message is out of date by the time it arrives, and you send thousands of them.

So don't send positions. Send the **model** that positions come from, and only when it changes:

```rust
use transport::{TransportAction, TransportState};

# fn main() {
const SECOND: u64 = 1_000_000; // the engine's clock is in microseconds

// Play is pressed at time 0, at 120 bpm.
let state = TransportState::new(120.0, 64.0).apply(TransportAction::Play, 0).unwrap();

// From then on, anyone can work out the position at any moment:
assert_eq!(state.position_at(SECOND / 2), 1.0);
assert_eq!(state.position_at(SECOND), 2.0);
assert_eq!(state.position_at(90 * SECOND), 64.0); // it stops at the end
# }
```

`TransportState` is five numbers: playing or not, a position, the moment it was at that position, the tempo and the length. Play, stop, seek and a tempo change each produce one new state. Between changes there's nothing to send: the UI asks the model where the playhead is at *this* frame, and the answer is exact.

This is why nothing here streams or polls a position.

## 2. One pump, then everything is pushed

A new state is born on the audio thread, which can't wake other threads the usual way: a channel or a mutex can block. So the state leaves in two steps.

```text
audio thread                       control side
────────────                       ────────────
processor ──▶ latest-value slot ──▶ pump ──▶ watch channel ──▶ UI stream
  (a triple buffer: never blocks,    (one small thread)      ├─▶ OSC sender
   never full)
                                                             └─▶ anything else
```

- **A triple buffer** is the slot. The state is a value, and only the latest one matters, so the processor writes it into a slot that can't fill up: a state change can't be lost, however slow the reader is. (A queue is for commands, where each one counts. See [Playing the Shared Document](/real-time/following-the-document/).) The slot does *not* notify anyone: something has to look at it.
- **The pump** is the one thing that looks. It sleeps until the processor unparks it (a wake-up that never blocks, sent only when something changed), then moves the latest state into a `watch` channel.
- **`tokio::sync::watch`** holds the latest state and wakes every subscriber when it changes. This is where "reactive" comes from.

```rust,ignore
// architect/crates/architect/src/rt.rs: the pump inside `rt::state`
loop {
    if output.updated() {
        publish.send_replace(*output.read());
    }
    // Nobody left to tell, or nothing more to say.
    if publish.is_closed() || writer_alive.strong_count() == 0 {
        // ...
        break;
    }
    thread::park_timeout(Duration::from_millis(250));
}
```

You don't write any of this. A field marked `#[state]` in an [`#[architect::processor]`](/real-time/controller-processor/#declare-how-each-field-crosses) struct gets the slot, the pump and the channel: the processor calls `self.state.set(next)` (and `state()` reads back what it set), and the controller has `state()`, `subscribe_state()`, and `wait_for_state(value, within)` for a test that drives the processor by hand.

A subscriber never polls. It waits, and is woken:

```rust
use transport::{TransportAction, TransportState};

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let (controller, mut processor) = transport_engine::transport(TransportState::new(120.0, 64.0), 48_000);
let mut state = controller.subscribe();

# controller.execute(TransportAction::Play).unwrap();
# processor.process(256);
state.changed().await.unwrap();           // asleep until the transport changes
let now_playing = state.borrow().playing;
# assert!(now_playing);
# }
```

## 3. Three kinds of state, three ways out

| Kind | Examples | How it leaves | Who decides the rate |
|---|---|---|---|
| **A model**: changes now and then, readable at any time | transport, tempo map, loop region | pushed on change (`watch`) | the source |
| **Measurements**: always changing, only the latest matters | meters, a spectrum, CPU load | atomics or a triple buffer, read when wanted | each reader: the UI per frame, a fader at its own rate |
| **Sample-accurate output** | MIDI clock, timecode, a click | never leaves: made *on* the audio thread | the audio clock |

Reading a meter once per frame isn't polling to be avoided. A meter has no "changes" to be told about, so each reader takes the latest value at its own rate.

The third row is the important one: **anything that must be sample-accurate is a processor on the audio thread.** Every hop to another thread adds jitter.

## Destination: a Dioxus timeline

The UI is a separate process (here, a browser). The engine pushes each new state down one HTTP stream (server-sent events), with its clock reading, so the UI can line its own clock up:

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
async fn state(State(transport): State<TransportRef>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let updates = transport.states().map(move |state| {
        Ok(Event::default().json_data(Update { state, now: transport.now() }).expect("an update is plain numbers, which always encode as JSON"))
    });
    Sse::new(updates).keep_alive(KeepAlive::default())
}
```

In the UI, one hook mirrors the engine. Its signal changes only when the engine pushes, a few times a minute:

```rust,ignore
// examples/daw-lite/apps/ui/src/main.rs
/// The engine's transport as this page knows it: the latest state, and how
/// far the engine's clock is ahead of ours.
#[derive(Clone, Copy, PartialEq)]
struct Mirror {
    state: TransportState,
    clock_offset: f64,
}

fn use_transport() -> Signal<Option<Mirror>> {
    let mut mirror = use_signal(|| None);
    use_future(move || async move {
        let Ok(mut source) = EventSource::new("/state") else { return };
        let Ok(mut updates) = source.subscribe("message") else { return };
        while let Some(Ok((_, message))) = updates.next().await {
            let update = message.data().as_string().and_then(|json| serde_json::from_str::<Update>(&json).ok());
            if let Some(Update { state, now }) = update {
                mirror.set(Some(Mirror { state, clock_offset: now as f64 - local_micros() }));
            }
        }
    });
    mirror
}
```

The timeline is the only component that re-renders each frame, and all it does is evaluate the model at the engine's current time:

```rust,ignore
#[component]
fn Timeline(mirror: Mirror, on_seek: EventHandler<f64>) -> Element {
    let frame = use_frame_clock(); // our clock, read once per screen refresh
    let state = mirror.state;
    let beats = state.position_at((frame() + mirror.clock_offset) as Micros);
    // …
    rsx! {
        div { class: "timeline",
            // …
            div { class: "playhead", style: "left: {beats / state.length_beats * 100.0}%" }
        }
    }
}
```

The playhead is smooth at any refresh rate, with no network traffic while it moves, because `position_at` is the same function the engine uses, compiled into the page.

The clock offset is measured when an update arrives, so it's off by however long that update took to travel (and by up to one audio block, since the engine's clock steps per block). Across machines, measure the offset properly, with several round trips, as NTP does.

## Destination: OSC

Another application wants to follow the transport. The sender is a subscriber: it sleeps until the state changes, then sends one message.

```rust,ignore
// examples/daw-lite/crates/osc-out/src/lib.rs
pub async fn run(mut state: watch::Receiver<TransportState>, target: SocketAddr) -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    loop {
        let now = *state.borrow_and_update();
        if let Err(error) = socket.send_to(&encode(&now), target).await {
            tracing::warn!(%error, %target, "OSC send failed");
        }
        if state.changed().await.is_err() {
            return Ok(());
        }
    }
}
```

The message carries the model, so the receiver can work out positions itself:

```rust
use rosc::{OscPacket, OscType};
use transport::{TransportAction, TransportState};

# fn main() {
let playing = TransportState::new(120.0, 64.0).apply(TransportAction::Play, 5_000).unwrap();
let packet = osc_out::encode(&playing);

# let (_, OscPacket::Message(message)) = rosc::decoder::decode_udp(&packet).unwrap() else { panic!("a message") };
// /transport/state  playing  beats  bpm  at (engine microseconds)
assert_eq!(message.addr, "/transport/state");
assert_eq!(message.args, [OscType::Int(1), OscType::Double(0.0), OscType::Double(120.0), OscType::Long(5_000)]);
# }
```

A receiver that can't do that arithmetic gets positions at whatever rate it wants from a second, timer-driven sender. That sender is still a subscriber of the same `watch`, evaluating `position_at` when its timer fires.

## Destination: MIDI clock

MIDI clock is 24 ticks per beat, and hardware locks its tempo to their spacing, so their timing matters to the sample. That makes it a **processor**, running on the audio thread right after the transport:

```rust
use midi::MidiEvent;
use midi_clock::{MidiClock, START, TICK};
use transport::Block;

# fn main() {
// At 120 bpm and 48 kHz a beat is 24,000 frames, so a tick is every 1,000.
// This block is 2,400 frames: a tenth of a beat.
let block = Block { frames: 2_400, playing: true, start_beats: 0.0, end_beats: 0.1 };

// Any closure that takes a `MidiEvent` is a MIDI output.
let mut sent = Vec::new();
MidiClock::default().process(&block, &mut |event| sent.push(event));

let at = MidiEvent::realtime;
assert_eq!(sent, [at(0, START), at(0, TICK), at(1_000, TICK), at(2_000, TICK)]);
# }
```

Each tick comes with the exact frame it belongs on, worked out from the same `Block` the transport just produced. No other thread is involved, so nothing can make a tick late.

`MidiOut` is a trait the audio thread calls, so an implementation follows the processor rules. daw-lite's (`crates/midi-port`) pushes each message onto a lock-free queue, and a writer thread sends it to a virtual MIDI port. That makes the timing *on the wire* accurate to a block, not a sample. A backend that takes timestamps (PipeWire, JACK, CoreMIDI) is handed `event.frame` and places the message exactly. The clock code is the same either way.

## Run it

```sh
cd examples/daw-lite
dx build --platform web --package ui          # the UI
DAW_UI=<the path dx printed> cargo run -p server   # the engine, on 127.0.0.1:8191

cargo run -p cli -- osc                       # print the OSC it sends (port 9000)
aseqdump -p daw-lite                          # print the MIDI clock (Linux)
cargo run -p cli -- do play                   # or press Play at http://127.0.0.1:8191
```

Press Play in the browser: the playhead moves, the OSC listener prints one line, and the MIDI monitor starts counting clock. Drag the tempo: each of them follows, from the same state change.

## How early each one can be

| Destination | Reacts to a change within | Why not sooner |
|---|---|---|
| MIDI clock, on the audio thread | the same block, on the exact frame | nothing to wait for |
| Subscribers in the engine process (OSC) | one thread wake-up after the block | the audio thread can't run their code |
| The UI | the network trip, then its next screen refresh | a screen draws only so often |
| The playhead between changes | nothing: it's computed, not received | |

An action itself takes effect at the next block boundary: 5.3 ms at most with 256-frame blocks at 48 kHz.

## Rules

- **A moving value is published as its model** (an anchor, a rate, a time), never as a stream of positions.
- **State leaves the audio thread through a latest-value slot and one pump.** Events that must each be seen leave through a lock-free queue. After the pump, it's `watch` for the latest state and `broadcast` for events.
- **Nobody polls a model.** Subscribers wait on `changed()`.
- **Measurements are read at the reader's own rate** from an atomic or a triple buffer.
- **Sample-accurate output is a processor**, on the audio thread, fed by the block the transport produced.
- **Every output is a subscriber or a processor**, built in the assembly crate. Adding one touches nothing else.
