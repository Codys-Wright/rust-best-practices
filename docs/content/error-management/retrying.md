+++
title = "Retrying"
weight = 5
+++

Retrying is for failures that go away on their own: a dropped connection, a busy server, a device that's still starting. It isn't a way to handle errors that will happen again every time, and a panic is never retried.

We use the [`backon`](https://docs.rs/backon) crate, directly: it adds a `.retry(…)` method to any closure that returns a `Result` or a future of one.

## Retrying a fixed number of times

With `backon`, the thing to retry is a closure, so it can be called again, and a *backoff* says how many times and how long to wait between them.

```rust
use backon::{ConstantBuilder, Retryable};
# use std::{cell::Cell, time::Duration};
# use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
#[error("attempt {attempt} failed")]
pub struct TemporaryError {
    pub attempt: u32,
}

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let attempts = Cell::new(0);
let request = || async {
    attempts.set(attempts.get() + 1);
    if attempts.get() < 3 { Err(TemporaryError { attempt: attempts.get() }) } else { Ok("ok") }
};

let five_times = ConstantBuilder::default().with_delay(Duration::from_millis(100)).with_max_times(5);
let program = request.retry(five_times).await;

assert_eq!(program, Ok("ok"));
assert_eq!(attempts.get(), 3);
# }
```

The limit counts retries, not attempts: `with_max_times(5)` allows six calls. When they all fail, the result is the last error, unchanged.

Code that isn't `async` uses `backon::BlockingRetryable`, and ends with `.call()` where this ends with `.await`.

### Retrying selected errors

`.when(…)` retries only while a predicate on the error holds.

```rust
use backon::{ConstantBuilder, Retryable};
# use std::{cell::Cell, time::Duration};
# use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum RequestError {
    #[error("the server is busy")]
    Busy,
    #[error("the request was refused")]
    Refused,
}

impl RequestError {
    /// Worth trying again: the cause is on the other side, and passes.
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Busy)
    }
}

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let attempts = Cell::new(0);
let request = || async {
    attempts.set(attempts.get() + 1);
    if attempts.get() < 2 { Err::<(), _>(RequestError::Busy) } else { Err(RequestError::Refused) }
};

let policy = ConstantBuilder::default().with_delay(Duration::from_millis(100)).with_max_times(5);
let program = request.retry(policy).when(RequestError::is_transient).await;

assert_eq!(program, Err(RequestError::Refused)); // refused: it stopped at once
assert_eq!(attempts.get(), 2);
# }
```

Which errors are transient is a fact about the error, so it's a method on the error type, in the contract crate (see [Questions asked of an error](/error-management/expected-errors/#questions-asked-of-an-error)). Every caller that retries then agrees on it.

### Choosing the waits

The backoff decides how long to wait between attempts. `backon` has builders for the usual ones.

```rust
use backon::{ExponentialBuilder, Retryable};
# use std::{cell::Cell, time::Duration};

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
# let attempts = Cell::new(0);
# let request = || async {
#     attempts.set(attempts.get() + 1);
#     if attempts.get() < 4 { Err("temporary") } else { Ok("ok") }
# };
// Wait 100 ms, then 200, then 400…, never more than 5 s, at most 6 retries.
// Jitter spreads the waits out, so a hundred clients don't all retry together.
let backoff = ExponentialBuilder::default()
    .with_min_delay(Duration::from_millis(100))
    .with_max_delay(Duration::from_secs(5))
    .with_max_times(6)
    .with_jitter();

# let started = tokio::time::Instant::now();
let program = request
    .retry(backoff)
    .notify(|error, wait| tracing::warn!(%error, ?wait, "retrying"))
    .await;

assert_eq!(program, Ok("ok"));
# assert!(started.elapsed() >= Duration::from_millis(700)); // 100 + 200 + 400, plus jitter
# }
```

| Builder | Waits |
|---|---|
| `ConstantBuilder` | the same time between every attempt |
| `ExponentialBuilder` | twice as long each time, up to a maximum |
| `FibonacciBuilder` | growing more gently than doubling |

`.notify(…)` is called before each wait, with the error and how long the wait will be. Log there, so a retry that's happening is visible while it happens.

These examples run in no time at all, though they "wait" hundreds of milliseconds: the test runtime starts with its clock paused, and the clock jumps forward whenever everything is waiting. Tests of retry logic never really sleep.

## When the retries run out

A retried call ends in an ordinary `Result`, so a fallback for when the retries are used up is the ordinary one (see [Fallback](/error-management/fallback/)).

```rust
use backon::{ConstantBuilder, Retryable};
# use std::{cell::Cell, time::Duration};

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() {
let attempts = Cell::new(0);
let request = || async {
    attempts.set(attempts.get() + 1);
    Err::<String, _>("unavailable")
};

let twice = ConstantBuilder::default().with_delay(Duration::from_millis(100)).with_max_times(2);
let program = request.retry(twice).await.unwrap_or_else(|error| format!("{error} after 2 retries"));

assert_eq!(program, "unavailable after 2 retries");
assert_eq!(attempts.get(), 3);
# }
```

## What's safe to retry

A retry runs the operation again. That's only right if running it twice is the same as running it once.

| Operation | Safe to retry? |
|---|---|
| Reading something | yes |
| Setting a value ("tempo is 120") | yes: the second time changes nothing |
| Adding or sending something ("add a clip", "charge the card") | only if the request carries an id the other side uses to spot the repeat |
| Anything, after an error that says the request was wrong | no: it will be wrong again |

The dangerous case is a request that worked while its answer got lost. From here it looks like a failure. Retried, it happens twice.

## Rules

- **Retry transient errors only**, chosen by `.when(Error::is_transient)`. Never retry everything.
- **Retry only what's safe to run twice.**
- **Always a limit, always a growing wait, and jitter for anything over a network.**
- **Retry in one place**, usually the implementation that talks to the outside. Three layers that each retry three times make 27 attempts.
- **Put one [timeout](/error-management/timing-out/) around the whole retry**, so the caller knows the longest it can take.
- **Log each retry** with `.notify`, and let the last error out unchanged.
- **Nothing retries or waits in `process`.**
