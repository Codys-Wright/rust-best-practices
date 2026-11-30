+++
title = "Time, Randomness and Other Globals"
weight = 2
+++

Some capabilities are so common that the standard library and ecosystem hand them out as globals: the time (`SystemTime::now()`), configuration (`std::env::var`), output (`println!`), randomness (`rand::rng()`) and tracing (`tracing`). A global can't be swapped for one test, so **we don't use the first four from code that has behaviour to test**. A clock and a random source are services like any other, defined in the `platform` contract, and the assembly crate supplies the real ones. Only tracing stays global, because observing a program never changes what it does.

| Capability | What we use | Why |
|---|---|---|
| The time | `platform::Clock`, passed in. `platform-std` is the real one, `platform-fake`'s `ManualClock` moves only when a test moves it | Code that reads the time must be testable at a chosen time |
| Randomness | a `Random` service, passed in. Seeded in tests | Same reason: a test needs a known sequence |
| Configuration | a typed `Config` struct, parsed once in `main` and passed to constructors | Configuration is data, read once, not a service queried at run time |
| Output | nothing in library code. Binaries write output; everything else uses `tracing` | Printing from library code can't be filtered or captured |
| Tracing | `tracing`, global | It only observes. Tests can still scope a subscriber with `tracing::subscriber::with_default` |

## A clock is a parameter

A function that needs the time asks for a clock, and returns its message. The binary prints it.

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

> **What it costs.** One more parameter. In exchange, every use of the time or randomness is visible in a signature, and a test controls it. Nobody can forget to make a time-dependent function testable, because there's no other way to write it.

## A known sequence in tests

To control randomness in a test, pass a different implementation. Here's a seeded one:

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
- **`tracing` is the one global**, because it only observes. See [Observability](/observability/).
