# Evaluation: architect's DI and construction

Reviewed against [crate graph](../guides/crate-graph.md) and [dependency injection](../guides/dependency-injection.md). Sources: `architect:docs/content/architecture/construction.md`, `architect:docs/content/architecture/idioms.md` (§6–§8), `architect:crates/architect/src/resource.rs`, `architect:crates/architect/src/plan.rs`, `architect:crates/architect/src/layer.rs`, `architect:boundaries.toml`.

## Keep

- **The service trait is the single source of truth, and every client implements it.** `#[architect::service]` gives a trait, and the vox and HTTP clients both `impl` it, so one scenario test (`scenario(&impl Greeter)`) runs in process, over vox and over HTTP. This is Effect's "swap the layer, keep the program" with the compiler checking it. It's architect's best idea.
- **Inject the transport, not the backend** (idioms §7). The screens program against the client trait, and only the app root chooses `Remote` or `Local`. That's a composition root.
- **`Scope` with async finalizers run in reverse order.** Rust has no async `Drop`, so this fills a real gap. Keep it, and make `scope.defer` the usual way to register cleanup.
- **Typed errors per service**, with a `Transport` variant so clients can implement the trait.
- **`Schedule` and its `TestClock`.**
- **`boundaries.toml` with ratcheted baselines.** It's the right enforcement tool. Extend it with the rule that only listed crates may depend on an implementation crate (crate graph, Rule 7).

## Change

- **`Resource` combinators (`and_then`, `zip`, `map`, `map_err`).** The docs say "no `Effect<A,E,R>` monad", but a lazy recipe value with `and_then` is half of one. Rust already has the readable form: an `async fn build(scope: &Scope) -> Result<Backend, E>` written top to bottom with `?`, and `tokio::try_join!` in place of `zip`. Closure chains are harder to read, borrow and debug (errors and backtraces point into combinators). Recommendation: document plain constructors as the default, keep `acquire_release` as a thin helper over `scope.defer`, and deprecate the chain combinators.
- **`SharedResource` (build once, memoized).** In a statically wired app, build the pool once in `main` and clone the `Arc`. Laziness and memoization only matter when the graph is put together at runtime. Keep it for that case and say so in the docs.
- **The `architect` umbrella crate.** About 19k lines in one crate with features for transports, hosts and servers. It's the same shape as `daw/standalone`, softened because consumers pin it by tag (changes arrive only on a bump) and because `boundaries.toml` checks the L0 default set. Watch it: if features in Studio start turning on `server` or `host` through shared crates, split the server side out (`architect-host`) rather than adding more features.

## Drop, or limit to runtime graphs

- **`LayerGraph` / `LayerNode` (requires and provides as strings).** For wiring known when the code is written, this re-checks at runtime what the type checker already guarantees, and a typo becomes a runtime diagnostic instead of a compile error. It belongs only where the graph really is dynamic, as with extensions loaded from a registry. Restate it in the docs as the extension planner, not part of building a backend.

## Missing

- **Runtime services in contracts.** There's no `Clock` / `Spawn` contract that feature code is told to use; `Schedule` uses `tokio::time` natively. Adding a small `rt-api` (DI guide, "The runtime is a service too") is what lets an app swap runtimes, or step time in tests, without editing features.
- **A written rule for implementation dependents.** architect's L0/L4 rows constrain contracts and UI, but nothing says "only binaries depend on implementation crates". Studio's `daw` → `daw-standalone` drift (89 dependents) is the result of not having that rule.

## Overall

architect has the right core: services as traits, clients that implement them, and the transport chosen at the root. The parts worth rethinking are the ones that copy Effect's *mechanics* (lazy recipe values, a string-keyed planner) rather than its *idea*. In Rust the idea needs only traits in small crates, constructors in implementation crates and one `main` that calls them, because `async`/`?` and the type checker already provide what Effect has to build itself.
