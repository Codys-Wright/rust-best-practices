# Lessons from tokio, axum and tower

These three are among the most-used and most-reviewed Rust code there is, and much of it is very good. But they're libraries for the whole ecosystem, and some of what they do only makes sense for that job. This page separates what to copy from what to admire and leave alone.

Read from shallow clones on 2026-11-30: tokio `0dfdc6a`, axum `216d1ae`, tower `df06d70`. Paths below are relative to each repo.

## tower: tiny contracts that never change

`tower-service/src/lib.rs` is one trait:

```rust
pub trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```

`tower-layer/src/lib.rs` is one more (`Layer<S> { type Service; fn layer(&self, inner: S) -> Self::Service }`), and `Stack<Inner, Outer>` composes two layers at the type level.

| Crate | Version | Dependencies | Role |
|---|---|---|---|
| `tower-service` | 0.3.3 (0.3.0 shipped 2019-11-29) | 0 | contract |
| `tower-layer` | 0.3.3 | 0 | contract |
| `tower` | 0.5.3 | 12 | implementations: timeout, retry, buffer, balance… |

Both contract crates are `#![no_std]` and `#![forbid(unsafe_code)]`, about 1,100 lines between them, mostly docs. hyper, axum, tonic and tower-http all build on `tower-service`, and it has gone **seven years without a breaking change**. That stability is why the ecosystem can share middleware.

**Copy:** a contract crate with no dependencies, released separately and changed almost never ([crate graph, Rules 1 and 4](crate-graph.md)). **Copy:** type-erase at boundaries; `tower/src/util/boxed_clone.rs` `BoxCloneService` exists so users don't have to name `Timeout<RateLimit<Buffer<…>>>`.

**Don't copy into app code:** stacks of generic middleware types. They're zero-cost at run time but expensive to compile, and their errors are hard to read. Inside an app, a `dyn` service at the boundary costs nothing you can measure.

## axum: requirements in the type, discharged at the top

axum is the clearest real-world answer to "how do I write Effect's `R` in Rust". Three pieces work together.

**1. `Router<S>` means "a router still missing an `S`".** From the docs (`axum/src/lib.rs`, "The `Router<S>` type parameter"):

> `Router<S>` when `S` is not `()` means a router that is _missing_ a state of type `S`. Calling `.with_state(s)` provides that state and typically produces a `Router<()>`, which is the only form that can be passed to `serve()`.

And in code (`axum/src/routing/mod.rs`):

```rust
pub fn with_state<S2>(self, state: S) -> Router<S2> { … }
impl<B> Service<Request<B>> for Router<()> { … }   // only Router<()> can serve
```

That's Effect's rule that only an `Effect<A, E, never>` can run, enforced by an impl that exists for one type only. The docs also say to return `Router<AppState>` from feature functions and call `with_state` once, before serving: a composition root.

**2. `FromRef` lets a handler ask for part of the state** (`axum-core/src/extract/from_ref.rs`, `axum/src/extract/state.rs`):

```rust
pub trait FromRef<T> { fn from_ref(input: &T) -> Self; }
impl<T: Clone> FromRef<T> for T { … }

impl<OuterState, InnerState> FromRequestParts<OuterState> for State<InnerState>
where InnerState: FromRef<OuterState> { … }
```

A handler taking `State<Db>` works in any router whose state can produce a `Db`. Requirements are `where` clauses.

**3. A handler's parameters are its requirement list.** `axum/src/handler/mod.rs` `impl_handler!` implements `Handler<(M, T1, …, Tn), S>` for every `FnOnce(T1, …, Tn) -> Fut` where each `Ti: FromRequestParts<S>`, for up to 16 parameters (`all_the_tuples!`). Adding a parameter adds a requirement, and the compiler checks it against the router's state.

axum's own guidance ranks the ways of sharing state (`axum/src/lib.rs`, "Sharing state with handlers"):

| Approach | Missing state is caught | axum says |
|---|---|---|
| `State` + `FromRef` | at compile time | "You should prefer using `State` if possible since it's more type safe" |
| Request `Extension`s (a type map) | at run time, as a 500 | "you'll get runtime errors … if you try and extract an extension that doesn't exist" |
| Closure captures | at compile time | "the most verbose approach" |
| Task-local variables | at run time | only works on executors that have them |

The `Extension` extractor's error (`axum/src/extension.rs`) reads, "Extension of type `…` was not found. Perhaps you forgot to add it?", which is exactly the failure a type-map container produces. That's the evidence behind "no service locators" in the [DI guide](dependency-injection.md#what-not-to-do).

**Also copy:**
- **The core/implementation split.** axum tells library authors to depend on `axum-core` (traits and core types, "less likely to receive breaking changes"), not `axum`.
- **Generic at the edge you write against, boxed inside.** Handlers are generic, but every route is stored as `Route(BoxCloneSyncService<Request, Response, E>)` (`axum/src/routing/route.rs`), and `Handler::Future` is `Pin<Box<dyn Future>>`.
- **Work on the error messages.** `#[diagnostic::on_unimplemented]` on `Handler`, `#[diagnostic::do_not_recommend]` on its impls, and `#[axum::debug_handler]`. Type-level requirements are only usable if the errors are readable (see the `FromRef` note in [expressing R](expressing-r.md)).

## tokio: an ambient runtime, and why apps shouldn't copy it

tokio puts the runtime in a thread-local (`tokio/src/runtime/context.rs`, `static CONTEXT: Context`). `Handle::current()` and `tokio::spawn` read it, and outside a runtime they panic with the message in `tokio/src/util/error.rs`:

> there is no reactor running, must be called from the context of a Tokio 1.x runtime

`Handle::enter()` sets it for a scope with a guard, and `task_local!` (`tokio/src/task/task_local.rs`) does the same per task. Its `with` panics with "cannot access a task-local storage value without setting it first", and `try_with` returns `AccessError`.

That's R kept implicit and checked at run time. For tokio it's the right call: `spawn` and `sleep` have to work from anywhere in the ecosystem without every library threading a handle through its API. The costs show up in apps:

- **Nothing in a signature says it needs a runtime.** Calling into tokio from a non-tokio thread (an audio callback, a GUI thread, a plugin host) compiles and then panics.
- **Swapping runtimes means editing the code.** Every `tokio::spawn` and `tokio::time` call names the runtime.
- **Test time only works through tokio.** `#[tokio::test(start_paused = true)]` and `time::pause()` (`tokio/src/time/clock.rs`) control `tokio::time`, not `std::time::Instant`, and only on the current-thread runtime.

**Copy:** tokio's features. The default set is empty (`default = []`), and each feature (`rt`, `net`, `time`, `sync`…) is additive, so a crate that needs only channels enables only `sync`. **Copy:** the guard pattern (`EnterGuard`) when you must set something for a scope; it restores the previous value even on panic.

**Don't copy into feature code:** the ambient lookup. Use tokio in implementation crates and binaries, and give features `Clock` and `Spawn` traits ([DI guide](dependency-injection.md#the-runtime-is-a-service-too)). `examples/r-patterns/src/ambient.rs` shows the failure: a function whose signature mentions only a repo compiles, then panics in a test because no clock was set.

## Summary

| Library | Lesson for our code |
|---|---|
| tower | Contracts in tiny crates with no dependencies, versioned separately, almost never changed. Erase types at boundaries |
| axum | Write R as a type parameter or `where` clauses; only the fully supplied type runs; supply it once at the top. Prefer compile-time state over type maps. Put effort into error messages |
| tokio | An ambient context is a library-level trade-off, not an app pattern. Additive features with an empty default |
