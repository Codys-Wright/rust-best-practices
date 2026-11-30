+++
title = "Showing Errors in the UI"
weight = 12
+++

The other pages are about code handling errors. This one is about the errors a person has to see. The examples are from Dioxus and daw-lite, and the rules hold for any screen.

The short version:

- an error reaches the screen as a **value**, and the screen decides how to show it;
- it shows in **one of three places**, chosen by what the person can do about it;
- the best error is one that never happens, because **the control was disabled**;
- the words say **what happened and what to do**.

## An error reaches the screen as a value

The state a screen keeps for "something went wrong" holds the error itself: `Signal<Option<TransportError>>`, not `Signal<Option<String>>`.

Turned into text too early, an error can only be printed. Kept as a value, the screen can still:

- put it next to the control it's about;
- offer the right way out (try again, sign in, reload);
- use different words from the log's, or another language;
- be tested: `assert_eq!(notice, Some(TransportError::AlreadyPlaying))`.

So the error types that reach a screen derive `Clone` and `PartialEq` (signals need both), and `serde` when they come from another process. The conversion to words happens once, in the UI crate, at the moment of drawing.

## Three places an error shows

| Place | Use it when | Looks like | Goes away when |
|---|---|---|---|
| **Inline** | the problem is with one input, and the person can fix it there | a line of text under the field, the field marked | the input becomes valid |
| **Notice** | something they asked for didn't happen, and nothing on screen is wrong | a bar or toast, away from the content, that doesn't block anything | they dismiss it, or try again |
| **Stopped** | this window can't carry on: it panicked, or lost its session for good | a banner or a full screen, with one way out | they take the way out (reload, sign in) |

Which place is a decision about each kind of error, so it's a function with a `match`. No `_ =>` arm: add a variant to the error and this stops compiling until someone decides where it shows.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Tempo,
    Position,
}

/// Everything that can go wrong on the session screen.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ScreenError {
    #[error("{bpm} bpm is outside 20 to 400 bpm")]
    TempoOutOfRange { bpm: f64 },
    #[error("already playing")]
    AlreadyPlaying,
    #[error("the engine is busy, try again")]
    Busy,
    #[error("the connection to the engine was lost")]
    Disconnected,
}

#[derive(Debug, PartialEq)]
pub enum Place {
    /// Under this field.
    Inline(Field),
    /// A bar the person can dismiss. `retry`: offer a "Try again" button.
    Notice { retry: bool },
    /// The screen can't carry on.
    Stopped,
}

pub fn place(error: &ScreenError) -> Place {
    match error {
        ScreenError::TempoOutOfRange { .. } => Place::Inline(Field::Tempo),
        ScreenError::AlreadyPlaying => Place::Notice { retry: false },
        ScreenError::Busy => Place::Notice { retry: true },
        ScreenError::Disconnected => Place::Stopped,
    }
}

# fn main() {
assert_eq!(place(&ScreenError::TempoOutOfRange { bpm: 900.0 }), Place::Inline(Field::Tempo));
assert_eq!(place(&ScreenError::Busy), Place::Notice { retry: true });
# }
```

A form with several problems shows all of them at once, each under its own field: that's what the `Field` in [`InvalidSong`](/error-management/error-accumulation/#validating-a-form) is for.

For screen readers, an inline message is tied to its input (`aria-describedby`, and `aria-invalid` on the input), and a notice has `role="alert"` so it's announced when it appears.

## Prevent it: a control is enabled exactly when its action would work

An error the person never meets is better than a well-worded one. If Play would be refused, the Play button is disabled.

The trap is writing that condition twice: once in the engine ("refuse Play while playing") and again in the UI (`disabled: playing`). The two drift apart, and then a button is enabled that always fails.

So there's one rule, a pure function in the contract crate, and both sides call it. In daw-lite it's [`TransportState::apply`](/actions/): the engine calls it to run an action, and the screen calls it to ask whether the action would be accepted.

```rust
use transport::{TransportAction, TransportError, TransportState};

# fn main() {
let stopped = TransportState::new(120.0, 64.0);
let now = 0;

// The screen asks the same question the engine will.
let play_disabled = stopped.apply(TransportAction::Play, now).is_err();
let stop_disabled = stopped.apply(TransportAction::Stop, now).is_err();
assert!(!play_disabled);
assert!(stop_disabled);

