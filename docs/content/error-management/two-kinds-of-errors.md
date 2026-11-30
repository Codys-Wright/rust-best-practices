+++
title = "Two Kinds of Errors"
weight = 0
+++

Some failures belong to the program's domain. Others mean a bug. Rust has different machinery for each:

| | Expected error | Unexpected error |
|---|---|---|
| What it is | part of normal running: bad input, a missing record, a refused request, a network that's down | a bug or a broken invariant: an index past the end, a state that can't happen |
| Rust | `Err(error)` in a `Result<T, E>` | a panic |
| In the signature | yes | no |
| Who deals with it | the caller, with `?` or `match` | nobody nearby. A boundary reports it and stops that piece of work |

## Expected Errors

An expected error is in the function's type, so the caller knows it can happen and chooses what to do.

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq)]
# #[error("the server answered {status}")]
# pub struct HttpError { pub status: u16 }
//                         success  error
//                         ▼        ▼
pub fn fetch_page() -> Result<String, HttpError> {
#     Err(HttpError { status: 503 })
    // …
}
# fn main() {
# assert_eq!(fetch_page(), Err(HttpError { status: 503 }));
# }
```

The error is a type deriving `thiserror::Error`, in the contract crate next to the trait that returns it. [Expected Errors](/error-management/expected-errors/) covers creating, combining and recovering from them.

## Unexpected Errors

An unexpected error isn't in any signature. In Rust it's a panic: `panic!`, a failed `assert!`, `expect` on something that turned out to be missing, an index out of bounds. Nothing nearby catches it. It unwinds to a boundary (a task, a thread, the process), which reports it and stops that piece of work.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
pub enum TempoError {
    #[error("\"{0}\" is not a number")]
    NotANumber(String),
    #[error("{0} bpm is outside 20 to 400 bpm")]
    OutOfRange(f64),
}

/// Expected: the text was typed by a person. It can be wrong, and the
/// caller can ask again.
pub fn parse_tempo(text: &str) -> Result<f64, TempoError> {
    let bpm: f64 = text.trim().parse().map_err(|_| TempoError::NotANumber(text.into()))?;
    if !(20.0..=400.0).contains(&bpm) {
        return Err(TempoError::OutOfRange(bpm));
    }
    Ok(bpm)
}

/// Unexpected: every tempo that reaches this function was checked on the way
/// in. One that's zero is a bug in our code, so it panics.
pub fn seconds_per_beat(bpm: f64) -> f64 {
    assert!(bpm > 0.0, "a tempo is positive, got {bpm}");
    60.0 / bpm
}

# fn main() {
assert_eq!(parse_tempo("abc"), Err(TempoError::NotANumber("abc".into())));
assert_eq!(parse_tempo("900"), Err(TempoError::OutOfRange(900.0)));
assert_eq!(seconds_per_beat(parse_tempo("120").unwrap()), 0.5);
# }
```

[Unexpected Errors](/error-management/unexpected-errors/) covers where panics are allowed, and the boundaries that catch them.

## Which one is it?

Ask who is at fault and who can act.

| The failure | Kind | Why |
|---|---|---|
| A person typed a tempo of 900 | expected | input can always be wrong. The caller shows the problem |
| No song has that id | expected | someone else may have removed it. The caller picks another |
| The network is down, the disk is full | expected | the world is unreliable. The caller retries, falls back or reports |
| Another device refused our request | expected | it's allowed to. The caller explains |
| `clips[index]` is past the end | unexpected | our code computed a wrong index |
| A `match` arm that "can't happen" happened | unexpected | our code's picture of its own state is wrong |
| A lock is poisoned | unexpected | another thread panicked while holding it |

Two tests that settle most cases:

- **Could a correct program still hit it?** Then it's expected. A correct program still meets bad input, a full disk and a refused request. It never indexes past the end.
- **Would the caller write a different branch for it?** Then it's expected, and it needs a variant to match on.

When unsure, make it expected. A caller can turn an `Err` into a panic with `expect`. A caller can't turn a panic back into a value.

**Better than either: make the bug impossible to write.** `seconds_per_beat` above has to check its argument because `f64` allows zero. Give the tempo its own type that only `parse_tempo` can build, and there's nothing left to check:

```rust
# #[derive(Debug, PartialEq)]
# pub struct OutOfRange(pub f64);
/// A tempo that has been checked: 20 to 400 bpm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bpm(f64);

impl Bpm {
    pub fn new(bpm: f64) -> Result<Self, OutOfRange> {
        if (20.0..=400.0).contains(&bpm) { Ok(Self(bpm)) } else { Err(OutOfRange(bpm)) }
    }
}

/// No assert, no panic: a `Bpm` is always positive.
pub fn seconds_per_beat(bpm: Bpm) -> f64 {
    60.0 / bpm.0
}

# fn main() {
assert_eq!(seconds_per_beat(Bpm::new(120.0).unwrap()), 0.5);
assert_eq!(Bpm::new(0.0), Err(OutOfRange(0.0)));
# }
```

The expected error now happens once, where the value comes in, and the unexpected one can't happen at all.

## A third outcome: cancelled

Work can also stop without failing at all. A future that's dropped stops at its next `.await`, and a task that's aborted reports that it was cancelled. It isn't an error and nothing reports it. It matters where work must not be left half done (see [Timing Out](/error-management/timing-out/)), and at boundaries that want the whole outcome (see [A Task's Three Outcomes](/error-management/task-outcomes/)).

## Where each error type is allowed

| Code | Its error type |
|---|---|
| A contract crate | a `thiserror` enum or struct, one per service or per operation |
| An implementation, a library | the contract's error. Its own private errors are converted with `#[from]` or `map_err` before they leave |
| An app's `main`, a tool, a script, a test | `eyre::Result`: the error is only reported here, never matched on |

At the top of an app there's no caller left to recover, so one report type is enough. `wrap_err` says what the app was doing, and the typed error underneath says what went wrong.

```rust
# use thiserror::Error;
# #[derive(Debug, Error)]
# #[error("no song called {0}")]
# pub struct NoSuchSong(String);
# fn load_song(name: &str) -> Result<u32, NoSuchSong> { Err(NoSuchSong(name.into())) }
use eyre::WrapErr;

// apps/…/src/main.rs
fn run() -> eyre::Result<()> {
    let bars = load_song("intro").wrap_err("couldn't open the session")?;
    println!("{bars} bars");
    Ok(())
}

# fn main() {
let report = run().unwrap_err();
assert_eq!(format!("{report:#}"), "couldn't open the session: no song called intro");
# }
```

`eyre::Report`, `anyhow::Error` and `Box<dyn Error>` never appear in a contract, an implementation or a library. A caller can't match on them, so a failure it could have handled becomes one it can only print.

## Rules

- **A failure a correct program can still meet is a `Result`.** A bug is a panic.
- **Expected errors are typed**, with `thiserror`, in the contract crate.
- **When unsure, return a `Result`.** The caller can always make it stricter.
- **Prefer a type that rules the bug out** over a check that panics.
- **`eyre` is for the top**: an app's `main`, tools, scripts and tests. Nowhere a caller might want to match.
- **Nothing recovers from a panic except a boundary** whose job is to keep the rest running.
