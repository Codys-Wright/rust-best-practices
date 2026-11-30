+++
title = "Timing Out"
weight = 6
+++

A timeout races some work against a clock. If the clock wins, the work is stopped and the caller gets an answer anyway. In Rust the tool is [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html).

## Setting a limit

`tokio::time::timeout` returns a `Result`: `Ok` with the work's own output, or `Err(Elapsed)`.

```rust
use std::{future::pending, time::Duration};
use tokio::time::timeout;

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let program = timeout(Duration::from_secs(1), pending::<()>()).await;

assert!(program.is_err()); // Err(Elapsed)
# }
```

Work that finishes in time comes back unchanged, wrapped in `Ok`:

```rust
# use std::time::Duration;
# use tokio::time::timeout;
# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let program = timeout(Duration::from_secs(1), async { "result" }).await;

assert_eq!(program.unwrap(), "result");
# }
```

## A timeout that means "nothing"

`.ok()` on the timeout's result turns running out of time into `None`.

```rust
# use std::{future::pending, time::Duration};
# use tokio::time::timeout;
# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let timed_out = timeout(Duration::from_secs(1), pending::<&str>()).await.ok();
assert_eq!(timed_out, None);

let completed = timeout(Duration::from_secs(1), async { "result" }).await.ok();
assert_eq!(completed, Some("result"));
# }
```

Use it only when running out of time really means "nothing": a device that didn't answer a discovery call isn't there.

## Falling back on a timeout

Switching to something else when the timeout wins is the ordinary [fallback](/error-management/fallback/) on an ordinary `Result`.

```rust
# use std::{future::pending, time::Duration};
# use tokio::time::timeout;
# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let program = timeout(Duration::from_secs(1), pending::<&str>()).await.unwrap_or("cached result");

assert_eq!(program, "cached result");
# }
```

## Naming the timeout in your own error

`Elapsed` says nothing about what was being waited for, and it's tokio's type, so it doesn't belong in a contract. Turn it into a variant of your own error, carrying what the caller needs.

```rust
# use std::{future::pending, time::Duration};
# use thiserror::Error;
# use tokio::time::timeout;
#[derive(Debug, Error, PartialEq)]
pub enum FetchError {
    #[error("{endpoint} didn't answer within {limit:?}")]
    TimedOut { endpoint: &'static str, limit: Duration },
    #[error("the server answered {0}")]
    Status(u16),
}

# async fn request(_endpoint: &str) -> Result<String, FetchError> { pending().await }
async fn fetch_users(limit: Duration) -> Result<String, FetchError> {
    // The outer `Result` is the timeout's, the inner one is the request's.
    // `map_err` names the timeout, and `?` leaves the request's own result.
    timeout(limit, request("/users")).await.map_err(|_| FetchError::TimedOut { endpoint: "/users", limit })?
}

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let limit = Duration::from_secs(2);
assert_eq!(fetch_users(limit).await, Err(FetchError::TimedOut { endpoint: "/users", limit }));
# }
```

A request that fails before the limit keeps its own error (`Status(503)`).

## What happens to the work

When the timeout wins, the work's future is **dropped**. It simply stops at whichever `.await` it was waiting on, and never runs again. This is cancellation.

```rust
# use std::{sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
# use tokio::time::{sleep, timeout};
# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let (started, finished) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));

let work = {
    let (started, finished) = (started.clone(), finished.clone());
    async move {
        started.store(true, Ordering::Relaxed);
        sleep(Duration::from_secs(10)).await; // dropped while waiting here
        finished.store(true, Ordering::Relaxed);
    }
};

assert!(timeout(Duration::from_secs(1), work).await.is_err());
sleep(Duration::from_secs(60)).await;

assert!(started.load(Ordering::Relaxed));
assert!(!finished.load(Ordering::Relaxed)); // the second half never ran
# }
```

Three things follow:

- **Work can stop between any two `.await`s.** If it changes two things that must change together (take from one list, add to another), a timeout between them leaves one done. Make the change in one step with no `.await` inside, or put the whole thing in a task (below).
- **Blocking code isn't stopped.** A `spawn_blocking` closure or a plain thread runs to its end whatever the timeout says. The caller stops waiting, and the work carries on.
- **Work that must finish runs in its own task.** Time out the *wait*, not the work:

```rust
# use std::time::Duration;
# use tokio::time::{sleep, timeout};
# async fn save() -> &'static str { sleep(Duration::from_secs(5)).await; "saved" }
# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let mut saving = tokio::spawn(save());

// Stop waiting after a second, to tell the person it's taking a while…
assert!(timeout(Duration::from_secs(1), &mut saving).await.is_err());

// …while the save itself carries on, and can still be waited for.
assert_eq!(saving.await.unwrap(), "saved");
# }
```

Don't detach work just to make a timeout return sooner: it keeps using the machine after everyone has stopped listening.

## Rules

- **Every wait on something outside the process has a limit**: a network call, another device, a child process.
- **`Elapsed` doesn't leave the implementation.** It becomes a variant of the contract's error that says what was waited for, and for how long.
- **The limit comes from configuration** in the assembly crate, with a sensible default. It isn't a number buried in a function.
- **One timeout around a whole [retry](/error-management/retrying/)**, as well as any around each attempt.
- **Work that must not stop half way runs in its own task**, and the wait for it is what times out.
- **Nothing waits in `process`.** The real-time thread has no timeouts because it has no waits.
