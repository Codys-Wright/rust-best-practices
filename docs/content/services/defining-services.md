+++
title = "Defining and Using a Service"
weight = 1
+++

A **service** is a capability that other code uses without knowing how it's done: a random number source, a logger, a user store, the audio engine's transport. Code that uses a service shouldn't care which implementation is behind it, so a test can hand it a fake and the app can hand it the real thing.

We want two guarantees: the code that uses a service says so in its type, and a program can't run with one missing. Rust gives both from ordinary language features: **a service is a trait, what a piece of code needs is its parameters (or a `Deps` struct), and the compiler refuses to build anything with one missing.**

```rust
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub trait Logger: Send + Sync { fn log(&self, message: &str); }
# pub type RandomRef = std::sync::Arc<dyn Random>;
# pub type LoggerRef = std::sync::Arc<dyn Logger>;
/// What `program` needs.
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

There's no container and no registry. What code needs are fields and parameters, so the compiler sees every one of them. Nothing is looked up at run time, and nothing can be missing at run time.

| The idea | In our code |
|---|---|
| a **service** | a trait (`Random`) |
| its name | the trait itself. No string key, and no two services can collide |
| what a piece of code needs | its parameters, or the fields of its `Deps` struct |
| supplying a service | passing the implementation when you call or construct |

Where implementations live and who may depend on them is the subject of [Crate Layout](/getting-started/crate-layout/).

## Creating a Service

A service is a trait, in its contract crate, plus a type alias for the handle everyone holds.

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

```rust
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
//                      ┌─── needs a Random
//                      ▼
pub fn program(random: &dyn Random) -> String {
    format!("random number: {}", random.next())
}
# fn main() {}
```

Calling it without one doesn't compile:

```rust,compile_fail,E0061
# pub trait Random: Send + Sync { fn next(&self) -> u32; }
# pub fn program(random: &dyn Random) -> String { format!("random number: {}", random.next()) }
# fn main() {
program(); // error[E0061]: this function takes 1 argument but 0 arguments were supplied
# }
```

## Providing a Service Implementation

An implementation is a type that implements the trait, in its own crate. You provide it by passing it in.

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

## Using Multiple Services

Code that needs several services lists them in a `Deps` struct.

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

/// A random source and a logger.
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

You build the `Deps` struct once and pass it. Forget a service and the compiler names the missing one:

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

> **All at once.** A `Deps` struct is complete or it doesn't compile. There's no way to supply half of it now and half later, and we don't want one: services are all built in one place, the assembly crate.

## Optional Services

A service that code can do without is an `Option` field.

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

## A Service That Needs Other Things

A service's own dependencies belong to its **implementation**, not its trait. A `Logger` that needs configuration doesn't take a `Config` in its methods, or every caller would have to find one. The implementation's constructor takes what it needs.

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

The constructor takes the implementation's dependencies (other services as handles, plus its config) and returns something that implements the trait. The assembly crate calls the constructors in order: see [Building Services](/services/building-services/).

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

So a service trait is declared with `#[architect::service]`. You write plain `async fn`, in the trait and in every implementation, and the macro generates what `dyn` needs beside it:

```rust
# use std::{collections::HashMap, sync::Arc};
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RepoError {
    #[error("no user with id {0}")]
    NotFound(u64),
}

#[architect::service]
pub trait UserRepo {
    async fn get(&self, id: u64) -> Result<String, RepoError>;
}

pub struct MemoryRepo(HashMap<u64, String>);

/// An implementation: ordinary `async fn`, no macro.
impl UserRepo for MemoryRepo {
    async fn get(&self, id: u64) -> Result<String, RepoError> {
        self.0.get(&id).cloned().ok_or(RepoError::NotFound(id))
    }
}

/// Generic code takes `impl UserRepo`: static dispatch, nothing boxed.
async fn greeting(repo: &impl UserRepo, id: u64) -> Result<String, RepoError> {
    Ok(format!("Hello, {}", repo.get(id).await?))
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let memory = MemoryRepo(HashMap::from([(1, "Alice".into())]));
assert_eq!(greeting(&memory, 1).await, Ok("Hello, Alice".into()));

// The handle: what other crates hold. It's a `UserRepo` too.
let repo: UserRepoRef = Arc::new(memory);
assert_eq!(greeting(&repo, 1).await, Ok("Hello, Alice".into()));
assert_eq!(repo.get(2).await, Err(RepoError::NotFound(2)));
# }
```

What the macro adds next to `trait UserRepo`:

| | What it is |
|---|---|
| `UserRepoRef` | `Arc<dyn DynUserRepo>`: the handle other crates hold. A crate that holds only the handle never rebuilds when an implementation changes |
| `DynUserRepo` | a twin of the trait that `dyn` can use, implemented for every `UserRepo`. You rarely name it |
| `UserRepo` for the handle, `Arc<T>`, `Box<T>` and `&T` | so one generic function takes a concrete implementation or a handle alike |

What it costs, measured in `architect`'s own tests (`cargo test --test zero_cost` in `architect/`):

| Call | Allocations |
|---|---|
| through `impl UserRepo`, sync or async | 0 |
| through the handle, a sync method | 0 |
| through the handle, an `async` method | 1 (the boxed future) |

So the box is only paid where someone chose `dyn`, and it's nothing next to the I/O behind most async methods. The same macro gives the rest of this section:

| Page | What it adds |
|---|---|
| [Subscriptions](/services/subscriptions/) | a method that returns a feed the caller keeps |
| [Testing Against a Fake](/services/testing-with-a-fake/) | `#[architect::service(fake)]`: a generated fake that records calls and answers what the test says |
| [What a Feature Needs](/services/what-a-feature-needs/) | `#[derive(architect::Deps)]`: a struct of handles, built from implementations |
| [Tracing a Service](/services/tracing-a-service/) | `Traced`: a span round every call, added once where the app is built |

A service that only has sync methods doesn't need the macro to work: a plain trait and `Arc<dyn Trait>`, as on the rest of this page, is the same thing written by hand. Use the macro anyway. The fake, the handle type and the tracing come with it, and a service usually grows an `async` method later.

## Rules

- **A service is a trait in a contract crate, declared with `#[architect::service(fake)]`.** That gives it its handle (`…Ref`) and its fake. Its error enum lives next to it (see [Expected Errors](/error-management/expected-errors/)).
- **What a function needs are its parameters. What a service needs is its `Deps` struct**, one field per service, passed to its constructor.
- **A trait never mentions an implementation's dependencies.** Config and other services go to the implementation's constructor.
- **Async service methods are plain `async fn`.** The macro makes the trait usable as `dyn`; nobody writes `BoxFuture` by hand.
- **Services are supplied in one place**, the assembly crate (or a test), never looked up from a global, a static or a type map.