// And the reason is there for a tooltip.
let why = stopped.apply(TransportAction::Stop, now).err();
assert_eq!(why, Some(TransportError::NotPlaying));
# }
```

```rust,ignore
// examples/daw-lite/apps/ui/src/lib.rs
button {
    disabled: state.apply(TransportAction::Play, (now() + clock_offset) as Micros).is_err(),
    onclick: move |_| send(Frame::Action(TransportAction::Play)),
    "Play"
}
```

Disabling isn't always right. A text field has to accept anything while it's being typed in, so its problems show inline. And a disabled control should say why when that isn't obvious: the reason from `apply` is the tooltip.

## The words

An error has two texts, for two readers:

| | `Display` (`{error}`) | `Debug` (`{error:?}`) |
|---|---|---|
| Reader | a person | a developer reading a log |
| Says | what failed, in plain words | every field, and the chain of causes |
| Where | the screen, a CLI's output | logs and traces only. Never the screen |

A contract's `Display` is a lowercase fragment with no full stop (`already playing`), because it gets put inside other sentences. The screen makes the sentence. Often that's the fragment with a capital letter. For the errors people meet most, it's worth writing better words, and adding what to do next:

```rust
# #[derive(Debug, Clone, PartialEq, thiserror::Error)]
# pub enum ScreenError {
#     #[error("{bpm} bpm is outside 20 to 400 bpm")] TempoOutOfRange { bpm: f64 },
#     #[error("already playing")] AlreadyPlaying,
#     #[error("the engine is busy, try again")] Busy,
#     #[error("the connection to the engine was lost")] Disconnected,
# }
/// What the screen says for an error: what happened, then what to do.
pub fn message(error: &ScreenError) -> String {
    match error {
        ScreenError::TempoOutOfRange { .. } => "Choose a tempo between 20 and 400 bpm.".to_string(),
        ScreenError::Disconnected => "The connection to the engine was lost. Reload to rejoin the session.".to_string(),
        // The rest read well enough as they are: capital letter, full stop.
        other => sentence(&other.to_string()),
    }
}

fn sentence(fragment: &str) -> String {
    let mut letters = fragment.chars();
    match letters.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), letters.as_str()),
        None => String::new(),
    }
}

# fn main() {
assert_eq!(message(&ScreenError::AlreadyPlaying), "Already playing.");
assert_eq!(message(&ScreenError::TempoOutOfRange { bpm: 900.0 }), "Choose a tempo between 20 and 400 bpm.");
# }
```

How a message reads:

- **What happened, then what to do.** "The connection to the engine was lost. Reload to rejoin the session."
- **In the person's words**, not the system's. "The engine is busy", not "queue full" or `rtrb::PushError`.
- **Sentence case, a full stop, no "Error:" in front, no exclamation mark, no apology.**
- **Never `{error:?}`, a type name, a status code or a stack trace.** Those go to the log, with the same wording a search will find.
- **The button says what it does**: "Try again", "Reload". Not "OK".

The text shown and the error logged come from the same value, at the same place: show `message(&error)`, and log `tracing::warn!(error = ?error, "action refused")`.

## Actions that run somewhere else

In daw-lite a transport action runs in the engine, which may be another process or another machine. The screen's check is a courtesy: by the time the action arrives, someone else may have pressed Play. So the engine checks again, with the same function, and its answer is final. This is **refuse and explain**:

1. The screen sends the action.
2. The engine runs it through `execute`. If it's refused, the engine sends back the error, to that one client.
3. The screen shows it as a notice.

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
Some(Frame::Action(action)) => match self.deps.transport.execute(action) {
    Ok(()) => Vec::new(),
    Err(refused) => {
        tracing::warn!({ metric::ACTIONS_REFUSED } = 1_u64, reason = %refused, "refused");
        vec![Frame::Refused(refused)]
    }
},
```

What goes back is the error itself, not its text. The hub has a test for exactly this, against a fake transport that refuses (`a_refused_action_comes_back_as_the_error_itself`, in the same file).

The error crosses as a value. `TransportError` derives `serde`, so it arrives as the same enum, and the screen can still place it and word it:

```rust
use transport::TransportError;

# fn main() {
let refused = TransportError::OutOfRange { beats: 99.0, length: 64.0 };

let wire = serde_json::to_string(&refused).unwrap();
assert_eq!(wire, r#"{"error":"out_of_range","beats":99.0,"length":64.0}"#);

let arrived: TransportError = serde_json::from_str(&wire).unwrap();
assert_eq!(arrived, refused);
# }
```

On the screen, the two kinds of refusal (the engine's, and the local timeline's) are one small enum, turned into words only where it's drawn:

