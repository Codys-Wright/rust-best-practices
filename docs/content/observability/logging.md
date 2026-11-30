+++
title = "Logging"
weight = 1
+++

A log line is an **event**: a fixed message and named fields. It happens inside **spans** (one per action, one per function worth knowing about), and it carries their fields too. So we don't build strings. We name what happened and attach the values.

We use the [`tracing`](https://docs.rs/tracing) macros directly. Nothing wraps them.

| We want to | We write |
|---|---|
| say something happened | `tracing::info!("message")`, with fields |
| say how serious it is | `error!`, `warn!`, `info!`, `debug!`, `trace!` |
| attach a value to everything inside an action | a field on the action's span |
| know how long something took | a span; closing it logs the time |
| choose how much is shown | the `RUST_LOG` environment variable |
| choose where it goes | a `tracing_subscriber` layer, picked in `main` |

## Logging a message

```rust
# use std::{io, sync::{Arc, Mutex}};
# /// Run `work` and return everything it logged, as text.
# fn logged(work: impl FnOnce()) -> String {
#     struct Sink(Arc<Mutex<Vec<u8>>>);
#     impl io::Write for Sink {
#         fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#         fn flush(&mut self) -> io::Result<()> { Ok(()) }
#     }
#     let text = Arc::new(Mutex::new(Vec::new()));
#     let sink = text.clone();
#     let subscriber = tracing_subscriber::fmt().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().with_target(false).finish();
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
# fn main() {
# let log = logged(|| {
tracing::info!("application started");
// The message stays the same every time. What varies goes in fields.
tracing::info!(clips = 16, file = "song.mid", "imported");
# });
# assert_eq!(log, " INFO application started\n INFO imported clips=16 file=\"song.mid\"\n");
# }
```

```text
 INFO application started
 INFO imported clips=16 file="song.mid"
```

A field is written `name = value`. Two sigils choose how a value is recorded:

| Written | Recorded with | Use for |
|---|---|---|
| `clips = 16` | the value itself (numbers, `bool`, `&str`) | anything you'd filter or add up |
| `error = %e` | `Display` | errors: the text a person reads |
| `state = ?state` | `Debug` | a small struct or enum, while debugging |

**Don't put values in the message.** `info!("imported {n} clips")` gives a different string every time, so you can't search for it or count it. `info!(clips = n, "imported")` can be searched, counted and charted.

## Levels

| Level | Meaning | Shown by default |
|---|---|---|
| `error!` | an action failed and someone should look | yes |
| `warn!` | it worked, but something was off (a retry, a fallback) | yes |
| `info!` | an action happened | yes |
| `debug!` | detail for whoever is working on this code | no |
| `trace!` | very fine detail (every message on a connection) | no |

There's no `fatal`. Something the program can't continue from is an `Err` returned from `main`, or a panic (see [Unexpected Errors](/error-management/unexpected-errors/)).

A level is turned on for one **module**, from outside the program, with no code change:

```sh
RUST_LOG=info,timeline_doc=debug cargo run -p server
```

```rust
# use std::{io, sync::{Arc, Mutex}};
# use tracing_subscriber::{EnvFilter, layer::SubscriberExt};
# fn logged_with(filter: &str, work: impl FnOnce()) -> String {
#     struct Sink(Arc<Mutex<Vec<u8>>>);
#     impl io::Write for Sink {
#         fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#         fn flush(&mut self) -> io::Result<()> { Ok(()) }
#     }
#     let text = Arc::new(Mutex::new(Vec::new()));
#     let sink = text.clone();
#     let format = tracing_subscriber::fmt::layer().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().with_target(false);
#     let subscriber = tracing_subscriber::registry().with(EnvFilter::new(filter)).with(format);
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
mod task1 {
    pub fn run() {
        tracing::debug!(target: "task1", "task1 done");
    }
}
mod task2 {
    pub fn run() {
        tracing::debug!(target: "task2", "task2 done"); // not logged
    }
}

# fn main() {
// What RUST_LOG=info,task1=debug does.
let log = logged_with("info,task1=debug", || {
    task1::run();
    task2::run();
});
assert_eq!(log, "DEBUG task1 done\n");
# }
```

A module's name is its target, so you rarely write `target:` yourself. It's spelled out above only because a documentation example has no crate name of its own.

## Fields that apply to everything inside a span

Every event inside a span, at any depth, carries the span's fields. So a value that matters to a whole action (which session, which file) is set once, on the span.

```rust
# use std::{io, sync::{Arc, Mutex}};
# fn logged(work: impl FnOnce()) -> String {
#     struct Sink(Arc<Mutex<Vec<u8>>>);
#     impl io::Write for Sink {
#         fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#         fn flush(&mut self) -> io::Result<()> { Ok(()) }
#     }
#     let text = Arc::new(Mutex::new(Vec::new()));
#     let sink = text.clone();
#     let subscriber = tracing_subscriber::fmt().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().with_target(false).finish();
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
use tracing::instrument;

fn another() {
    tracing::error!("error1");
}

/// The span is named after the function. `session` is its field.
#[instrument(skip_all, fields(session = id))]
fn program(id: u64) {
    tracing::info!("message1");
    another();
}

# fn main() {
# let log = logged(|| {
program(42);
# });
# assert_eq!(log, " INFO program{session=42}: message1\nERROR program{session=42}: error1\n");
# }
```

```text
 INFO program{session=42}: message1
ERROR program{session=42}: error1
```

`another` never heard of the session, and its error still says which one. That's the reason to prefer a span field over passing an id down to every log call.

## One line per action

A span logs once when it closes, with every field it collected and how long it took. That one line is what we read first, so we make it complete:

```rust
# use std::{io, sync::{Arc, Mutex}};
# use tracing_subscriber::fmt::format::FmtSpan;
# fn logged(work: impl FnOnce()) -> String {
#     struct Sink(Arc<Mutex<Vec<u8>>>);
#     impl io::Write for Sink {
#         fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#         fn flush(&mut self) -> io::Result<()> { Ok(()) }
#     }
#     let text = Arc::new(Mutex::new(Vec::new()));
#     let sink = text.clone();
#     let subscriber = tracing_subscriber::fmt().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().with_target(false)
#         .with_span_events(FmtSpan::CLOSE).finish();
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
use tracing::{Span, field::Empty, instrument};

#[derive(Debug, thiserror::Error)]
#[error("the file {name} is empty")]
pub struct EmptyFile {
    name: String,
}

/// `skip_all`: record no argument unless it's named in `fields`.
/// `Empty`: a field whose value is filled in later.
/// `err`: if this returns `Err`, log it as an error, once, here.
#[instrument(skip_all, fields(file = name, clips = Empty), err)]
fn import(name: &str, bytes: &[u8]) -> Result<usize, EmptyFile> {
    if bytes.is_empty() {
        return Err(EmptyFile { name: name.to_string() });
    }
    let clips = bytes.len() / 4;
    Span::current().record("clips", clips);
    Ok(clips)
}

# fn main() {
# let log = logged(|| {
let _ = import("song.mid", &[0; 64]);
let _ = import("empty.mid", &[]);
# });
# let lines: Vec<&str> = log.lines().collect();
# assert_eq!(lines[0], " INFO import{file=\"song.mid\" clips=16}: close"); // with the clock on, the durations follow
# assert_eq!(lines[1], "ERROR import{file=\"empty.mid\"}: error=the file empty.mid is empty");
# assert_eq!(lines[2], " INFO import{file=\"empty.mid\"}: close");
# }
```

```text
 INFO import{file="song.mid" clips=16}: close time.busy=20.2ms time.idle=4.1µs
ERROR import{file="empty.mid"}: error=the file empty.mid is empty
 INFO import{file="empty.mid"}: close time.busy=25.6µs time.idle=3.9µs
```

What goes on an action's span:

- **Who and what**: ids (session, peer, clip), the action's name.
- **How much**: counts and sizes (`clips = 16`, `bytes = 2048`).
- **The outcome**: filled in at the end (`clips`, `changed = true`), and the error if there was one.

A function that returns `Result` and has `err` on its span doesn't also call `error!`. The error is logged once, where it's returned from the instrumented function, with the span's fields beside it.

## What never goes in a log

| Never | Why | Do this |
|---|---|---|
| Secrets: tokens, passwords, keys, invite strings | logs are copied, shipped and kept | log that one was present: `token = true` |
| A whole request, document or buffer | huge, and it may hold someone's data | log its size, id or hash |
| Function arguments by default | `#[instrument]` alone records **every** argument with `Debug` | always `skip_all`, then name the fields you want |
| Anything from inside `process` | logging allocates and locks | see [Observing a Real-time Thread](/observability/real-time/) |

## Turning logging off

Nothing to turn off. Until an app's `main` installs a subscriber, every `tracing` macro does almost nothing (about 3 ns for an instrumented call; measured on [Performance](/observability/performance/)). Library crates and their tests print nothing unless a test asks to see it.

```rust
#[tracing::instrument(skip_all)]
fn task() -> u32 {
    tracing::info!("executing task");
    7
}

# fn main() {
// No subscriber: nothing is formatted, nothing is printed.
assert_eq!(task(), 7);
# }
```

## The level comes from configuration

```rust
use tracing_subscriber::EnvFilter;

# fn main() {
// RUST_LOG if it's set and valid, or else `info`.
let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
# let _ = filter;
# }
```

That line lives in the app's one setup function (see [Tracing](/observability/tracing/)). No other code reads the level.

## Where logs go

Where events go is decided by **layers**, and only an app's `main` picks them. Library code can't tell which are installed.

| For | Layer |
|---|---|
| a person at a terminal | `fmt::layer()`, or `fmt::layer().pretty()` for one field per line |
| a machine reading lines | `fmt::layer().json()` |
| a trace viewer | `tracing_opentelemetry::layer()` (see [Tracing](/observability/tracing/)) |
| anything else | your own type that implements `Layer` |
| several at once | `registry().with(a).with(b)` |

```rust
# use std::{io, sync::{Arc, Mutex}};
use tracing_subscriber::layer::SubscriberExt;

# fn main() {
# struct Sink(Arc<Mutex<Vec<u8>>>);
# impl io::Write for Sink {
#     fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#     fn flush(&mut self) -> io::Result<()> { Ok(()) }
# }
# let (people, machines) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
# let (to_people, to_machines) = (people.clone(), machines.clone());
# let (stderr, file) = (move || Sink(to_people.clone()), move || Sink(to_machines.clone()));
// Two layers: text for a person, JSON for a machine. Every event goes to both.
let subscriber = tracing_subscriber::registry()
    .with(tracing_subscriber::fmt::layer().with_writer(stderr))
    .with(tracing_subscriber::fmt::layer().json().with_writer(file));

# tracing::subscriber::with_default(subscriber, || {
tracing::info!(clips = 16, "imported");
# });
# let json: serde_json::Value = serde_json::from_slice(&machines.lock().unwrap()).unwrap();
# assert_eq!(json["fields"]["clips"], 16);
# assert_eq!(json["fields"]["message"], "imported");
# assert!(String::from_utf8_lossy(&people.lock().unwrap()).contains("imported"));
# }
```

```json
{"timestamp":"…","level":"INFO","fields":{"message":"imported","clips":16},"target":"my_app"}
```

## Asserting on a log in a test

A log line someone depends on (an alert reads it, a support person searches for it) is behaviour, so it gets a test. The test installs a subscriber for the length of one closure and reads what it wrote. This is the `logged` helper folded away in the examples above:

```rust
use std::{io, sync::{Arc, Mutex}};

/// Run `work` and return everything it logged, as text.
fn logged(work: impl FnOnce()) -> String {
    struct Sink(Arc<Mutex<Vec<u8>>>);
    impl io::Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let text = Arc::new(Mutex::new(Vec::new()));
    let sink = text.clone();
    let subscriber = tracing_subscriber::fmt().with_writer(move || Sink(sink.clone())).with_ansi(false).without_time().finish();
    // Only for this closure, on this thread. Other tests aren't affected.
    tracing::subscriber::with_default(subscriber, work);
    String::from_utf8(text.lock().unwrap().clone()).unwrap()
}

#[derive(Debug, thiserror::Error)]
#[error("no clip {id}")]
struct NoSuchClip {
    id: u64,
}

#[tracing::instrument(skip_all, fields(clip = id), err)]
fn remove_clip(id: u64) -> Result<(), NoSuchClip> {
    Err(NoSuchClip { id })
}

# fn main() {
let log = logged(|| {
    let _ = remove_clip(9);
});
assert!(log.contains("ERROR"));
assert!(log.contains("remove_clip{clip=9}"));
assert!(log.contains("no clip 9"));
# }
```

It's fifteen lines, so it's copied into a crate's test helpers. It isn't a crate of ours.

## Rules

- **Log with `tracing` macros.** No `println!`, `eprintln!` or `dbg!` in committed code.
- **The message is a fixed string. Values are fields.**
- **Every action has one span, and that span's closing line tells the whole story**: who, what, how much, the outcome.
- **`#[instrument(skip_all, fields(...))]`, always.** Name what's recorded; never record arguments by default.
- **`err` on the span logs the error, once.** Don't also call `error!` for it.
- **`%` for errors, plain values for numbers and ids.** `?` is for debugging.
- **No secrets, no whole payloads, nothing from `process`.**
- **Library crates never install a subscriber or read `RUST_LOG`.** An app's `main` does, in one function.
- **A log line something depends on has a test.**
