+++
title = "Managing Services"
weight = 1
+++

A **service** is a capability that other code uses without knowing how it's done: a random number source, a logger, a user store, the audio engine's transport. Code that uses a service shouldn't care which implementation is behind it, so a test can hand it a fake and the app can hand it the real thing.

Passing each service to every function that needs it gets unwieldy as an app grows. Effect solves that with the `Requirements` parameter of `Effect<Success, Error, Requirements>`: a function's type lists the services it needs, and the program can't run until they're all provided. Rust gets the same guarantee from ordinary language features: **a service is a trait, what a piece of code needs is its parameters (or a `Deps` struct), and the compiler refuses to build anything with a requirement missing.**

```ts
                         ┌─── Represents required dependencies
                         ▼
Effect<Success, Error, Requirements>
```

```rust
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub trait Logger: Send + Sync { fn log(&self, message: &str); }
# pub type RandomRef = std::sync::Arc<dyn Random>;
# pub type LoggerRef = std::sync::Arc<dyn Logger>;
/// Represents required dependencies.
pub struct Deps {
    pub random: RandomRef,
    pub logger: LoggerRef,
}

pub fn program(deps: &Deps) {
    deps.logger.log(&deps.random.next().to_string());
}
# fn main() {}
```

## How it works

Effect keeps services in a `Context` at run time, a map from each service's key to its implementation, and its type checker tracks which keys an effect still needs.

Rust needs no map. The requirements are fields and parameters, so the compiler sees every one of them. Nothing is looked up at run time, and nothing can be missing at run time.