```rust,ignore
// examples/daw-lite/apps/ui/src/lib.rs
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
enum Refusal {
    #[error("{0}")]
    Timeline(#[from] TimelineError),
    #[error("{0}")]
    Transport(#[from] TransportError),
}

let mut refused = use_signal(|| None::<Refusal>);
// ...
Frame::Refused(why) => refused.set(Some((*why).into())),
```

Nothing has to be undone on the screen when an action is refused, because nothing was changed ahead of time. The transport on screen is a mirror of the engine's, and it only moves when the engine says so.

## Requests that were shown before they finished

Most of our state needs no rollback: edits to a [local-first document](/collaboration/documents/) are real the moment they're made. Rollback is only for a real request to someone else (a payment, an invite, a server-owned list), shown as done before the answer came.

When that request fails:

- **The screen goes back to what the other side last confirmed.** Keep "confirmed" and "in flight" apart, and compute what's shown from both. Then a failure just removes the in-flight edit, and there's nothing to reverse by hand.
- **The person is told**, with a notice and a way to try again.
- **What they typed is kept.** A failed save never empties the field.

```rust
/// A value shown before the server has agreed to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Optimistic<T> {
    confirmed: T,
    in_flight: Option<T>,
}

impl<T: Clone> Optimistic<T> {
    pub fn new(confirmed: T) -> Self {
        Self { confirmed, in_flight: None }
    }
    /// What the screen shows: the edit if one is on its way, else the confirmed value.
    pub fn shown(&self) -> &T {
        self.in_flight.as_ref().unwrap_or(&self.confirmed)
    }
    pub fn begin(&mut self, edit: T) {
        self.in_flight = Some(edit);
    }
    /// The answer came. On failure, hand the edit back so the form can keep it.
    pub fn settle<E>(&mut self, answer: Result<T, E>) -> Result<(), (T, E)> {
        let edit = self.in_flight.take();
        match answer {
            Ok(saved) => {
                self.confirmed = saved;
                Ok(())
            }
            Err(error) => Err((edit.unwrap_or_else(|| self.confirmed.clone()), error)),
        }
    }
}

# fn main() {
let mut title = Optimistic::new("Intro".to_string());

title.begin("Intro (live)".to_string());
assert_eq!(title.shown(), "Intro (live)"); // shown at once

let failed = title.settle(Err::<String, _>("the server is unreachable"));
assert_eq!(title.shown(), "Intro"); // back to what's confirmed
assert_eq!(failed, Err(("Intro (live)".to_string(), "the server is unreachable"))); // the edit isn't lost
# }
```

`examples/fullstack/notes-state` is the full version of this, for a list with several edits in flight at once.

## When the screen itself has stopped

A panic in a browser tab is the worst case for a person. Nothing unwinds in WebAssembly, so the app simply stops, while the page stays on screen looking alive. In a collaborative session it's worse: the timeline they're looking at quietly falls behind everyone else's.

So the launcher installs a [panic hook](/error-management/unexpected-errors/#reporting-every-panic) that does the two things still possible: report it, and tell the person, with the one way out.

```rust,ignore
// examples/daw-lite/apps/web/src/main.rs
std::panic::set_hook(Box::new(|info| {
    web_sys::console::error_1(&format!("PANIC: {info}").into());
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.insert_adjacent_html(
            "afterbegin",
            // (the banner: a bar across the top saying this tab has stopped, with a Reload link)
        );
    }
}));
```

The banner is plain HTML written straight into the page, because the UI framework is the thing that just stopped. The hook lives in the launcher (`apps/web`), not in the shared screen, since reporting and reloading differ per platform. A desktop launcher installs its own.

A connection that's gone for good is the same state, reached without a panic: say what happened, and offer the one thing that fixes it.

## Rules

- **Errors reach the screen as values.** They become words once, in the UI crate, when drawn.
- **Every error has a place**: inline, a notice, or stopped. A `match` with no catch-all arm decides.
- **A control is disabled exactly when its action would be refused**, by calling the same pure function that runs the action.
- **The other side checks again**, refuses with the typed error, and the screen shows it.
- **`Display` is for people, `Debug` is for logs.** A person never sees `{:?}`.
- **A message says what happened and what to do.** Its button says what it does.
- **Show it and log it from the same value, in the same place.**
- **A failed request puts back what was confirmed, tells the person, and keeps what they typed.**
- **A panic hook in every launcher** turns a silent stop into a message with a way out.
- **Never fail silently.** If something the person asked for didn't happen, they're told.
