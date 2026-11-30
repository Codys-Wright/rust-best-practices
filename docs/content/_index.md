+++
title = "Rust Style Guide"
+++

# Rust Style Guide

How we write Rust at FastTrackStudios. Each page covers one topic: the pattern we use, why we use it, and the rule to follow. We compare against [Effect](https://effect.website/docs/v4/getting-started/), because its developer experience is the bar we hold ourselves to, so most pages show Effect's version of an idea next to ours.

```ts
const recovered = request.pipe(
  Effect.catchTag("NetworkError", (error) =>
    Effect.succeed(`cached after ${error.status}`),
  ),
)
```

```rust
# #[derive(Debug)] pub struct NetworkError { pub status: u16 }
# #[derive(Debug)] pub struct ValidationError { pub field: String }
# #[derive(Debug)] pub enum RequestError { Network(NetworkError), Validation(ValidationError) }
# fn request() -> Result<String, RequestError> { Err(RequestError::Network(NetworkError { status: 503 })) }
# fn main() {
let recovered: Result<String, ValidationError> = match request() {
    Ok(body) => Ok(body),
    Err(RequestError::Network(error)) => Ok(format!("cached after {}", error.status)),
    Err(RequestError::Validation(error)) => Err(error),
};
# assert_eq!(recovered.unwrap(), "cached after 503");
# }
```

## Topics

The guide grows one topic at a time. The first sections follow the order of Effect's docs; the rest are our own.

- [Getting Started](/getting-started/): the crate layout everything else assumes, and why builds depend on it.
- [Error Management](/error-management/): what an error is, how to create, combine, recover from and show one.
- [Requirements Management](/requirements-management/): services, what they need, and how they're built.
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
