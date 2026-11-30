+++
title = "Matching"
weight = 4
+++

Matching handles both outcomes, success and failure, and produces one value. Rust's `match` is the whole feature. This page is the mapping, and the rule for the one risky case: ignoring an error.

## Both outcomes

A `match` on the `Result` has an arm for each outcome.

```rust
# fn main() {
let task: Result<u32, &str> = Err("unavailable");

let program = match task {
    Ok(value) => format!("success: {value}"),
    Err(error) => format!("failure: {error}"),
};

assert_eq!(program, "failure: unavailable");
# }
```

The shorter forms, for when one side is trivial:

| You want | Write |
|---|---|
| a value from either side | `match`, or `result.map_or_else(\|error\| …, \|value\| …)` |
| to act only on the error | `if let Err(error) = result { … }` |
| the value, or leave the function | `let Ok(value) = result else { return … };` |
| the value, or pass the error up | `result?` |

## Arms that do more work

An arm of a `match` can `.await` and can use `?`, so handling an outcome can itself be async or fallible.

```rust
# async fn task() -> Result<u32, &'static str> { Ok(42) }
# async fn describe(value: u32) -> String { format!("success: {value}") }
# async fn report(error: &str) -> String { format!("failure: {error}") }
# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let program = match task().await {
    Ok(value) => describe(value).await,
    Err(error) => report(error).await,
};

assert_eq!(program, "success: 42");
# }
```

## Panics and cancellation too

A `Result` never holds a panic. To handle one, match at the boundary the panic stopped at: a task's `JoinHandle`.

```rust
# async fn work() -> Result<(), &'static str> { panic!("boom") }
# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# std::panic::set_hook(Box::new(|_| {}));
let program = match tokio::spawn(work()).await {
    Ok(Ok(())) => "succeeded",
    Ok(Err(_error)) => "failed",
    Err(stopped) if stopped.is_panic() => "panicked",
    Err(_cancelled) => "cancelled",
};

assert_eq!(program, "panicked");
# }
```

See [A Task's Three Outcomes](/error-management/task-outcomes/) for turning those four arms into one error type.

## Ignoring an error

Rust makes you say that you're ignoring an error: a `Result` that's never looked at is a compiler warning (`unused_must_use`).

```rust
# use std::sync::mpsc;
# fn main() {
let (updates, listener) = mpsc::channel::<u32>();
drop(listener);

// Nobody is listening any more, and that's fine: there's no one to tell.
let _ = updates.send(1);
# }
```

`let _ =` is the one way we ignore an error, and it comes with a comment saying why it's safe to. It's right when the failure means "nobody is there to care": a send to a receiver that has gone, a best-effort notification, cleanup on the way out.

It's wrong for anything the person asked for. A save that failed has to be shown (see [Showing Errors in the UI](/error-management/showing-errors-in-the-ui/)).

There's no way to ignore a panic like this, and we don't want one: a panic that's thrown away is a bug nobody will ever hear about.

## Rules

- **`match` on the `Result`.** Reach for the shorter forms when one arm is trivial.
- **Match on variants, not on text.** `Err(SaveError::DiskFull)`, never `error.to_string().contains("full")`.
- **No `_ =>` arm over your own error enum** when the arms do different things. Without it, a new variant is a compile error exactly where a decision is needed.
- **Ignoring an error is `let _ =` plus a comment with the reason.**
- **Never ignore a panic.**
