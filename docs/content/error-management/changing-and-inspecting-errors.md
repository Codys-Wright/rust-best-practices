+++
title = "Changing and Inspecting Errors"
weight = 9
+++

These change or look at an error on its way past, without recovering from it. In Rust they're methods on `Result`.

| You want to | Use |
|---|---|
| turn one error into another | `?` with `#[from]`, or `map_err` |
| change the value and the error | `map` then `map_err` |
| make a value that fails a check an error | `if … { return Err(…) }` |
| make a missing value an error | `ok_or` |
| look at an error as it passes | `inspect_err` |
| take whichever side is there | `let (Ok(x) \| Err(x)) = result;` |
| assert on an error in a test | `unwrap_err()` |

## Changing the error

`map_err` changes the error and leaves a success alone.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
#[error("couldn't read song {id}: {reason}")]
pub struct ReadError {
    pub id: u64,
    pub reason: String,
}

# fn read(_id: u64) -> Result<String, &'static str> { Err("unavailable") }
fn song(id: u64) -> Result<String, ReadError> {
    read(id).map_err(|reason| ReadError { id, reason: reason.into() })
}

# fn main() {
assert_eq!(song(7).unwrap_err().to_string(), "couldn't read song 7: unavailable");
# }
```

Most conversions need no code at all: a `#[from]` variant and `?` do it (see [Tracking Multiple Error Types](/error-management/expected-errors/#tracking-multiple-error-types)). Write `map_err` when the new error needs something the old one doesn't have, like the `id` above. The lower layer knew what went wrong. Only this layer knows which song it was about.

### Changing both sides

To change the value and the error, use the two methods one after the other.

```rust
# fn main() {
let program: Result<u32, &str> = Ok(2);

let both = program.map(|value| value * 2).map_err(|message| message.to_uppercase());

assert_eq!(both, Ok(4));
# }
```

## Turning a value into an error

A success that fails a check becomes an error: write the check and return early.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
#[error("expected a non-negative number, got {0}")]
pub struct Negative(i32);

# fn measure() -> Result<i32, Negative> { Ok(-1) }
fn program() -> Result<i32, Negative> {
    let value = measure()?;
    if value < 0 {
        return Err(Negative(value));
    }
    Ok(value)
}

# fn main() {
assert_eq!(program(), Err(Negative(-1)));
# }
```

A value that may be missing is an `Option`, and `ok_or` turns the missing case into an error.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
#[error("nobody is signed in")]
pub struct Unauthorized;

pub struct User {
    pub name: String,
}

# fn signed_in() -> Option<User> { Some(User { name: "Alice".into() }) }
fn name() -> Result<String, Unauthorized> {
    let user = signed_in().ok_or(Unauthorized)?;
    Ok(user.name)
}

# fn main() {
assert_eq!(name(), Ok("Alice".into()));
# }
```

## Looking at an error as it passes

`inspect_err` looks at an error and passes it on unchanged.

```rust
# fn request() -> Result<String, &'static str> { Err("NetworkError") }
# fn main() {
let mut observed = Vec::new();

let program = request().inspect_err(|error| observed.push(*error));

assert_eq!(program, Err("NetworkError"));
assert_eq!(observed, ["NetworkError"]);
# }
```

To look at one variant only, use a pattern inside the closure.

```rust
# #[derive(Debug, PartialEq)]
# pub enum RequestError { Network { status: u16 }, Validation { field: String } }
# fn request() -> Result<String, RequestError> { Err(RequestError::Network { status: 503 }) }
# fn main() {
let mut observed = Vec::new();

let program = request().inspect_err(|error| {
    if let RequestError::Network { status } = error {
        observed.push(*status);
    }
});

assert_eq!(program, Err(RequestError::Network { status: 503 }));
assert_eq!(observed, [503]);
# }
```

A `Result` never carries a panic, so `inspect_err` never sees one. The one place that sees every panic is the panic hook (see [Reporting every panic](/error-management/unexpected-errors/#reporting-every-panic)).

### Log an error once

`inspect_err` is mostly used for logging, and the easy mistake is to log at every layer an error passes through. One failed request then shows up five times, and it reads like five failures.

**Our rule: an error is logged once, by whoever handles it** (recovers from it, shows it, or gives up on it). Code that passes it on with `?` adds context to the *value* (`map_err`, `#[from]`, `wrap_err`) and logs nothing.

A service's own methods are the exception that isn't one: `#[tracing::instrument(err)]` on a method records the error on that method's span. It's part of the same trace as the caller's, not a separate log line.

## Merging the error into the success

When both sides have the same type, and either is a fine answer, one pattern takes whichever is there.

```rust
# fn main() {
let program: Result<u32, u32> = Err(1);

let (Ok(merged) | Err(merged)) = program;

assert_eq!(merged, 1);
# }
```

`slice.binary_search` is the classic case: `Ok(index)` where the item is, `Err(index)` where it would go.

## Getting at the error in a test

Tests that assert on an error use `unwrap_err()`.

```rust
# fn main() {
let program: Result<u32, &str> = Err("unavailable");

assert_eq!(program.unwrap_err(), "unavailable");
# }
```

Outside tests, `.err()` gives the error as an `Option`.

## Rules

- **`?` and `#[from]` convert errors.** `map_err` is for adding what only this layer knows.
- **Context goes into the error value, as data**: the id, the path, the endpoint.
- **An error is logged once, where it's handled.** Not at every `?` on the way.
- **A missing value becomes an error with `ok_or`**, at the point where missing stops being acceptable.
