+++
title = "Default Services"
weight = 2
+++

Effect provides five services without being asked: `Clock`, `ConfigProvider`, `Console`, `Random` and `Tracer`. A program can use them and still have `Requirements` of `never`, and any of them can be swapped for one effect, for example a seeded `Random` in a test.

Rust's standard library and ecosystem provide the same capabilities, but as globals: `SystemTime::now()`, `std::env::var`, `println!`, `rand::rng()`, `tracing`. A global can't be swapped for one test, so **we don't use the first four from code that has behaviour to test**. A clock and a random source are services like any other, defined in the `platform` contract, and the assembly crate supplies the real ones. Only tracing stays global, because observing a program never changes what it does.

| Effect default | Ours | Why |
|---|---|---|
| `Clock` | `platform::Clock`, passed in. `platform-std` is the real one, `platform-fake`'s `ManualClock` moves only when a test moves it | Code that reads the time must be testable at a chosen time |
| `Random` | a `Random` service, passed in. Seeded in tests | Same reason: a test needs a known sequence |
| `ConfigProvider` | a typed `Config` struct, parsed once in `main` and passed to constructors | Configuration is data, read once, not a service queried at run time |
| `Console` | nothing in library code. Binaries write output; everything else uses `tracing` | Printing from library code can't be filtered or captured |
| `Tracer` | `tracing`, global | It only observes. Tests can still scope a subscriber with `tracing::subscriber::with_default` |

## Using the defaults

Effect's program uses `Clock` and `Console`, and still has no requirements:

```ts
import { Effect, Clock, Console } from "effect"

//      ┌─── Effect<void, never, never>
//      ▼
const program = Effect.gen(function* () {
  const now = yield* Clock.currentTimeMillis
  yield* Console.log(`Application started at ${new Date(now)}`)
})

Effect.runFork(program)
// Output: Application started at <current time>
```

Ours asks for a clock and returns the message. The binary prints it.

```rust
# use std::time::{Duration, SystemTime, UNIX_EPOCH};
pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}

pub fn started_message(clock: &dyn Clock) -> String {
    let secs = clock.now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("Application started at {secs}")
}

/// The real clock (in `platform-std`).
pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// A clock stopped at a chosen moment (in `platform-fake`).
pub struct FixedClock(pub SystemTime);
impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        self.0
    }
}

# fn main() {
// In main:
println!("{}", started_message(&SystemClock));

// In a test:
let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
assert_eq!(started_message(&FixedClock(at)), "Application started at 1700000000");
# }
```

> **Where Rust differs.** Effect's defaults cost nothing to use: they're not in the type. Ours cost a parameter. In exchange, every use of the time or randomness is visible in a signature, and a test controls it. With Effect, swapping a default is opt-in; ours can't be forgotten.

## Overriding Default Services

Effect swaps a default for one effect with `Effect.provideService`, or a helper such as `Random.withSeed`. In Rust you pass a different implementation. Here's a seeded one:

```ts
import { Effect, Random } from "effect"

// A program that logs a random number
const program = Effect.gen(function* () {
  console.log(yield* Random.next)
})

Effect.runSync(program)
// Example Output: 0.23208633934454326 (varies each run)

// Override the Random service with a seeded generator
const override = program.pipe(Random.withSeed("myseed"))

Effect.runSync(override)
// Output: 0.10428056576185751 (consistent output with the seed)
```

```rust
# use std::sync::Mutex;
# use rand::{Rng, SeedableRng, rngs::StdRng};
pub trait Random: Send + Sync {
    fn next(&self) -> f64;
}

/// The real one: a fresh, unpredictable sequence.
pub struct SystemRandom;
impl Random for SystemRandom {
    fn next(&self) -> f64 {
        rand::rng().random()
    }
}

/// The same sequence every time for the same seed.
pub struct SeededRandom(Mutex<StdRng>);
impl SeededRandom {
    pub fn new(seed: u64) -> Self {
        Self(Mutex::new(StdRng::seed_from_u64(seed)))
    }
}
impl Random for SeededRandom {
    fn next(&self) -> f64 {
        self.0.lock().unwrap().random()
    }
}

pub fn program(random: &dyn Random) -> f64 {
    random.next()
}

# fn main() {
println!("{}", program(&SystemRandom)); // varies each run

let a = program(&SeededRandom::new(42));
let b = program(&SeededRandom::new(42));
assert_eq!(a, b); // the seed makes it deterministic
# }
```

## Rules

- **No `SystemTime::now()`, `Instant::now()`, `rand::rng()` or `std::env::var` outside a binary or an implementation of `platform`.** Take a `Clock` or `Random`, or a field of `Config`.
- **No `println!`, `eprintln!` or `dbg!` outside a binary's output code.** Use `tracing`.
- **`tracing` is the one global**, because it only observes. See Observability (not written yet).
