+++
title = "Expected Errors"
description = "Create, track, expose, and recover from typed errors."
weight = 1
+++

Expected errors are the failures that belong to the domain: bad input, a missing record, a refused request. In Rust they're the `E` in `Result<T, E>`. Effect puts them in the error channel of `Effect<Success, Error, Requirements>`. Either way the type tells the caller which failures can happen, and the caller decides which to recover from.

```ts
         ┌─── Success type
         │        ┌─── Error type
         │        │      ┌─── Requirements
         ▼        ▼      ▼
Effect<Success, Error, Requirements>
```

```rust
# use std::sync::Arc;
# #[derive(Debug, thiserror::Error, PartialEq)]
# pub enum RepoError { #[error("no user with id {0}")] NotFound(u64) }
# pub trait UserRepo: Send + Sync { fn get(&self, id: u64) -> Result<String, RepoError>; }
# pub struct Deps { pub users: Arc<dyn UserRepo> }
//                       requirements              success  error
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

The requirements are the services in `Deps` (see [Managing Services](/requirements-management/services/)). This page is about the error type: `RepoError` here, which lives in the same contract crate as the `UserRepo` trait that returns it (see [Crate Layout](/getting-started/crate-layout/)).

> Effect's examples often fail with plain strings. Some examples here mirror that with `&str` to stay comparable. Real code never does: an error is a type (see [Creating Expected Errors](#creating-expected-errors)).

## Creating Expected Errors

Effect builds a failure with `Effect.fail(error)` and defines the error as a class with `Data.TaggedError`. In Rust the error is a type deriving [`thiserror::Error`](https://docs.rs/thiserror), and a failure is `Err(error)`.

```ts
import { Data, Effect } from "effect"

class UserNotFound extends Data.TaggedError("UserNotFound")<{
  readonly id: string
}> {}

const findUser = (id: string): Effect.Effect<string, UserNotFound> =>
  id === "1" ? Effect.succeed("Alice") : Effect.fail(new UserNotFound({ id }))

Effect.runSync(Effect.flip(findUser("2")))._tag // => "UserNotFound"
```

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

| Effect | Rust |
|---|---|
| `Data.TaggedError("UserNotFound")` | a struct (or enum variant) deriving `Debug` and `thiserror::Error` |
| the `_tag` string | the type itself. Two errors can't share a name, and the compiler tells them apart |
| `Effect.fail(error)` | `Err(error)`, or `return Err(error)` |
| `Effect.failSync(() => error)` | build it lazily: `option.ok_or_else(\|\| UserNotFound { id })` |
| `Effect.flip` to look at the error | `result.unwrap_err()` in a test, `result.err()` otherwise |

**Our rules for an error type:**

- **It lives in the contract crate, next to the trait that returns it.** It's part of the service's contract: implementations produce it and callers match on it, and neither has to depend on the other to do so.
- **It's a type, never a string.** `Result<T, String>` and `Result<T, &str>` can't be matched on, only read.
- **It carries the data a caller needs** (`id`, `status`, `retry_after`), not a sentence with the data baked into it.
- **Its message is lowercase, without a trailing period, and says what failed**: `"no user with id {id}"`. It's shown inside other messages and logs.
- **It derives `PartialEq`** when its fields allow it, so tests can `assert_eq!` on the exact error. It derives `Clone` and `serde` too if it crosses to a client.

## Tracking Multiple Error Types

When Effect composes two effects with different error types, it infers their union.

```ts
import { Data, Effect } from "effect"

class InvalidInput extends Data.TaggedError("InvalidInput")<{}> {}
class UserNotFound extends Data.TaggedError("UserNotFound")<{}> {}

declare const validate: Effect.Effect<string, InvalidInput>
declare const loadUser: (id: string) => Effect.Effect<string, UserNotFound>

// Effect<string, InvalidInput | UserNotFound>
const program = Effect.gen(function* () {
  const id = yield* validate
  return yield* loadUser(id)
})
```

Rust has no anonymous unions, so the union is an enum you write down once. Each variant says `#[from]`, and `?` converts each step's error into the enum on the way out.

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

Both stop at the first failure: Effect doesn't evaluate later steps, and `?` returns early.

> **Where Rust differs.** Effect infers the union for free. In Rust you name it: one enum per boundary, a few lines each. In return, a `match` on it is checked for completeness, so adding a variant is a compile error at every caller that handles each case, rather than a case that silently goes unhandled.
>
> **Our rule:** one error enum per operation whose callers handle its variants differently, one per service otherwise, in the service's contract crate. `eyre::Report`, `anyhow::Error` and `Box<dyn Error>` are for binaries, tests and scripts, where errors are only reported, never in a library's or service's signature.

## Exposing Errors as Values

### result

Effect needs `Effect.result` to move the error into a value. In Rust the error is already a value: leave out the `?` and you hold the `Result`.

```ts
import { Effect, Result } from "effect"

const result = Effect.runSync(Effect.result(Effect.fail("unavailable")))

Result.match(result, {
  onFailure: (error) => `failure: ${error}`,
  onSuccess: (value) => `success: ${value}`,
}) // => "failure: unavailable"
```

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

Like `Effect.result`, a `Result` holds expected failures only. A panic isn't in it: it unwinds past it.

### option

`Effect.option` drops the error and keeps only whether there was a value. In Rust that's `.ok()`.

