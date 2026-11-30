+++
title = "Parallel Errors"
weight = 10
+++

When several things run at once, more than one can fail. Nothing collects those errors for you: **you choose, by how you wait, whether the first error ends everything or every result is kept.**

| You want | Use | On the first error |
|---|---|---|
| All of them, or the first error | `tokio::try_join!`, `futures::future::try_join_all` | returns it, and drops the rest |
| Every result, whatever happened | `tokio::join!`, `futures::future::join_all` | carries on |
| Tasks started as you go, each outcome as it finishes | `tokio::task::JoinSet` | your loop decides |

## The first error ends it

`try_join!` runs its futures together. When one fails, it returns that error at once and drops the others, which stops them at their next `.await` (see [What happens to the work](/error-management/timing-out/#what-happens-to-the-work)).

```rust
# use std::{sync::atomic::{AtomicBool, Ordering}, time::Duration};
# use thiserror::Error;
# use tokio::time::sleep;
#[derive(Debug, Error, PartialEq)]
#[error("no track called {0}")]
pub struct NoSuchTrack(&'static str);

static DRUMS_LOADED: AtomicBool = AtomicBool::new(false);

async fn load_drums() -> Result<u32, NoSuchTrack> {
    sleep(Duration::from_secs(2)).await; // a big file
    DRUMS_LOADED.store(true, Ordering::Relaxed);
    Ok(1)
}

async fn load_missing() -> Result<u32, NoSuchTrack> {
    sleep(Duration::from_secs(1)).await;
    Err(NoSuchTrack("vocals"))
}

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let session = tokio::try_join!(load_drums(), load_missing());

assert_eq!(session, Err(NoSuchTrack("vocals")));

// The drums were still loading when the error came. They were dropped, and never finished.
sleep(Duration::from_secs(10)).await;
assert!(!DRUMS_LOADED.load(Ordering::Relaxed));
# }
```

All the futures must have the same error type. When they don't, convert each first: `async { Ok::<_, SessionError>(load_drums().await?) }`, with a `#[from]` variant for each.

## Every result is kept

`join!` and `join_all` wait for everything and hand back each `Result`. Nothing is dropped, and what to do with several errors is up to you: usually [accumulate them](/error-management/error-accumulation/).

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq)]
# #[error("no track called {0}")]
# pub struct NoSuchTrack(&'static str);
# async fn load(name: &'static str) -> Result<&'static str, NoSuchTrack> {
#     if name == "drums" || name == "bass" { Ok(name) } else { Err(NoSuchTrack(name)) }
# }
use futures::future::join_all;

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let results = join_all(["drums", "vocals", "bass", "keys"].map(load)).await;

let (mut loaded, mut missing) = (Vec::new(), Vec::new());
for result in results {
    match result {
        Ok(track) => loaded.push(track),
        Err(error) => missing.push(error),
    }
}

assert_eq!(loaded, ["drums", "bass"]);
assert_eq!(missing, [NoSuchTrack("vocals"), NoSuchTrack("keys")]);
# }
```

The results come back in the order the futures were given, so each one can be matched to its input.

## Tasks: panics count too

`join!` runs futures inside the current task. `tokio::spawn` and `JoinSet` start separate tasks, which can run on other threads, and can panic without taking the caller with them. So each one finishes with all three outcomes: a value, an expected error, or a panic (see [A Task's Three Outcomes](/error-management/task-outcomes/)).

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq, PartialOrd, Eq, Ord)]
# #[error("no track called {0}")]
# pub struct NoSuchTrack(&'static str);
# async fn load(name: &'static str) -> Result<&'static str, NoSuchTrack> {
#     if name == "drums" || name == "bass" { Ok(name) } else { Err(NoSuchTrack(name)) }
# }
use tokio::task::JoinSet;

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let mut loading = JoinSet::new();
for name in ["drums", "vocals", "bass"] {
    loading.spawn(load(name));
}

let (mut loaded, mut missing) = (Vec::new(), Vec::new());
while let Some(finished) = loading.join_next().await {
    match finished {
        Ok(Ok(track)) => loaded.push(track),
        Ok(Err(error)) => missing.push(error),
        // A bug in a loader is still a bug: pass the panic on.
        Err(stopped) if stopped.is_panic() => std::panic::resume_unwind(stopped.into_panic()),
        Err(_cancelled) => {}
    }
}

# loaded.sort(); // tasks finish in any order
assert_eq!(loaded, ["bass", "drums"]);
assert_eq!(missing, [NoSuchTrack("vocals")]);
# }
```

Two things a `JoinSet` does that loose `tokio::spawn` calls don't:

- **Dropping it stops every task still in it.** Leave the loop early with `?` and nothing is left running behind you. To stop at the first error on purpose, return it from the loop.
- **Nothing is forgotten.** Every task's outcome comes out of `join_next`, panics included. A `JoinHandle` that's dropped loses its task's panic without a trace.

Results arrive in the order tasks *finish*. If you need to know which input each belongs to, return it with the result: `Result<(Name, Track), (Name, Error)>`.

## When the work fails and so does the cleanup

Two errors also turn up together when an operation fails and then its cleanup fails too. `Drop` can't return an error, so cleanup that can fail isn't done in `Drop`. It's an explicit step: `close(self) -> Result<(), E>`.

When both fail, the first error is the answer. It's the one that explains what happened. The cleanup's error is logged where it's caught:

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq)]
# pub enum ExportError {
#     #[error("the disk is full")] DiskFull,
#     #[error("couldn't remove the partial file")] CleanupFailed,
# }
# struct Export;
# impl Export {
#     fn write(&mut self) -> Result<(), ExportError> { Err(ExportError::DiskFull) }
#     fn discard(self) -> Result<(), ExportError> { Err(ExportError::CleanupFailed) }
# }
fn export(mut file: Export) -> Result<(), ExportError> {
    if let Err(error) = file.write() {
        // Tidy up, but the write's error is the one the caller needs.
        if let Err(cleanup) = file.discard() {
            tracing::warn!(%cleanup, "left a partial export behind");
        }
        return Err(error);
    }
    Ok(())
}

# fn main() {
assert_eq!(export(Export), Err(ExportError::DiskFull));
# }
```

## Rules

- **Decide whether one failure ends the rest**, and pick `try_join!` or `join!` to match.
- **Spawned tasks live in a `JoinSet`** (or their `JoinHandle` is kept and awaited), so no outcome is lost and nothing outlives its owner.
- **A panic in a task is passed on with `resume_unwind`**, unless this code is the supervisor that handles it.
- **Several errors from one batch are accumulated into a named type**, each with the input it belongs to.
- **Cleanup that can fail is an explicit `close`**, never `Drop`. The first error wins, and the second is logged.
