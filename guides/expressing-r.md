# Expressing Effect's `R` in Rust

In `Effect<A, E, R>`, `R` is the set of services a program still needs. Effect gives you three things with it:

1. **The requirements are visible in the type.**
2. **You can't run a program until `R` is empty** (`never`).
3. **`provide` removes requirements one at a time**, in any order, anywhere in the program's construction.

Rust can do all three. The question is how much type machinery each one costs. `examples/r-patterns` has each approach as a module, all solving the same task (archive stale notes, needing a store and a clock). Each has a test, and each has a `compile_fail` doctest showing that leaving out a dependency doesn't compile:

```sh
cd examples/r-patterns && cargo test   # 8 tests, 5 compile_fail doctests
```

## The options

| # | Approach | Gives you | Cost | Module |
|---|---|---|---|---|
| 1 | **Parameters** | 1, 2 | Long argument lists in deep call trees | `params.rs` |
| 2 | **`Has*` bounds on an environment** | 1, 2 | One small trait per service, and an `impl` per environment | `has.rs` |
| 3 | **`where Dep: FromRef<S>`** (axum) | 1, 2, sub-environments | Concrete handle types; misleading errors from the blanket impl | `from_ref.rs` |
| 4 | **A "missing state" parameter** (axum's `Router<S>`) | 1, 2, and grouping before supplying | One state type per group | `missing.rs` |
| 5 | **A type-level list shrunk by `.provide()`** | 1, 2, 3: Effect, fully | Type-level lists; breaks down when combining programs | `hlist.rs` |
| 6 | **Ambient thread-local** (tokio's runtime) | none | Missing dependencies panic at run time | `ambient.rs` |

### 1. Parameters

```rust
pub fn archive_stale(repo: &impl NoteRepo, clock: &impl Clock, max_age: u64) -> Result<usize, RepoError>
```

The requirements are the signature. Use this for most functions. It stops working well only when a long-lived service needs many dependencies and passes them through many layers.

### 2. `Has*` bounds

```rust
pub trait HasNotes { type Notes: NoteRepo; fn notes(&self) -> &Self::Notes; }
pub trait HasClock { type Clock: Clock;    fn clock(&self) -> &Self::Clock; }

pub fn archive_stale(env: &(impl HasNotes + HasClock)) -> Result<usize, RepoError>
```

`impl HasNotes + HasClock` is `R`. The binary's `App` struct implements every `Has*`; a test's environment implements them with fakes. Leaving one out is a plain error: "the trait bound `OnlyNotes: HasClock` is not satisfied". Hand the pieces down (`env.notes()`), not `env`, so inner functions stay honest.

### 3. `FromRef` (axum)

```rust
pub fn archive_stale<S>(state: &S) -> Result<usize, RepoError>
where
    Notes: FromRef<S>,
    Time: FromRef<S>,
```

`Notes` and `Time` are concrete handles (`Notes(Rc<dyn NoteRepo>)`), so the feature is generic only over the state type, not over implementations. It's the same idea as 2, but the dependency says how to get itself out of a state, so one app state can serve features that each name different pieces.

**The catch, measured:** axum's blanket `impl<T: Clone> FromRef<T> for T` hurts error messages. With `Time: FromRef<NoClock>` missing, rustc settles on `S = Time` and reports "mismatched types: expected `&Time`, found `&NoClock`", which doesn't mention the real problem. I checked that adding the missing impl makes it compile, so the cause is right; only the message is wrong. Without the blanket impl, or with `#[diagnostic::on_unimplemented]` on your own trait, the error is clear.

### 4. A "missing state" parameter (axum's `Router<S>`)

```rust
pub struct Jobs<S = ()> { … }
impl<S> Jobs<S> {
    pub fn job(self, job: impl Fn(&S) -> …) -> Self;
    pub fn merge(self, other: Jobs<S>) -> Self;
    pub fn with_state<S2>(self, state: S) -> Jobs<S2>;
}
impl Jobs<()> { pub fn run_all(&self) -> … }   // only Jobs<()> runs
```

Features return `Jobs<AppState>` without calling `with_state`, sets are merged, and `main` supplies the state once. `run_all` doesn't exist on `Jobs<AppState>`, so leaving out the state is a compile error. Use this for anything that's registered and run later: routes, actions, jobs, plugin factories.

### 5. Effect itself: a type-level list

```rust
pub fn archive_stale() -> Eff<usize, RepoError, Reqs![Notes, Time]> { … }

archive_stale()
    .provide(time(clock))      // any order: the position is inferred
    .provide(notes(repo))
    .run()                     // only exists on Eff<_, _, Reqs![]>
```

This is the full Effect model. `Reqs![Notes, Time]` is `HCons<Notes, HCons<Time, HNil>>`, and `.provide(x)` uses the trick from frunk's `Plucker`: a trait `Pluck<T, I>` whose index type `I` (`Here`, `There<Here>`, …) the compiler infers, so it finds and removes `T` wherever it sits. With `#[diagnostic::on_unimplemented]`, providing something the program doesn't need says "this program does not require `String`".

**Where it breaks down:** combining programs. Effect merges requirement types with a TypeScript union, which removes duplicates for free. Rust can concatenate two lists (`Eff::zip`), but it can't remove duplicates on stable without specialization. When two zipped programs both need `Time`, the list holds it twice, inference can't pick one, and you name the index by hand (`.provide::<_, Here>(…)`; see the `zip` test). Programs are also boxed closures, and type errors print nested `HCons` types.

### 6. Ambient (the counterexample)

A function whose signature mentions only a repo reads the clock from a thread-local. It compiles, then panics in a test: "no clock set". tokio does this on purpose for its runtime ([lessons](lessons-from-tokio-axum-tower.md#tokio-an-ambient-runtime-and-why-apps-shouldnt-copy-it)), but features shouldn't.

## Recommendation

- **Functions:** parameters (1). Most code needs nothing else.
- **Services and features with several dependencies:** `Has*` bounds (2), or `FromRef` (3) when one app state serves many features that each need different parts of it. Put the `Has*` / handle types in the contract crate, next to the trait they expose.
- **Things registered now and run later** (routes, actions, jobs, extension factories): the missing-state parameter (4). Features return `Thing<AppState>`, and `main` calls `with_state` once.
- **Effect-style lists (5):** as a way to understand the model, or for a small closed set of programs. Not as the app's backbone: `async`/`?` already sequence work, and Rust can't remove duplicate requirements when programs combine.
- **Ambient (6):** never for services in feature code. It's acceptable inside an implementation crate that wraps a runtime.

All of 1 to 4 meet the [crate graph](crate-graph.md) rule: the feature names traits or handle types from contract crates, and only the binary names implementations. So a changed implementation recompiles that crate and the binary.

## How this maps to Studio and architect

- architect's `#[architect::service]` traits are option 2 waiting to happen: add a generated `Has<Service>` trait per service, and feature code can say `env: &(impl HasNotes + HasSettings)`.
- The Action List, extension registries and Signal's FX and plugin registrations are option 4: register against `Registry<AppState>`, and supply the state once in the binary.
- `LayerGraph`'s string-based `requires` / `provides` is the run-time version of what options 2 to 5 check at compile time. Keep it only for graphs put together at run time ([architect evaluation](../evaluations/architect.md)).
