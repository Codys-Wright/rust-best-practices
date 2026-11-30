+++
title = "Rust Style Guide"
+++

# Rust Style Guide

How we write Rust at FastTrackStudios. Each page covers one topic: the pattern we use, why we use it, and the rules to follow.

```rust
/// A service is a trait…
pub trait Songs: Send + Sync {
    fn title(&self, id: u64) -> Result<String, SongError>;
}

/// …its errors are a type…
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SongError {
    #[error("no song with id {0}")]
    NotFound(u64),
}

/// …and code that needs it says so in its parameters.
pub fn heading(songs: &dyn Songs, id: u64) -> Result<String, SongError> {
    Ok(songs.title(id)?.to_uppercase())
}
# struct OneSong;
# impl Songs for OneSong {
#     fn title(&self, id: u64) -> Result<String, SongError> {
#         if id == 1 { Ok("Intro".into()) } else { Err(SongError::NotFound(id)) }
#     }
# }
# fn main() {
# assert_eq!(heading(&OneSong, 1), Ok("INTRO".into()));
# assert_eq!(heading(&OneSong, 2), Err(SongError::NotFound(2)));
# }
```

## Topics

- [Getting Started](/getting-started/): the crate layout everything else assumes, and why builds depend on it.
- [Error Management](/error-management/): the two kinds of error, and how to create, combine, recover from and show one.
- [Services](/services/): defining a service, what it needs, and how the app builds them all in one place.
- [Observability](/observability/): logs, traces and metrics, so every claim about the code can be measured.
- [Testing](/testing/): what each kind of crate owes, conformance tests, porting tests first, and keeping it all fast.
- [Real-time](/real-time/): code with a deadline, and getting its state to a UI, OSC and MIDI without polling.
- [Actions](/actions/): one list of everything the app can do, run the same way by the UI, the CLI and an agent.
- [State](/state/): the kinds of state (Document, Presence, Room, Device and the rest), and how undo works.
- [Collaboration](/collaboration/): local-first documents that sync live, and how devices reach each other.

## Every example is tested

Every Rust example here is a complete program. Setup is folded away, and **Show the full program** expands it. `cargo test --doc` in `docs/tests` compiles and runs each one, folded lines included, and checks that examples marked as not compiling really don't. An example that drifts from the code it describes fails the build. Excerpts quoted from an example app name their file, and are compiled and tested by that app.

```sh
ddc serve                                                  # this site, with live reload
cargo test --doc --manifest-path docs/tests/Cargo.toml     # every Rust example on it
```
