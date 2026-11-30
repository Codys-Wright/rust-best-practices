+++
title = "Tracking Tasks"
weight = 7
+++

A task started with `tokio::spawn` and never looked at again is invisible. Nobody knows whether it's still running, whether it failed, or how many like it there are. A panic inside it disappears.

So background tasks are **owned**: whoever starts them keeps them in a `JoinSet`, which knows how many are running, hands back each result as it finishes, and stops them all when it's dropped.

```rust
use tokio::task::JoinSet;
use tracing::Instrument;

#[derive(Debug, thiserror::Error)]
#[error("peer {peer} sent something that isn't a frame")]
struct BadFrame {
    peer: u64,
}

/// One connection. Its span says which peer.
#[tracing::instrument(skip_all, fields(peer))]
async fn serve(peer: u64) -> Result<u64, BadFrame> {
    tokio::task::yield_now().await;
    if peer == 3 { Err(BadFrame { peer }) } else { Ok(peer) }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let mut connections = JoinSet::new();
for peer in 1..=4 {
    // `.in_current_span()` keeps the task inside whoever started it.
    connections.spawn(serve(peer).in_current_span());
}

// How many are running is always known, and it's a metric.
tracing::info!(gauge.connections_serving = connections.len() as u64, "serving");
assert_eq!(connections.len(), 4);

// Every task's end is seen: a result, an error, or a panic.
let (mut served, mut failed) = (Vec::new(), Vec::new());
while let Some(ended) = connections.join_next().await {
    match ended {
        Ok(Ok(peer)) => served.push(peer),
        Ok(Err(error)) => failed.push(error.to_string()),
        Err(crashed) => tracing::error!(error = %crashed, "a connection task panicked"),
    }
}
# served.sort();
assert_eq!(served, [1, 2, 4]);
assert_eq!(failed, ["peer 3 sent something that isn't a frame"]);
# }
```

What that gives you:

- **A count.** `connections.len()`, reported as a gauge.
- **Every ending.** `join_next` returns each task's result, including a panic (as an `Err` whose `is_panic()` is true; see [Unexpected Errors](/error-management/unexpected-errors/)).
- **No leaks.** Dropping the `JoinSet` cancels whatever is still running. A task can't outlive what started it.
- **One trace.** With `.in_current_span()` the tasks are children of the span that spawned them (see [Tracing](/observability/tracing/#async-code-and-spawned-tasks)).

## One task per key

To stop or replace one particular task later (the task for *this* peer, *this* file), keep its handle by key next to the set:

```rust
use std::collections::HashMap;

use tokio::task::{AbortHandle, JoinSet};

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let mut tasks = JoinSet::new();
let mut by_peer: HashMap<u64, AbortHandle> = HashMap::new();

for peer in [7, 8] {
    let handle = tasks.spawn(async move {
        std::future::pending::<()>().await; // serves this peer until told to stop
        peer
    });
    by_peer.insert(peer, handle);
}

// Peer 7 left: stop its task, and only its task.
if let Some(handle) = by_peer.remove(&7) {
    handle.abort();
}
let ended = tasks.join_next().await.expect("one task ended");
assert!(ended.unwrap_err().is_cancelled());
assert_eq!(tasks.len(), 1);
# }
```

## When a detached task is right

`tokio::spawn` with the handle thrown away is for work that truly belongs to the whole process, such as a pump that runs until exit. It still gets a span, and it still logs how it ended:

```rust
use tracing::Instrument;

async fn pump() -> Result<(), std::io::Error> {
    Ok(())
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let running = tokio::spawn(
    async {
        if let Err(error) = pump().await {
            tracing::error!(%error, "the pump stopped");
        }
    }
    .instrument(tracing::info_span!("pump")),
);
# running.await.unwrap();
# }
```

## Rules

- **A task that belongs to something is kept in that thing's `JoinSet`.**
- **Every task's ending is looked at.** A task that can fail logs its failure; a panic is never silent.
- **How many are running is a gauge.**
- **Spawned futures get `.in_current_span()` or `.instrument(span)`.**
- **A detached `tokio::spawn` is for process-long work only**, and it has a span and logs how it ended.