```ts
import { Effect, Option } from "effect"

Effect.runSync(Effect.option(Effect.succeed(1))) // => Option.some(1)
Effect.runSync(Effect.option(Effect.fail("unavailable"))) // => Option.none()
```

```rust
# fn main() {
let found: Result<u32, &str> = Ok(1);
let failed: Result<u32, &str> = Err("unavailable");

assert_eq!(found.ok(), Some(1));
assert_eq!(failed.ok(), None);
# }
```

Use `.ok()` only when every failure really means "nothing there". Better still, say so in the signature: when absence is normal, return `Option<T>` (`find_user`), and keep `Result` for when it's a failure (`get_user` returning `NotFound`).

## Catching Every Typed Error

`Effect.catch` recovers from every typed error. Rust's `unwrap_or_else` does the same when recovery can't fail, and `or_else` when it can.

```ts
import { Effect } from "effect"

const program = Effect.fail("unavailable").pipe(
  Effect.catch((error) => Effect.succeed(`recovered: ${error}`)),
)

Effect.runSync(program) // => "recovered: unavailable"
```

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

Effect's `catchEager` has no Rust counterpart because nothing is needed: a Rust closure runs immediately anyway. Panics aren't caught here either, as with `Effect.catch` and defects.

## Catching Selected Errors

### catchTag

`Effect.catchTag` handles one member of a union and removes it from the error type. In Rust that's a `match`, and the narrower type is the return type you write.

```ts
import { Data, Effect } from "effect"

class NetworkError extends Data.TaggedError("NetworkError")<{
  readonly status: number
}> {}

class ValidationError extends Data.TaggedError("ValidationError")<{
  readonly field: string
}> {}

const request: Effect.Effect<string, NetworkError | ValidationError> =
  Effect.fail(new NetworkError({ status: 503 }))

// Effect<string, ValidationError>
const recovered = request.pipe(
  Effect.catchTag("NetworkError", (error) =>
    Effect.succeed(`cached after ${error.status}`),
  ),
)

Effect.runSync(recovered) // => "cached after 503"
```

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

### catchTags

`Effect.catchTags` handles several tags with a table of handlers. In Rust that's the same `match`, with one arm each.

```ts
import { Data, Effect } from "effect"

class NetworkError extends Data.TaggedError("NetworkError")<{
  readonly status: number
}> {}

class ValidationError extends Data.TaggedError("ValidationError")<{
  readonly field: string
}> {}

const request: Effect.Effect<string, NetworkError | ValidationError> =
  Effect.fail(new ValidationError({ field: "email" }))

const recovered = request.pipe(
  Effect.catchTags({
    NetworkError: (error) => Effect.succeed(`network: ${error.status}`),
    ValidationError: (error) => Effect.succeed(`invalid: ${error.field}`),
  }),
)

Effect.runSync(recovered) // => "invalid: email"
```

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

### catchIf

`Effect.catchIf` selects errors with a predicate. In Rust that's a pattern, or a guard with `if`.

```ts
import { Effect } from "effect"

const program = Effect.fail(404).pipe(
  Effect.catchIf(
    (status) => status === 404,
    () => Effect.succeed("not found"),
  ),
)

Effect.runSync(program) // => "not found"
```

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

`other => other` passes every unmatched case through unchanged, as Effect does with the errors a predicate rejects.

### catchFilter

`Effect.catchFilter` uses reusable selection logic, and a narrowing filter removes the handled type. In Rust the reusable logic lives on the error type, as methods: `is_*` to ask, `into_*` to split one variant out.

```ts
import { Data, Effect, Filter } from "effect"

class NetworkError extends Data.TaggedError("NetworkError")<{}> {}
class ValidationError extends Data.TaggedError("ValidationError")<{}> {}

const task: Effect.Effect<string, NetworkError | ValidationError> = Effect.fail(
  new NetworkError(),
)

const program = task.pipe(
  Effect.catchFilter(Filter.tagged("NetworkError"), () =>
    Effect.succeed("using cache"),
  ),
)

Effect.runSync(program) // => "using cache"
```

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

## Catching Nested Error Reasons

Some errors wrap a reason: an `ApiError` that is a rate limit or a quota. Effect handles one reason with `catchReason`. In Rust the reason is an enum inside the error, and a nested pattern reaches it.

```ts
import { Data, Effect } from "effect"

class RateLimitError extends Data.TaggedError("RateLimitError")<{
  readonly retryAfter: number
}> {}

class QuotaExceededError extends Data.TaggedError("QuotaExceededError")<{}> {}

class ApiError extends Data.TaggedError("ApiError")<{
  readonly reason: RateLimitError | QuotaExceededError
}> {}

const request: Effect.Effect<string, ApiError> = Effect.fail(
  new ApiError({ reason: new RateLimitError({ retryAfter: 30 }) }),
)

const program = request.pipe(
  Effect.catchReason("ApiError", "RateLimitError", (reason) =>
    Effect.succeed(`retry after ${reason.retryAfter}s`),
  ),
)

Effect.runSync(program) // => "retry after 30s"
```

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

`Effect.unwrapReason` replaces the error with its reason. In Rust that's `.map_err(|error| error.reason)`.

`#[source]` makes the reason the error's *source*, the next link in its chain. A report (`eyre`, a log line, the UI's details view) then prints both: "the API refused the request: rate limited, retry after 30s". So the outer message doesn't repeat the inner one. **Our rule:** an error either includes its cause in its message or exposes it as `#[source]`, never both, or the report says it twice.