| Effect | Rust |
|---|---|
| a **service** | a trait (`Random`) |
| the **service key** (`"MyRandomService"`) | the trait itself. No string, and no two services can collide |
| the **context**, a map of key to service | a `Deps` struct (or the function's parameters) |
| `Requirements` in the type | the parameters, or the fields of `Deps` |
| `Effect.provideService` | passing the implementation when you call or construct |

Where implementations live and who may depend on them is the subject of [Crate Layout](/getting-started/crate-layout/).

## Creating a Service

A service is a trait, in its contract crate, plus a type alias for the handle everyone holds.

```ts
import { Effect, Context } from "effect"

// Declaring a service key for a service that generates random numbers
class Random extends Context.Service<
  Random,
  { readonly next: Effect.Effect<number> }
>()("MyRandomService") {}

Random.key // => "MyRandomService"
```

```rust
# use std::sync::Arc;
/// Generates random numbers.
pub trait Random: Send + Sync {
    fn next(&self) -> u32;
}

/// The handle code holds and passes around.
pub type RandomRef = Arc<dyn Random>;
# fn main() {}
```

`Send + Sync` lets the handle cross threads and tasks. `Arc<dyn Random>` lets any implementation sit behind it without the code that holds it being recompiled when the implementation changes.

## Using the Service

Code that needs a service takes it as a parameter.

```ts
import { Effect, Context } from "effect"

class Random extends Context.Service<
  Random,
  { readonly next: Effect.Effect<number> }
>()("MyRandomService") {}

//      ┌─── Effect<void, never, Random>
//      ▼
const program = Effect.gen(function* () {
  const random = yield* Random
  const randomNumber = yield* random.next
  console.log(`random number: ${randomNumber}`)
})
```

```rust
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
//                      ┌─── needs a Random
//                      ▼
pub fn program(random: &dyn Random) -> String {
    format!("random number: {}", random.next())
}
# fn main() {}
```

Calling it without one doesn't compile, the same way Effect refuses to run `program` before `Random` is provided:

```rust,compile_fail,E0061
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub fn program(random: &dyn Random) -> String { format!("random number: {}", random.next()) }
# fn main() {
program(); // error[E0061]: this function takes 1 argument but 0 arguments were supplied
# }
```

## Providing a Service Implementation

An implementation is a type that implements the trait, in its own crate. You provide it by passing it in.

```ts
// Providing the implementation
//
//      ┌─── Effect<void, never, never>
//      ▼
const runnable = Effect.provideService(program, Random, {
  next: Effect.sync(() => Math.random()),
})

// Run successfully
await Effect.runPromise(runnable) // => undefined
```

```rust
# use std::hash::{BuildHasher, Hasher};
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub fn program(random: &dyn Random) -> String { format!("random number: {}", random.next()) }
/// The real one (in `random-system`).
pub struct SystemRandom;

impl Random for SystemRandom {
    fn next(&self) -> u32 {
        std::collections::hash_map::RandomState::new().build_hasher().finish() as u32
    }
}

/// The fake (in `random-fake`): always the same number.
pub struct FixedRandom(pub u32);

impl Random for FixedRandom {
    fn next(&self) -> u32 {
        self.0
    }
}

# fn main() {
println!("{}", program(&SystemRandom));
assert_eq!(program(&FixedRandom(42)), "random number: 42");
# }
```

## Extracting the Service Type

Effect needs `Context.Service.Shape` to get from a service key back to the service's type. In Rust there's nothing to extract: the trait *is* the type, and `dyn Random` is how you name "some implementation of it".

## Using Multiple Services

Effect's requirements become a union (`Random | Logger`). In Rust a service that needs several others lists them in its `Deps` struct.

```ts
const program = Effect.gen(function* () {
  // Acquire instances of the 'Random' and 'Logger' services
  const random = yield* Random
  const logger = yield* Logger

  const randomNumber = yield* random.next

  yield* logger.log(String(randomNumber))
})

// Effect<void, never, Random | Logger>
```

```rust
# use std::sync::{Arc, Mutex};
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub type RandomRef = Arc<dyn Random>;
# pub struct FixedRandom(pub u32);
# impl Random for FixedRandom { fn next(&self) -> u32 { self.0 } }
pub trait Logger: Send + Sync {
    fn log(&self, message: &str);
}
pub type LoggerRef = Arc<dyn Logger>;

/// Random | Logger
pub struct Deps {
    pub random: RandomRef,
    pub logger: LoggerRef,
}

pub fn program(deps: &Deps) {
    let random_number = deps.random.next();
    deps.logger.log(&random_number.to_string());
}

# #[derive(Default)] pub struct MemoryLogger(Mutex<Vec<String>>);
# impl Logger for MemoryLogger { fn log(&self, m: &str) { self.0.lock().unwrap().push(m.into()) } }
# fn main() {
let logger = Arc::new(MemoryLogger::default());
program(&Deps { random: Arc::new(FixedRandom(7)), logger: logger.clone() });
# assert_eq!(*logger.0.lock().unwrap(), ["7"]);
# }
```

The `Deps` struct is also Effect's "single context": you build it once and pass it. Forget a service and the compiler names the missing one:

```rust,compile_fail,E0063
# use std::sync::Arc;
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub trait Logger: Send + Sync { fn log(&self, message: &str); }
# pub struct FixedRandom(pub u32);
# impl Random for FixedRandom { fn next(&self) -> u32 { self.0 } }
# pub struct Deps { pub random: Arc<dyn Random>, pub logger: Arc<dyn Logger> }
# fn main() {
let deps = Deps { random: Arc::new(FixedRandom(7)) };
// error[E0063]: missing field `logger` in initializer of `Deps`
# }
```

> **Where Rust differs.** Effect provides services one at a time, in any order, and the type shrinks as you go. A Rust `Deps` struct is complete or it doesn't compile. In practice that's what you want: services are all built in one place, the assembly crate, so there's nothing to provide piecemeal. (Effect's shrinking list can be written in Rust; it isn't worth the type machinery.)

## Optional Services

Effect's `serviceOption` reads a service only if one was provided. In Rust the field is an `Option`.

```ts
const program = Effect.gen(function* () {
  const maybeRandom = yield* Effect.serviceOption(Random)
  const randomNumber = Option.isNone(maybeRandom)
    ? // the service is not available, return a default value
      -1
    : // the service is available
      yield* maybeRandom.value.next
  console.log(randomNumber)
})
```

```rust
# use std::sync::Arc;
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub struct FixedRandom(pub u32);
# impl Random for FixedRandom { fn next(&self) -> u32 { self.0 } }
pub struct Deps {
    pub random: Option<Arc<dyn Random>>,
}

pub fn program(deps: &Deps) -> i64 {
    match &deps.random {
        None => -1,
        Some(random) => random.next().into(),
    }
}

# fn main() {
assert_eq!(program(&Deps { random: None }), -1);
assert_eq!(program(&Deps { random: Some(Arc::new(FixedRandom(9))) }), 9);
# }
```

Use this for capabilities a feature can do without, like a metrics sink or an optional plugin host, not for something it needs.

## Handling Services with Dependencies

A service's own dependencies belong to its **implementation**, not its trait. Effect warns against putting `Config` in `Logger`'s method signatures and uses layers to build the logger with its config. In Rust, the implementation's constructor takes what it needs.

```ts
class Config extends Context.Service<Config, {}>()("Config") {}

class Logger extends Context.Service<
  Logger,
  {
    // ❌ Avoid exposing Config as a requirement
    readonly log: (message: string) => Effect.Effect<void, never, Config>
  }
>()("MyLoggerService") {}
```

```rust
# use std::sync::{Arc, Mutex};
pub struct Config {
    pub prefix: String,
}

pub trait Logger: Send + Sync {
    // ✅ No Config here: callers of `log` never see it.
    fn log(&self, message: &str);
}

/// The implementation holds its dependencies, given once at construction.
pub struct PrefixLogger {
    config: Arc<Config>,
    lines: Mutex<Vec<String>>,
}

impl PrefixLogger {
    pub fn new(config: Arc<Config>) -> Self {
        Self { config, lines: Mutex::new(Vec::new()) }
    }
}

impl Logger for PrefixLogger {
    fn log(&self, message: &str) {
        self.lines.lock().unwrap().push(format!("{}{message}", self.config.prefix));
    }
}

# fn main() {
let logger = PrefixLogger::new(Arc::new(Config { prefix: "[studio] ".into() }));
logger.log("ready");
assert_eq!(*logger.lines.lock().unwrap(), ["[studio] ready"]);
# }
```

The constructor is Rust's layer: it takes the implementation's dependencies (other services as handles, plus its config) and returns something that implements the trait. The assembly crate calls the constructors in order.

## Async services

Most services do I/O, so their methods are async. One catch decides how they're written: **a trait with `async fn` methods can't be used as `dyn`**, on stable (1.99) or nightly (checked 2026-11-28):

```rust,compile_fail,E0038
pub trait UserRepo {
    async fn get(&self, id: u64) -> Option<String>;
}

fn hold(repo: Box<dyn UserRepo>) {}
// error[E0038]: the trait `UserRepo` is not dyn compatible
# fn main() {}
```

So service methods return a boxed future instead. Implementations still write ordinary `async` code inside `Box::pin(async move { … })`:

```rust
# use std::{collections::HashMap, future::Future, pin::Pin, sync::Arc};
/// Natively `Send`; drop the `Send` for wasm, where nothing is.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RepoError {
    #[error("no user with id {0}")]
    NotFound(u64),
}

pub trait UserRepo: Send + Sync {
    fn get(&self, id: u64) -> BoxFuture<'_, Result<String, RepoError>>;
}

pub struct MemoryRepo(HashMap<u64, String>);

impl UserRepo for MemoryRepo {
    fn get(&self, id: u64) -> BoxFuture<'_, Result<String, RepoError>> {
        Box::pin(async move { self.0.get(&id).cloned().ok_or(RepoError::NotFound(id)) })
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let repo: Arc<dyn UserRepo> = Arc::new(MemoryRepo(HashMap::from([(1, "Alice".into())])));
assert_eq!(repo.get(1).await, Ok("Alice".into()));
assert_eq!(repo.get(2).await, Err(RepoError::NotFound(2)));
# }
```

The box costs one allocation per call, which is nothing next to the I/O.

## Rules

- **A service is a trait in a contract crate**, with a `…Ref = Arc<dyn Trait>` alias. Its error enum lives next to it (see [Expected Errors](/error-management/expected-errors/)).
- **A function's requirements are its parameters. A service's are its `Deps` struct**, one field per service, passed to its constructor.
- **A trait never mentions an implementation's dependencies.** Config and other services go to the implementation's constructor.
- **Async service methods return `BoxFuture`**, so the trait stays usable as `dyn`.
- **Requirements are supplied in one place**, the assembly crate (or a test), never looked up from a global, a static or a type map.
