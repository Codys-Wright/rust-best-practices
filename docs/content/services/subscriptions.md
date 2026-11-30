+++
title = "Subscriptions"
weight = 5
+++

Some of what a service offers isn't an answer, it's a feed: the transport's state now and after every change, the songs as they're added. A method for that returns a **subscription**: a stream the caller keeps.

```rust
use std::sync::Arc;

use architect::Subscription;
use tokio::sync::watch;
use tokio_stream::{StreamExt, wrappers::WatchStream};

#[architect::service]
pub trait Tempo {
    /// The tempo now, then again each time it changes.
    fn tempos(&self) -> Subscription<u32>;
    fn set(&self, bpm: u32);
}

pub struct Metronome(watch::Sender<u32>);

impl Tempo for Metronome {
    fn tempos(&self) -> Subscription<u32> {
        Box::pin(WatchStream::new(self.0.subscribe()))
    }
    fn set(&self, bpm: u32) {
        self.0.send_replace(bpm);
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let tempo: TempoRef = Arc::new(Metronome(watch::channel(120).0));

// The subscription owns what it needs, so a task can take it away.
let mut tempos = tempo.tempos();
let listener = tokio::spawn(async move {
    let mut latest = 0;
    while let Some(bpm) = tempos.next().await {
        latest = bpm;
        if bpm == 90 {
            break;
        }
    }
    latest
});

tempo.set(90);
assert_eq!(listener.await.unwrap(), 90);
# }
```

`Subscription<T>` is a boxed stream that borrows nothing: `Pin<Box<dyn Stream<Item = T> + Send>>`. Whoever subscribes can move it into a task, return it from a request handler, or hold it in a struct.

## Why it's a box

A method can also return `impl Stream<Item = T> + Send`, which allocates nothing. But that stream borrows the service it came from, so it can't outlive the call that made it:

```rust,compile_fail
use architect::Stream;

#[architect::service]
pub trait Tempo {
    fn tempos(&self) -> impl Stream<Item = u32> + Send;
}

/// What a request handler has to do: hand the stream back.
fn listen(tempo: TempoRef) -> impl Stream<Item = u32> {
    tempo.tempos()
    // error[E0597]: `tempo` does not live long enough
}
# fn main() {}
```

That's exactly what a subscription is for, so it's the wrong tool. We tried the two ways round it:

| | What it costs |
|---|---|
| `+ 'static` on the trait's stream | doesn't help: the compiler still treats the stream as borrowing `self` |
| `+ use<>` on the trait's stream | works, but every implementation must then write `+ 'static + use<>` too, and the error when one forgets is hard to read |
| a boxed stream | one allocation when someone subscribes |

Subscribing happens a few times in a program's life. One allocation there costs nothing, and the signature is one anyone can read.

## The real one

daw-lite's transport offers its state this way, and the engine's `/state` route is the stream handed straight to the response:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
/// The state now, then again each time it changes. Nobody polls.
fn states(&self) -> architect::Subscription<TransportState>;
```

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
async fn state(State(transport): State<TransportRef>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let updates = transport.states().map(move |state| {
        Ok(Event::default().json_data(Update { state, now: transport.now() }).expect("an update is plain numbers, which always encode as JSON"))
    });
    Sse::new(updates).keep_alive(KeepAlive::default())
}
```

The implementation is one line over the `watch` channel the transport already has:

```rust,ignore
// examples/daw-lite/crates/transport-engine/src/lib.rs
fn states(&self) -> architect::Subscription<TransportState> {
    Box::pin(WatchStream::new(self.subscribe_state()))
}
```

## Say what the first item is

A subscriber needs to know whether it gets the value as it is now, or only changes from here on. Put it in the method's doc comment. Ours say "now, then each change", because a subscriber that only wants changes can skip one item, and a subscriber that wanted the current value and didn't get it has a bug that shows up as a blank screen.

```rust,ignore
// examples/daw-lite/apps/server/src/main.rs
// The first item is the state as it is now, which was just sent.
let mut transport = clock.states().skip(1);
```

## Rules

- **A feed is a method that returns `architect::Subscription<T>`**: owned, boxed, `Send`.
- **`impl Stream` is for a stream consumed where it's made.** It borrows the service.
- **The doc comment says what the first item is.** Prefer "the value now, then each change".
- **Its arguments are owned.** The stream outlives the call.
- **In a `#[service(local)]`, use `LocalSubscription<T>`**: nothing has to be `Send`.
