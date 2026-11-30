+++
title = "Layer Memoization"
weight = 4
+++

When two services need the same dependency, should they share one instance or get one each? Effect answers with **memoization**: a layer provided globally is built once and shared, compared by reference, and `Layer.fresh` asks for a separate instance.

In Rust the answer is in the code, with no rules to remember: **build a service once and clone its `Arc` to share it; call the constructor again to get another instance.** A constructor call is visible in the assembly crate, so you can see exactly how many instances there are.

## Memoization When Providing Globally

Effect's example: `B` and `C` both need `A`, and `A` is built once.

```ts
const runnable = Effect.provide(
  program,
  Layer.merge(Layer.provide(BLive, ALive), Layer.provide(CLive, ALive)),
)

await Effect.runPromise(runnable)
// ALive is only built once, no matter how many layers depend on it
initCount // => 1
```

```rust
# use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
# static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);
pub struct A {
    pub a: u32,
}

impl A {
    pub fn new() -> Self {
        INIT_COUNT.fetch_add(1, Ordering::SeqCst);
        Self { a: 5 }
    }
}

pub struct B {
    pub a: Arc<A>,
}

pub struct C {
    pub a: Arc<A>,
}

# fn main() {
// Built once, shared by cloning the Arc.
let a = Arc::new(A::new());
let b = B { a: a.clone() };
let c = C { a: a.clone() };

assert_eq!(INIT_COUNT.load(Ordering::SeqCst), 1);
assert!(Arc::ptr_eq(&b.a, &c.a));
# }
```

Effect warns that memoization works by reference, so a layer made by calling a function twice is two layers. Rust has no such trap: two `A::new()` calls are visibly two instances.

## Acquiring a Fresh Version

`Layer.fresh` gives each user its own instance. In Rust, call the constructor for each:

```ts
const runnable = Effect.provide(
  program,
  Layer.merge(
    Layer.provide(BLive, Layer.fresh(ALive)),
    Layer.provide(CLive, Layer.fresh(ALive)),
  ),
)

await Effect.runPromise(runnable)
// Layer.fresh forces a brand-new (non-shared) instance for each usage
initCount // => 2
```

```rust
# use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
# static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);
# pub struct A { pub a: u32 }
# impl A { pub fn new() -> Self { INIT_COUNT.fetch_add(1, Ordering::SeqCst); Self { a: 5 } } }
# pub struct B { pub a: Arc<A> }
# pub struct C { pub a: Arc<A> }
# fn main() {
let b = B { a: Arc::new(A::new()) };
let c = C { a: Arc::new(A::new()) };

assert_eq!(INIT_COUNT.load(Ordering::SeqCst), 2);
assert!(!Arc::ptr_eq(&b.a, &c.a));
# }
```

Separate instances are right when sharing would be wrong: two audio buses that each need their own buffer pool, or a test that needs its own store.

## No Memoization When Providing Locally

Effect doesn't memoize a layer provided locally, inside an effect: provide it twice and it's built twice. The Rust equivalent is building a service inside a function that runs more than once.

```ts
const program = Effect.gen(function* () {
  yield* Effect.provide(A, ALive)
  yield* Effect.provide(A, ALive)
})

await Effect.runPromise(program)
// Providing the layer locally rebuilds it every time, so it runs twice
initCount // => 2
```

```rust
# use std::sync::atomic::{AtomicUsize, Ordering};
# static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);
# pub struct A { pub a: u32 }
# impl A { pub fn new() -> Self { INIT_COUNT.fetch_add(1, Ordering::SeqCst); Self { a: 5 } } }
/// ❌ Builds a new A on every call.
pub fn handle_request() -> u32 {
    let a = A::new();
    a.a
}

# fn main() {
handle_request();
handle_request();
assert_eq!(INIT_COUNT.load(Ordering::SeqCst), 2);
# }
```

That's almost always a mistake for a service that's expensive to build (a connection pool, a loaded model, the audio engine). Build it once in the assembly crate and pass it to whatever handles requests.

## Manual Memoization

Effect's `MemoMap` builds a layer at most once across several builds. Rust's equivalent is a cell that initialises once, on first use: `std::sync::OnceLock` for synchronous setup, `tokio::sync::OnceCell` when setup is async. Use it when something expensive should be built **lazily**, only if it's needed, and then shared.

```ts
const program = Effect.gen(function* () {
  const memoMap = yield* Layer.makeMemoMap
  const scope = yield* Effect.scope
  const context1 = yield* Layer.buildWithMemoMap(ALive, memoMap, scope)
  const context2 = yield* Layer.buildWithMemoMap(ALive, memoMap, scope)
  yield* Effect.provide(A, context1)
  yield* Effect.provide(A, context2)
})

await Effect.runPromise(Effect.scoped(program))
// Building ALive twice against the same MemoMap reuses the first result
initCount // => 1
```

```rust
# use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
# static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);
# pub struct A { pub a: u32 }
use tokio::sync::OnceCell;

/// Loads `A` the first time someone asks, then shares it.
#[derive(Default)]
pub struct LazyA {
    cell: OnceCell<Arc<A>>,
}

impl LazyA {
    pub async fn get(&self) -> Arc<A> {
        self.cell
            .get_or_init(|| async {
                INIT_COUNT.fetch_add(1, Ordering::SeqCst);
                Arc::new(A { a: 5 }) // e.g. load a model from disk
            })
            .await
            .clone()
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let lazy = LazyA::default();
let first = lazy.get().await;
let second = lazy.get().await;

assert_eq!(INIT_COUNT.load(Ordering::SeqCst), 1);
assert!(Arc::ptr_eq(&first, &second));
# }
```

The `LazyA` itself is built once in the assembly crate and shared like any service. Never put the cell in a `static`: that's a global, and tests can't replace it.

## Rules

- **Share by building once and cloning the `Arc`.** One constructor call means one instance.
- **Call the constructor again when each user needs its own instance.**
- **Never build an expensive service per request or per call.** Build it in the assembly crate.
- **Lazy, build-once services use `OnceLock` / `tokio::sync::OnceCell` inside a struct** that's itself built once and shared, never in a `static`.
