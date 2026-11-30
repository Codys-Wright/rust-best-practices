+++
title = "Unexpected Errors"
weight = 2
+++

An unexpected error means a bug or a broken invariant. In Rust it's a **panic**: it isn't in any signature, it unwinds past every `?` and `match` on a `Result`, and it stops the thread or task it happened in.

A panic should be reported and allowed to end the work it happened in. Recover only at a boundary, where carrying on is known to be safe.

## Panicking on purpose

Code that finds itself in a state that can only be a bug says so with `panic!`, or better, one of the macros that says what was assumed.

```rust
/// Callers check for zero before they get here.
fn divide(a: i32, b: i32) -> i32 {
    assert!(b != 0, "cannot divide by zero");
    a / b
}

# fn main() {
# std::panic::set_hook(Box::new(|_| {})); // keep the test output quiet
let outcome = std::panic::catch_unwind(|| divide(1, 0));
assert!(outcome.is_err()); // it panicked
# }
```

| Macro | Use it for |
|---|---|
| `assert!(condition, "what must be true")` | something the caller must guarantee |
| `debug_assert!(…)` | the same, when the check is too slow for release builds |
| `unreachable!("why")` | a branch the code's own logic rules out |
| `panic!("what happened")` | anything else that can only be a bug |
| `todo!()` | work in progress. Never merged |

Every one takes a message. It's written for whoever reads the crash report: say what was assumed, not that something went wrong.

## Turning an error into a panic

`expect` turns an `Err` into a panic. It says: "this `Result` can't be an `Err` here, and if it is, that's a bug".

```rust
# fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let outcome = std::panic::catch_unwind(|| {
    let port: u16 = "eighty".parse().expect("the built-in default port is a number");
    port
});

let message = outcome.unwrap_err().downcast::<String>().unwrap();
assert!(message.starts_with("the built-in default port is a number"));
# }
```

To choose the whole message, use `unwrap_or_else` with `panic!`:

```rust
# fn read_token() -> Result<String, &'static str> { Err("missing token") }
# fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let outcome = std::panic::catch_unwind(|| {
    read_token().unwrap_or_else(|error| panic!("startup failed: {error}"))
});

let message = outcome.unwrap_err().downcast::<String>().unwrap();
assert_eq!(*message, "startup failed: missing token");
# }
```

**Our rules for `expect` and `unwrap`:**

- **`expect` says why it can't fail**, as a fact: `expect("the built-in default port is a number")`, `expect("a pair has two halves")`. If you can't finish the sentence, it can fail, and it's a `Result`.
- **`unwrap` is for tests and examples.** In other code it's `expect` with the reason. Clippy's `unwrap_used` lint checks it.
- **Neither is used on anything that comes from outside**: input, files, the network, another process. That's an expected error.
- **A poisoned lock is a bug elsewhere**: `lock().expect("the session lock isn't poisoned")` is right. Another thread panicked while holding it, and there's nothing sensible to do with half-changed data.

## Finding out that something panicked

A `Result` never holds a panic. The boundary the panic stopped at does, and hands it to whoever is waiting there:

| Boundary | What it returns |
|---|---|
| `tokio::spawn(task).await` | `Result<T, JoinError>`; `is_panic()` or `is_cancelled()` |
| `thread.join()` | `Result<T, Box<dyn Any + Send>>`: the panic's payload |
| `std::panic::catch_unwind(closure)` | the same, on the current thread |

```rust
async fn scan() -> u32 {
    panic!("boom")
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let ended = tokio::spawn(scan()).await;

let panicked = ended.is_err_and(|stopped| stopped.is_panic());
assert!(panicked);
# }
```

A task that returns a `Result` gives a `Result` inside a `Result`: the inner one is the expected error, the outer one is the panic or the cancellation. [A Task's Three Outcomes](/error-management/task-outcomes/) turns the two into one value.

## Recovering at a boundary

You recover from a panic at the boundary, by looking at what it returned. The usual reason is something you don't control and can live without, like a third-party plugin.

```rust
use std::any::Any;

/// The message a panic carried, if it was text (it nearly always is).
pub fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic that carried no message")
}

async fn scan_plugin() -> String {
    panic!("plugin crashed")
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let status = match tokio::spawn(scan_plugin()).await {
    Ok(name) => format!("loaded {name}"),
    Err(stopped) if stopped.is_panic() => {
        format!("disabled plugin: {}", panic_message(&*stopped.into_panic()))
    }
    Err(_cancelled) => "scan cancelled".to_string(),
};
assert_eq!(status, "disabled plugin: plugin crashed");
# }
```

A supervisor that handles expected errors, panics and cancellation together uses the same `match`, with an arm for each: see [A Task's Three Outcomes](/error-management/task-outcomes/).

## Where panics stop

A panic ends the thread or task it's in. Everything else keeps running, and unless something is watching that boundary, nothing notices: a worker that died silently looks exactly like one that's idle. So **every boundary is watched**.

| Boundary | What watches it |
|---|---|
| A spawned task | whoever holds its `JoinHandle` or `JoinSet`. A handle that's dropped hides the panic, so keep it or await it |
| A thread | whoever calls `join`. A long-lived thread (an audio pump, a watcher) reports its own end |
| A request handler | the server turns it into a 500 and carries on (`tower_http::catch_panic`) |
| Code called from C (a plugin host, a driver callback) | `catch_unwind` around the whole body. A panic must not unwind into C |
| A browser tab | the panic hook. Nothing unwinds in WebAssembly, so the hook is the last code that runs (see [Showing Errors in the UI](/error-management/showing-errors-in-the-ui/)) |
| The process | the panic hook reports it, and the process exits non-zero |

**The real-time thread is different: it never panics.** There's nobody to catch it in time, and a dead audio thread is silence. A [processor's](/real-time/controller-processor/) `process` has no `unwrap`, no indexing that can go out of bounds and no arithmetic that can overflow. Anything that could fail is checked on the control side before it's handed over.

## Reporting every panic

A *panic hook* runs on every panic, on the thread that panicked, before unwinding starts. The app installs one at startup, so each panic is reported once, with where it happened, however it's later handled.

```rust
use std::sync::Mutex;

static REPORTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Called once, first thing in `main`.
fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        let place = info.location().map(|at| format!("{}:{}", at.file(), at.line())).unwrap_or_default();
        // A real app logs this: `tracing::error!(%place, "panic: {info}")`.
        REPORTED.lock().expect("the report list isn't poisoned").push(format!("{place}: {info}"));
    }));
}

# fn main() {
report_panics();
let _ = std::panic::catch_unwind(|| panic!("boom"));

let reported = REPORTED.lock().unwrap();
assert_eq!(reported.len(), 1);
assert!(reported[0].contains("boom"));
# }
```

The hook reports. It doesn't recover: after it returns, the panic carries on to its boundary.

Because the hook has already reported the panic, a boundary that catches one doesn't log it again. It decides what happens next: restart the worker, disable the plugin, answer 500.

## Rules

- **A panic means a bug.** If a correct program can hit it, it's a `Result` (see [Two Kinds of Errors](/error-management/two-kinds-of-errors/)).
- **`expect` states the reason it can't fail.** `unwrap` stays in tests.
- **Nothing from outside the program is unwrapped.**
- **Every task and thread has someone watching how it ended.** No dropped `JoinHandle` for work that matters.
- **Recover from a panic only at a boundary**, and only to keep everything else running. Never to carry on with the work that panicked.
- **One panic hook, installed first thing in `main`,** reports every panic once.
- **A panic never crosses into C**, and never happens in `process`.
