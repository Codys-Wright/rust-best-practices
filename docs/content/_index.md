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

The guide grows one topic at a time, in the order of Effect's docs.

- [Error Management](/error-management/): what an error is, how to create, combine, recover from and show one.

## Every example is tested

Every Rust example here is a complete program. Setup is folded away, and **Show the full program** expands it. `cargo test --doc` in `docs/tests` compiles and runs each one, folded lines included, and checks that examples marked as not compiling really don't. An example that drifts from the code it describes fails the build.

```sh
ddc serve                                                  # this site, with live reload
cargo test --doc --manifest-path docs/tests/Cargo.toml     # every Rust example on it
```
