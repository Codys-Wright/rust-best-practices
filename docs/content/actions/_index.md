+++
title = "Actions"
weight = 210
+++

Everything a person or a program can *do* in an app is an **action**: play, seek, set the tempo, rename a song. The UI, the command line, an AI agent over MCP, a keyboard shortcut and a control surface all do things the same way, by running an action. There's one list of actions and one function that runs them, so two front ends can't behave differently.

The whole system is an enum and a `match`. There's no macro and no registry to keep in step.

## An action is a variant

Each feature has one enum in its contract crate, with a variant for everything that can be done to it:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum TransportAction {
    /// Start playback from the current position.
    Play,
    /// Stop playback and stay at the current position.
    Stop,
    /// Jump to a position, in beats from the start of the song.
    Seek { beats: f64 },
    /// Set the tempo, in beats per minute (20 to 400).
    SetTempo { bpm: f64 },
}
```

That one definition is three things at once:

- **the type** Rust code uses: `TransportAction::Seek { beats: 8.0 }`;
- **the wire format** everything else uses: `{"action": "seek", "beats": 8}`;
- **the documentation**: the doc comments become the descriptions the CLI lists and an agent reads.

```rust
use transport::TransportAction;

# fn main() {
let from_json: TransportAction = serde_json::from_str(r#"{"action": "seek", "beats": 8}"#).unwrap();
assert_eq!(from_json, TransportAction::Seek { beats: 8.0 });

// Anything that isn't an action is refused before it gets anywhere.
assert!(serde_json::from_str::<TransportAction>(r#"{"action": "explode"}"#).is_err());
# }
```

## What an action does is one pure function

In the same crate, one function says what every action does and when it's refused. It takes a state and an action and returns the next state, with no I/O, so it's tested with plain values:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
pub fn apply(&self, action: TransportAction, now: Micros) -> Result<Self, TransportError> {
    let here = self.position_at(now);
    let at = |playing, beats, bpm| Self { playing, anchor_beats: beats, anchor_micros: now, bpm, ..*self };
    match action {
        TransportAction::Play if self.playing => Err(TransportError::AlreadyPlaying),
        // Play at the end starts over.
        TransportAction::Play => Ok(at(true, if here >= self.length_beats { 0.0 } else { here }, self.bpm)),
        TransportAction::Stop if !self.playing => Err(TransportError::NotPlaying),
        TransportAction::Stop => Ok(at(false, here, self.bpm)),
        TransportAction::Seek { beats } if !(0.0..=self.length_beats).contains(&beats) => {
            Err(TransportError::OutOfRange { beats, length: self.length_beats })
        }
        TransportAction::Seek { beats } => Ok(at(self.playing, beats, self.bpm)),
        TransportAction::SetTempo { bpm } if !(MIN_BPM..=MAX_BPM).contains(&bpm) => {
            Err(TransportError::TempoOutOfRange { bpm })
        }
        TransportAction::SetTempo { bpm } => Ok(at(self.playing, here, bpm)),
    }
}
```

```rust
use transport::{TransportAction, TransportError, TransportState};

# fn main() {
let song = TransportState::new(120.0, 64.0);

let playing = song.apply(TransportAction::Play, 0).unwrap();
assert!(playing.playing);

assert_eq!(song.apply(TransportAction::Stop, 0), Err(TransportError::NotPlaying));
assert_eq!(
    song.apply(TransportAction::Seek { beats: 99.0 }, 0),
    Err(TransportError::OutOfRange { beats: 99.0, length: 64.0 })
);
# }
```

**You can't add an action and forget to handle it.** A `match` has to cover every variant, so a new action doesn't compile until `apply` says what it does:

```rust,compile_fail,E0004
pub enum Action {
    Play,
    Stop,
    Loop, // new
}

pub fn apply(playing: bool, action: Action) -> bool {
    match action {
        Action::Play => true,
        Action::Stop => false,
        // error[E0004]: non-exhaustive patterns: `Action::Loop` not covered
    }
}
# fn main() {}
```

## One function runs every action

The engine has exactly one way in. Every front end ends up here:

```rust,ignore
// examples/daw-lite/crates/transport-engine/src/lib.rs
pub fn execute(&self, action: TransportAction) -> Result<(), TransportError> {
    let now = self.now();
    let mut expected = self.expected.lock(); // held across the check and the send
    // The same two steps the processor takes, with the same rules.
    let mut state = *expected;
    if state.ended_at(now) {
        state = state.apply(TransportAction::Stop, now).unwrap_or(state);
    }
    let next = state.apply(action, now)?;
    self.send_actions(action).map_err(|_full| TransportError::Busy)?;
    *expected = next;
    Ok(())
}
```

An action is checked against the state as it will be once everything already sent has been applied (`expected`), not against the state subscribers last saw. Otherwise two Plays sent within one audio block would both pass, and the second caller would be told "done" for something that was then ignored.

Nothing outside the engine calls that function by name. They hold the transport as a [service](/services/defining-services/), and `execute` is a method of it:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
#[architect::service(fake)]
pub trait Transport {
    #[traced(name = "action", record(action))]
    fn execute(&self, action: TransportAction) -> Result<(), TransportError>;
    // ...
}
```

Because it's the only way in, anything it does covers every caller, with no way to bypass it: the check, the `tracing` span (one per action, named `action`, with the action as a field and the error if it's refused: that's the `#[traced]` line, see [Tracing a Service](/services/tracing-a-service/)), and later undo and permissions.

```rust
use transport::{TransportAction, TransportError, TransportState};

# fn main() {
let (controller, _processor) = transport_engine::transport(TransportState::new(120.0, 64.0), 48_000);

assert_eq!(controller.execute(TransportAction::Stop), Err(TransportError::NotPlaying)); // nothing is playing
assert_eq!(controller.execute(TransportAction::Play), Ok(()));
assert_eq!(controller.execute(TransportAction::Play), Err(TransportError::AlreadyPlaying)); // even before the audio thread has run
# }
```

## Every front end sends the same value

None of the front ends contain logic. Each one turns its input into a `TransportAction` and hands it over.

**The engine's HTTP route** is `execute` and nothing else:

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
async fn action(
    State(transport): State<TransportRef>,
    Json(action): Json<TransportAction>,
) -> Result<(), (StatusCode, Json<TransportError>)> {
    transport.execute(action).map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, Json(error)))
}
```

**The UI** builds the action as a typed value, and gets a typed error back:

```rust,ignore
// examples/daw-lite/apps/ui/src/main.rs
button { disabled: !allowed(TransportAction::Play), onclick: move |_| run(TransportAction::Play), "Play" }
```

**The command line** builds the same JSON from words:

```sh
$ daw do seek beats=8
$ daw do seek beats=999
Error: {"beats":999.0,"error":"out_of_range","length":64.0}
```

**An agent, over MCP**, sees each action as a tool, and calling the tool runs the action:

```json
→ {"method": "tools/call", "params": {"name": "stop", "arguments": {}}}
← {"result": {"content": [{"type": "text", "text": "{\"error\":\"not_playing\"}"}], "isError": true}}
```

The agent got the same refusal, for the same reason, as a person pressing a greyed-out Stop button would have.

## Enabled means "the engine would accept it"

A button is enabled exactly when its action would succeed. The UI doesn't have its own idea of when that is: it calls the same `apply` the engine calls, compiled into the page.

```rust,ignore
// examples/daw-lite/apps/ui/src/main.rs
// A control is enabled exactly when the engine would accept its action:
// it's the same function the engine calls.
let allowed = |action| state.apply(action, mirror.engine_now()).is_ok();
```

So a disabled button and a refused action can never disagree, and adding a rule to `apply` updates every button.

## The list of actions can't go stale

The CLI's listing and the MCP tool list aren't written anywhere. Both are read from the JSON Schema of the enum, which the engine serves:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
pub fn action_schema() -> schemars::Schema {
    schemars::schema_for!(TransportAction)
}
```

```sh
$ daw list
play                Start playback from the current position.
stop                Stop playback and stay at the current position.
seek       beats    Jump to a position, in beats from the start of the song.
set_tempo  bpm      Set the tempo, in beats per minute (20 to 400).
```

The CLI has no idea what the actions are. Add a variant with a doc comment and it shows up in `daw list` and as an MCP tool with no other change. A test in the contract checks the schema names every action with its description.

## Adding an action

1. Add a variant to the enum, with a doc comment.
2. The compiler points at `apply`. Say what the action does and when it's refused.
3. Add a test for it next to the others.

That's all. The HTTP route, the CLI, the MCP tool, the trace span and the enabled check need no change. A UI control for it is one line: `onclick: move |_| run(TransportAction::Loop { … })`.

## What stops each mistake

| Mistake | What stops it |
|---|---|
| A new action nobody handles | the `match` in `apply` doesn't compile |
| The UI and an agent behaving differently | both send the same value to the same `execute` |
| A button enabled when the action would fail | the button asks the same `apply` |
| A tool list or help text out of date | they're generated from the enum's schema |
| A front end skipping the check or the trace | `execute` is the only way in |
| Logic in a click handler | a handler can only build an action and send it; reviews reject anything more |
| A malformed request from outside | it fails to deserialise into the enum, and never reaches `execute` |

## Reading state isn't an action

Actions change things. Reading goes through the state the engine publishes (see [Getting State Everywhere](/real-time/state-everywhere/)), which every front end, agents included, can subscribe to or fetch. An action returns nothing but its error: what happened shows up in the state.

## Limits, as built today

- **The check runs against the latest published state.** Two actions sent within the same audio block are both checked against the state before either applied, so the second can be accepted and then do nothing (two quick Plays). The processor applies `apply` again and skips an action that no longer fits, so the state stays right.
- **daw-lite's MCP server is minimal:** `initialize`, `tools/list` and `tools/call` over stdin and stdout, checked by sending it requests by hand, not yet against a real MCP client.
- **One enum per feature.** An app with several features has several (`TransportAction`, `SetlistAction`), and one app-level enum that wraps them, so there's still one `execute`. daw-lite has one feature, so that part isn't built yet.
- **Not built yet:** undo and permissions. Both belong in `execute`, for the reason above.

## Rules

- **Every way to change something is a variant of the feature's action enum**, in its contract crate, with a doc comment.
- **What an action does is a pure function** of the state and the action, in the same crate, tested with plain values.
- **One `execute` runs every action**, and it's the only way in.
- **Front ends build an action and send it.** No rules, no checks of their own, no second code path.
- **Enabled state comes from the same function** that applies the action.
- **Listings and tool descriptions are generated** from the enum's schema, never written by hand.
