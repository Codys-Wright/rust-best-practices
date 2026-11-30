+++
title = "Tracing a Service"
weight = 8
+++

Every call to a service should be a span: what was called, how long it took, and the error if it failed. Writing `#[tracing::instrument]` on every method of every implementation is the kind of rule that gets followed in the first implementation and forgotten in the third.

So nobody writes it. A service is wrapped in `architect::Traced` once, where the app is built, and every call through it has a span.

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
#     let subscriber = tracing_subscriber::fmt()
#         .with_writer(move || Sink(sink.clone()))
#         .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE)
#         .with_ansi(false).without_time().with_target(false).finish();
#     tracing::subscriber::with_default(subscriber, work);
#     String::from_utf8(text.lock().unwrap().clone()).unwrap()
# }
use architect::Traced;

#[derive(Debug, PartialEq, thiserror::Error)]
#[error("no song {0}")]
pub struct NotFound(pub u64);

#[architect::service]
pub trait Library {
    /// Named for what it is to a person, with the argument worth seeing.
    #[traced(name = "rename", record(id))]
    fn rename(&self, id: u64, title: &str) -> Result<(), NotFound>;

    fn save(&self) -> Result<(), NotFound>;

    /// Called every frame: no span.
    #[traced(skip)]
    fn count(&self) -> usize;
}

/// An implementation. No tracing code in it.
pub struct OneSong;

impl Library for OneSong {
    fn rename(&self, id: u64, _title: &str) -> Result<(), NotFound> {
        if id == 1 { Ok(()) } else { Err(NotFound(id)) }
    }
    fn save(&self) -> Result<(), NotFound> {
        Ok(())
    }
    fn count(&self) -> usize {
        1
    }
}

# fn main() {
// Where the app is built.
let library: LibraryRef = Arc::new(Traced(OneSong));

# let log = logged(|| {
library.rename(1, "Stille Nacht").unwrap();
let _refused = library.rename(9, "x");
library.save().unwrap();
library.count();
# });
# assert!(log.contains("rename{id=1}: close"), "{log}");
# assert!(log.contains("rename{id=9}: failed error=no song 9"), "{log}");
# assert!(log.contains("Library::save: close"), "{log}");
# assert!(!log.contains("count"), "{log}");
# }
```

What that prints, one line as each span closes:

```text
 INFO rename{id=1}: close
ERROR rename{id=9}: failed error=no song 9
 INFO rename{id=9}: close
 INFO Library::save: close
```

That's the example's real output (with timestamps turned off), and the page's test asserts each line. `count` isn't there: it's marked `skip`.

## What each call gets

| | |
|---|---|
| **A span** | named `Trait::method`, at info level, with no arguments recorded |
| **The error** | when the method returns `Err`, an error event inside the span, with the error's `Display` text. An error type with no `Display` is still recorded, without text |
| **Async** | the span covers the whole future, across every `.await` |
| **A [subscription](/services/subscriptions/)** | the span covers subscribing, not each item |

And three ways to change that, on the method in the trait:

| | Use it for |
|---|---|
| `#[traced(skip)]` | getters called many times a second. A span per call would bury everything else |
| `#[traced(name = "…")]` | a call a person thinks of by another name. daw-lite's `execute` is the span `action` |
| `#[traced(record(arg, …))]` | arguments worth seeing in the trace. They're recorded with `Debug`, so only list small ones |

Arguments aren't recorded unless listed, on purpose. A span that printed every argument would log a whole timeline on each edit, and one day a password.

## It costs nothing unless it's used

`Traced<T>` is a plain wrapper: the call inside is static dispatch, with no box. When nobody is listening for spans, a call through it allocates nothing. (That's a test in `architect`: `with_nobody_listening_a_traced_call_allocates_nothing`, 1,000 calls, zero allocations.) Code that doesn't wrap its service pays nothing at all.

The implementations stay free of `tracing`. That matters for [builds](/getting-started/builds/) as much as for reading: an implementation crate that doesn't depend on a tracing setup doesn't rebuild when the setup changes.

## The real one

The transport's contract says how its calls should be traced:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
#[traced(name = "action", record(action))]
fn execute(&self, action: TransportAction) -> Result<(), TransportError>;

/// The latest state.
#[traced(skip)]
fn state(&self) -> TransportState;
```

The assembly wraps each controller as it hands it to the apps:

```rust,ignore
// examples/daw-lite/apps/assembly/src/lib.rs
Engine { transport: Arc::new(Traced(transport)), playback: Arc::new(Traced(clips)), meters: meters.into_vec(), midi_sent }
```

And every action, from the UI, the CLI, HTTP or an agent, is in the engine's log and its traces, whoever sent it (`daw do play` twice, then a seek past the end):

```text
 INFO action{action=Play}: close time.busy=6.02µs time.idle=8.52µs
ERROR action{action=Play}: failed error=already playing
ERROR action{action=Seek { beats: 999.0 }}: failed error=beat 999 is outside the song (0 to 64)
```

## Turning it on

`Traced` needs `architect`'s `tracing` feature, and only the crate that does the wrapping asks for it:

```toml
# examples/daw-lite/apps/assembly/Cargo.toml
architect = { workspace = true, features = ["rt", "tracing"] }
```

Contract crates ask for no features. A build with no assembly in it (the browser UI) has no tracing code in it at all.

## What still gets `#[tracing::instrument]`

Free functions that aren't behind a service: something that reads a file, a request handler, a function you've wondered about the speed of. [Tracing](/observability/tracing/) covers those. And never anything on a real-time thread (see [Observing a Real-time Thread](/observability/real-time/)).

## Rules

- **Wrap each service in `Traced` where the app is built.** Implementations contain no tracing code.
- **`#[traced(skip)]` on anything called many times a second.**
- **Record an argument only by naming it**, and only small ones.
- **A span's name is what a person would call the thing**: `action`, not `Transport::execute`, when that's clearer.
- **`#[tracing::instrument]` is for free functions**, not service methods.
