+++
title = "Expected Errors"
description = "Create, track, expose, and recover from typed errors."
weight = 1
+++

Expected errors are the failures that belong to the domain: bad input, a missing record, a refused request. In Rust they're the `E` in `Result<T, E>`. The type tells the caller which failures can happen, and the caller decides which to recover from.

```rust
# use std::sync::Arc;
# #[derive(Debug, thiserror::Error, PartialEq)]
# pub enum RepoError { #[error("no user with id {0}")] NotFound(u64) }
# pub trait UserRepo: Send + Sync { fn get(&self, id: u64) -> Result<String, RepoError>; }
# pub struct Deps { pub users: Arc<dyn UserRepo> }
//                       what it needs             success  error
//                       ▼                         ▼        ▼
pub fn display_name(deps: &Deps, id: u64) -> Result<String, RepoError> {
    let name = deps.users.get(id)?;
    Ok(name.to_uppercase())
}
# struct OneUser;
# impl UserRepo for OneUser { fn get(&self, id: u64) -> Result<String, RepoError> { if id == 1 { Ok("Alice".into()) } else { Err(RepoError::NotFound(id)) } } }
# fn main() {
# let deps = Deps { users: Arc::new(OneUser) };
# assert_eq!(display_name(&deps, 1), Ok("ALICE".into()));
# assert_eq!(display_name(&deps, 2), Err(RepoError::NotFound(2)));
# }
```

What the function needs are the services in `Deps` (see [Defining and Using a Service](/services/defining-services/)). This page is about the error type: `RepoError` here, which lives in the same contract crate as the `UserRepo` trait that returns it (see [Crate Layout](/getting-started/crate-layout/)).

