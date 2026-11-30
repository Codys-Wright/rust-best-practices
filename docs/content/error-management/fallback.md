+++
title = "Fallback"
weight = 3
+++

A fallback recovers from an expected error by using something else: another source, a cached copy, a default. Panics aren't touched by any of this (see [Unexpected Errors](/error-management/unexpected-errors/)).

## Falling back to something that can fail

`or_else` runs a fallback when the first attempt fails: the closure gets the error and returns another `Result`. If the first succeeded, the closure never runs.

```rust
# fn primary() -> Result<String, &'static str> { Err("primary unavailable") }
# fn main() {
let program: Result<String, &str> = primary().or_else(|error| Ok(format!("fallback: {error}")));

assert_eq!(program, Ok("fallback: primary unavailable".into()));
# }
```

When the fallback is `async`, it's a `match`, because a closure can't `.await` for its caller:

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq)]
# #[error("the server is unreachable")]
# pub struct Unreachable;
# async fn fetch_from_server() -> Result<String, Unreachable> { Err(Unreachable) }
# async fn read_from_cache() -> Result<String, Unreachable> { Ok("cached".into()) }
async fn load() -> Result<String, Unreachable> {
    match fetch_from_server().await {
        Ok(fresh) => Ok(fresh),
        Err(Unreachable) => read_from_cache().await,
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
assert_eq!(load().await, Ok("cached".into()));
# }
```

To fall back on some errors only, match on the variants: see [Recovering from Selected Errors](/error-management/expected-errors/#recovering-from-selected-errors).

## Falling back to a default

The `unwrap_or` family replaces any failure with a default value. The error type disappears: the result is a plain value.

```rust
# fn main() {
let stored: Result<u32, &str> = Err("missing");

assert_eq!(stored.unwrap_or(0), 0);
# }
```

| Method | The default is |
|---|---|
| `unwrap_or(value)` | a value you already have |
| `unwrap_or_else(\|error\| …)` | computed, and can look at the error |
| `unwrap_or_default()` | the type's `Default` |

These swallow *every* error, including ones nobody thought about. A settings file that's missing should mean defaults. One that can't be parsed shouldn't quietly mean defaults too, or the person loses their settings without being told. So name the errors that get the default:

```rust
# use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
pub enum SettingsError {
    #[error("there's no settings file yet")]
    Missing,
    #[error("the settings file is damaged at line {line}")]
    Damaged { line: u32 },
}

# #[derive(Debug, Default, PartialEq)]
# pub struct Settings { pub volume: u8 }
# fn read_settings() -> Result<Settings, SettingsError> { Err(SettingsError::Missing) }
fn settings() -> Result<Settings, SettingsError> {
    match read_settings() {
        // First run: nothing saved yet, so start from the defaults.
        Err(SettingsError::Missing) => Ok(Settings::default()),
        // Everything else, a damaged file included, is still the caller's to deal with.
        other => other,
    }
}

# fn main() {
assert_eq!(settings(), Ok(Settings::default()));
# }
```

## Trying several sources in order

Try alternatives in order and stop at the first that succeeds. If all fail, the last error is the result. That's a loop.

```rust
# fn primary() -> Result<&'static str, &'static str> { Err("primary unavailable") }
# fn secondary() -> Result<&'static str, &'static str> { Ok("secondary result") }
# fn never_called() -> Result<&'static str, &'static str> { panic!("not evaluated") }
/// The first success, or the last error. `None` if there was nothing to try.
fn first_success<T, E>(sources: impl IntoIterator<Item = impl FnOnce() -> Result<T, E>>) -> Option<Result<T, E>> {
    let mut last = None;
    for source in sources {
        match source() {
            Ok(value) => return Some(Ok(value)),
            Err(error) => last = Some(Err(error)),
        }
    }
    last
}

# fn main() {
let sources: [fn() -> Result<&'static str, &'static str>; 3] = [primary, secondary, never_called];

assert_eq!(first_success(sources), Some(Ok("secondary result")));
# }
```

An empty list gives `None`, so the caller decides what that means. With services, the sources are a `Vec` of the same trait (`Vec<MirrorRef>`), in priority order, built by the [assembly crate](/getting-started/crate-layout/).

## Say that you fell back

A fallback hides a failure by design. If nothing records it, a server that has been down for a week looks the same as one that's fine. So the error that was recovered from is logged, at the place it was recovered:

```rust
# use thiserror::Error;
# #[derive(Debug, Error, PartialEq)]
# #[error("the server is unreachable")]
# pub struct Unreachable;
# fn fetch_from_server() -> Result<String, Unreachable> { Err(Unreachable) }
# fn read_from_cache() -> Result<String, Unreachable> { Ok("cached".into()) }
# fn main() {
let page = fetch_from_server()
    .inspect_err(|error| tracing::warn!(%error, "using the cached copy"))
    .or_else(|_| read_from_cache());

assert_eq!(page, Ok("cached".into()));
# }
```

And when the result is worse than the real thing (stale, partial), say so in the value, so the UI can show it: `Loaded::Fresh(page)` or `Loaded::Cached { page, since }`, not a bare `page`.

## Rules

- **`or_else` for a fallback that can fail, `unwrap_or…` for a default that can't.**
- **Fall back on named errors**, with a `match`. A blanket default hides the failures nobody planned for.
- **Log the error you recovered from**, where you recovered.
- **If the fallback's result is second-best, the type says so.**
- **Never fall back from a panic.**
