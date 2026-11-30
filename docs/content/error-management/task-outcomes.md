+++
title = "A Task's Three Outcomes"
weight = 7
+++

Work can stop in three ways without finishing: it returns an expected error, it panics, or it's cancelled. Ordinary code sees only the first. A spawned task reports all three, as a `Result` inside a `Result`:

| How it stopped | What happened | From `tokio::spawn(work).await` |
|---|---|---|
| An expected error | the work returned `Err(error)` | `Ok(Err(error))` |
| A panic | a bug | `Err(stopped)` with `stopped.is_panic()` |
| Cancelled | the task was aborted | `Err(stopped)` with `stopped.is_cancelled()` |

Most code only wants the first row, and `?` gives it that. A **supervisor** wants all three: whatever starts workers and decides what happens when one stops, a job queue that records how each job ended, a plugin host. For those, flatten the two layers into one error type.

```rust
use thiserror::Error;
use tokio::task::JoinHandle;

/// Every way a piece of work can stop without finishing.
#[derive(Debug, Error, PartialEq)]
pub enum Stopped<E> {
    #[error("{0}")]
    Failed(E),
    #[error("panicked: {0}")]
    Panicked(String),
    #[error("cancelled")]
    Cancelled,
}

/// Wait for a task, and report however it ended as one value.
pub async fn outcome<T, E>(task: JoinHandle<Result<T, E>>) -> Result<T, Stopped<E>> {
    match task.await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(Stopped::Failed(error)),
        Err(stopped) if stopped.is_cancelled() => Err(Stopped::Cancelled),
        Err(stopped) => {
            let payload = stopped.into_panic();
            let message = payload.downcast_ref::<&str>().map(|text| text.to_string()).or_else(|| payload.downcast_ref::<String>().cloned());
            Err(Stopped::Panicked(message.unwrap_or_default()))
        }
    }
}

# async fn parse(input: &str) -> Result<u32, &'static str> { input.parse().map_err(|_| "invalid input") }
# async fn crash() -> Result<u32, &'static str> { panic!("boom") }
# async fn forever() -> Result<u32, &'static str> { std::future::pending().await }
# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let program = match outcome(tokio::spawn(parse("abc"))).await {
    Err(Stopped::Failed(error)) => format!("Recovered from: {error}"),
    other => format!("{other:?}"),
};
assert_eq!(program, "Recovered from: invalid input");

// The other two outcomes arrive the same way.
assert_eq!(outcome(tokio::spawn(crash())).await, Err(Stopped::Panicked("boom".into())));

let endless = tokio::spawn(forever());
endless.abort();
assert_eq!(outcome(endless).await, Err(Stopped::Cancelled));
# }
```

A thread gives the same picture through `thread.join()`, without the cancelled case: a thread can't be cancelled from outside.

## Putting a panic back

A boundary that caught a panic it has no business handling passes it on with `resume_unwind`. The panic carries on as if it had never been caught, and the panic hook doesn't report it a second time.

```rust
# async fn crash() -> u32 { panic!("boom") }
/// Wait for a task. If it panicked, so do we.
async fn finish(task: tokio::task::JoinHandle<u32>) -> Option<u32> {
    match task.await {
        Ok(value) => Some(value),
        Err(stopped) if stopped.is_panic() => std::panic::resume_unwind(stopped.into_panic()),
        Err(_cancelled) => None,
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# std::panic::set_hook(Box::new(|_| {}));
// One boundary passes the panic on, and the next one out sees it.
let outer = tokio::spawn(finish(tokio::spawn(crash()))).await;
assert!(outer.unwrap_err().is_panic());
# }
```

This is the default to reach for. A helper that joins tasks for its caller shouldn't decide that a panic is fine. It hands the panic to its caller, and the boundary that knows what to do decides.

## Rules

- **Ordinary code handles expected errors only.** It never sees a panic, and doesn't try to.
- **A supervisor handles all three outcomes**, with one `match` that has an arm for each.
- **A boundary that isn't the one to decide passes a panic on** with `resume_unwind`.
- **A task being cancelled isn't a failure.** Don't report it as one.