> A few of the shortest examples below use `&str` as the error, to keep them short. Real code never does: an error is a type (see [Creating Expected Errors](#creating-expected-errors)).

> New here? [Two Kinds of Errors](/error-management/two-kinds-of-errors/) says which failures are expected errors at all. The rest are panics: see [Unexpected Errors](/error-management/unexpected-errors/).

## Creating Expected Errors

An error is a type deriving [`thiserror::Error`](https://docs.rs/thiserror), and a failure is `Err(error)`.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
#[error("no user with id {id}")]
pub struct UserNotFound {
    pub id: String,
}

pub fn find_user(id: &str) -> Result<String, UserNotFound> {
    if id == "1" {
        Ok("Alice".into())
    } else {
        Err(UserNotFound { id: id.into() })
    }
}

# fn main() {
assert_eq!(find_user("2"), Err(UserNotFound { id: "2".into() }));
# }
```

| You want to | Write |
|---|---|
| define an error | a struct (or enum variant) deriving `Debug` and `thiserror::Error` |
| fail with it | `Err(error)`, or `return Err(error)` |
| build it only when it's needed | `option.ok_or_else(\|\| UserNotFound { id })` |
| look at it | `result.unwrap_err()` in a test, `result.err()` otherwise |

**Our rules for an error type:**

- **It lives in the contract crate, next to the trait that returns it.** It's part of the service's contract: implementations produce it and callers match on it, and neither has to depend on the other to do so.
- **It's a type, never a string.** `Result<T, String>` and `Result<T, &str>` can't be matched on, only read.
- **It carries the data a caller needs** (`id`, `status`, `retry_after`), not a sentence with the data baked into it.
- **Its message is lowercase, without a trailing period, and says what failed**: `"no user with id {id}"`. It's shown inside other messages and logs.
- **It derives `PartialEq`** when its fields allow it, so tests can `assert_eq!` on the exact error. It derives `Clone` and `serde` too if it crosses to a client.

## Tracking Multiple Error Types

A function whose steps fail in different ways returns one error type that covers them all. Rust has no anonymous unions, so that type is an enum you write down once. Each variant says `#[from]`, and `?` converts each step's error into the enum on the way out.

```rust
# use thiserror::Error;
#[derive(Debug, Error)]
#[error("the id is not a number")]
pub struct InvalidInput;

#[derive(Debug, Error)]
#[error("no such user")]
pub struct UserNotFound;

/// InvalidInput | UserNotFound
#[derive(Debug, Error)]
pub enum LoadUserError {
    #[error(transparent)]
    InvalidInput(#[from] InvalidInput),
    #[error(transparent)]
    UserNotFound(#[from] UserNotFound),
}

# fn validate(raw: &str) -> Result<u64, InvalidInput> { raw.parse().map_err(|_| InvalidInput) }
# fn load_user(id: u64) -> Result<String, UserNotFound> { if id == 1 { Ok("Alice".into()) } else { Err(UserNotFound) } }
pub fn program(raw: &str) -> Result<String, LoadUserError> {
    let id = validate(raw)?;
    Ok(load_user(id)?)
}

# fn main() {
assert!(matches!(program("one"), Err(LoadUserError::InvalidInput(_))));
assert!(matches!(program("2"), Err(LoadUserError::UserNotFound(_))));
assert_eq!(program("1").unwrap(), "Alice");
# }
```

It stops at the first failure: `?` returns early, and later steps don't run.

> **What the enum buys.** It's a few lines per boundary. In return, a `match` on it is checked for completeness, so adding a variant is a compile error at every caller that handles each case, rather than a case that silently goes unhandled.
>
> **Our rule:** one error enum per operation whose callers handle its variants differently, one per service otherwise, in the service's contract crate. `eyre::Report`, `anyhow::Error` and `Box<dyn Error>` are for binaries, tests and scripts, where errors are only reported, never in a library's or service's signature.

## Errors Are Values

An error is already a value: leave out the `?` and you hold the `Result`.

```rust
# fn fetch() -> Result<String, &'static str> { Err("unavailable") }
# fn main() {
let result = fetch();

let message = match result {
    Ok(value) => format!("success: {value}"),
    Err(error) => format!("failure: {error}"),
};
assert_eq!(message, "failure: unavailable");
# }
```

A `Result` holds expected failures only. A panic isn't in it: it unwinds past it.

### Dropping the error

`.ok()` drops the error and keeps only whether there was a value.

```rust
# fn main() {
let found: Result<u32, &str> = Ok(1);
let failed: Result<u32, &str> = Err("unavailable");

assert_eq!(found.ok(), Some(1));
assert_eq!(failed.ok(), None);
# }
```

Use `.ok()` only when every failure really means "nothing there". Better still, say so in the signature: when absence is normal, return `Option<T>` (`find_user`), and keep `Result` for when it's a failure (`get_user` returning `NotFound`).

## Recovering from Every Error

`unwrap_or_else` recovers from any error when recovery can't fail, and `or_else` when it can.

```rust
# fn fetch() -> Result<String, &'static str> { Err("unavailable") }
# fn fetch_from_cache() -> Result<String, &'static str> { Ok("cached".into()) }
# fn main() {
let value = fetch().unwrap_or_else(|error| format!("recovered: {error}"));
assert_eq!(value, "recovered: unavailable");

// Recovery that can fail too: the result is still a Result.
let value = fetch().or_else(|_| fetch_from_cache());
assert_eq!(value, Ok("cached".into()));
# }
```

Panics aren't caught here. See [Fallback](/error-management/fallback/) for when a blanket recovery like this is the wrong thing.

## Recovering from Selected Errors

### One variant

A `match` handles one variant and passes the rest on. The function's return type then names only the errors that are left.

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
#[error("network request failed with status {status}")]
pub struct NetworkError {
    pub status: u16,
}

#[derive(Debug, Error, PartialEq)]
#[error("{field} is invalid")]
pub struct ValidationError {
    pub field: String,
}

#[derive(Debug, Error)]
pub enum RequestError {
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

# fn request() -> Result<String, RequestError> { Err(NetworkError { status: 503 }.into()) }
// Result<String, ValidationError>
fn recovered() -> Result<String, ValidationError> {
    match request() {
        Ok(body) => Ok(body),
        Err(RequestError::Network(error)) => Ok(format!("cached after {}", error.status)),
        Err(RequestError::Validation(error)) => Err(error),
    }
}

# fn main() {
assert_eq!(recovered(), Ok("cached after 503".into()));
# }
```

Several variants that share one handler are an or-pattern: `Err(RequestError::Network(_) | RequestError::Timeout(_)) => …`.

The compiler checks that every variant is handled. Leave one out and it doesn't compile:

```rust,compile_fail,E0004
# #[derive(Debug)] pub struct NetworkError { pub status: u16 }
# #[derive(Debug)] pub struct ValidationError { pub field: String }
# #[derive(Debug)] pub enum RequestError { Network(NetworkError), Validation(ValidationError) }
# fn request() -> Result<String, RequestError> { Err(RequestError::Network(NetworkError { status: 503 })) }
fn recovered() -> Result<String, ValidationError> {
    match request() {
        Ok(body) => Ok(body),
        Err(RequestError::Network(error)) => Ok(format!("cached after {}", error.status)),
        // error[E0004]: non-exhaustive patterns: `Err(RequestError::Validation(_))` not covered
    }
}
# fn main() {}
```

### Every variant

Handling every variant is the same `match`, with one arm each. No error type is left.

```rust
# #[derive(Debug)] pub struct NetworkError { pub status: u16 }
# #[derive(Debug)] pub struct ValidationError { pub field: String }
# #[derive(Debug)] pub enum RequestError { Network(NetworkError), Validation(ValidationError) }
# fn request() -> Result<String, RequestError> { Err(RequestError::Validation(ValidationError { field: "email".into() })) }
# fn main() {
let recovered = match request() {
    Ok(body) => body,
    Err(RequestError::Network(error)) => format!("network: {}", error.status),
    Err(RequestError::Validation(error)) => format!("invalid: {}", error.field),
};
assert_eq!(recovered, "invalid: email");
# }
```

### By a condition

To choose errors by a condition, use a pattern, or a guard with `if`.

```rust
# fn main() {
let response: Result<&str, u16> = Err(404);

let program = match response {
    Err(404) => Ok("not found"),
    Err(status) if status >= 500 => Ok("try again later"),
    other => other,
};
assert_eq!(program, Ok("not found"));
# }
```

`other => other` passes every unmatched case through unchanged.

### Questions asked of an error

When the same choice is made in several places, it lives on the error type, as methods: `is_*` to ask, `into_*` to split one variant out.

```rust
# #[derive(Debug)] pub struct NetworkError { pub status: u16 }
# #[derive(Debug)] pub struct ValidationError { pub field: String }
# #[derive(Debug)] pub enum RequestError { Network(NetworkError), Validation(ValidationError) }
impl RequestError {
    /// Worth retrying: the server or the network, not the request.
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Network(error) if error.status >= 500)
    }

    /// The network failure on its own, or the error unchanged.
    pub fn into_network(self) -> Result<NetworkError, Self> {
        match self {
            Self::Network(error) => Ok(error),
            other => Err(other),
        }
    }
}

# fn task() -> Result<String, RequestError> { Err(RequestError::Network(NetworkError { status: 503 })) }
# fn main() {
let program = task().or_else(|error| match error.into_network() {
    Ok(_network) => Ok("using cache".to_string()),
    Err(rest) => Err(rest),
});
assert_eq!(program.unwrap(), "using cache");
# assert!(RequestError::Network(NetworkError { status: 503 }).is_transient());
# }
```

**Our rule:** when callers keep asking the same question of an error ("is it transient?", "is it the user's fault?"), answer it once, as a method on the error type. Matching on its variants is then only needed where the details matter.

## Errors That Wrap a Reason

Some errors wrap a reason: an `ApiError` that is a rate limit or a quota. The reason is an enum inside the error, and a nested pattern reaches it.

```rust
# use thiserror::Error;
#[derive(Debug, Error)]
pub enum ApiReason {
    #[error("rate limited, retry after {retry_after}s")]
    RateLimit { retry_after: u32 },
    #[error("quota exceeded")]
    QuotaExceeded,
}

#[derive(Debug, Error)]
#[error("the API refused the request")]
pub struct ApiError {
    #[source]
    pub reason: ApiReason,
}

# fn request() -> Result<String, ApiError> { Err(ApiError { reason: ApiReason::RateLimit { retry_after: 30 } }) }
# fn main() {
let program = match request() {
    Err(ApiError { reason: ApiReason::RateLimit { retry_after } }) => {
        Ok(format!("retry after {retry_after}s"))
    }
    other => other,
};
assert_eq!(program.unwrap(), "retry after 30s");
# }
```

To replace the error with its reason, use `.map_err(|error| error.reason)`.

`#[source]` makes the reason the error's *source*, the next link in its chain. A report (`eyre`, a log line, the UI's details view) then prints both: "the API refused the request: rate limited, retry after 30s". So the outer message doesn't repeat the inner one. **Our rule:** an error either includes its cause in its message or exposes it as `#[source]`, never both, or the report says it twice.

## Where next

- Recovering with something else: [Fallback](/error-management/fallback/), [Retrying](/error-management/retrying/), [Timing Out](/error-management/timing-out/).
- Changing or watching an error on its way past: [Changing and Inspecting Errors](/error-management/changing-and-inspecting-errors/).
- More than one error: [Error Accumulation](/error-management/error-accumulation/), [Parallel Errors](/error-management/parallel-errors/).
- Errors a person has to see: [Showing Errors in the UI](/error-management/showing-errors-in-the-ui/).
