---
name: rust-style
description: FastTrackStudios Rust style, as a review. Use when writing or reviewing Rust in an FTS repo (Studio, Signal, Drive, Task, architect) and the work adds or changes a crate or feature folder, a service, a real-time processor, an action, a piece of state, an error type, telemetry, or a performance claim.
---

# Rust style: the review

The style guide is `../../docs/content/` (served at http://127.0.0.1:4000 when `ddc serve` runs in that repo). Its patterns are built and measured in `../../examples/daw-lite`; the macros are in `../../architect`; the layout check is `../../tools/layout`. This skill is the review that guide implies: one question per concern, what **yes** looks like, and the page to read when the answer is no.

The guide is alive. When the work in front of you needs something it doesn't cover, or shows a rule to be wrong, **change the guide in the same piece of work**: the page, this skill's question, and the check if a machine can enforce it. A rule learned and not written down gets learned again.

## Steps

1. **Name what changed**, in the guide's words: a *contract*, an *implementation*, a *service*, a *controller/processor pair*, an *action*, a *kind of state*, an *error*, a *meter*, a *screen*. Pick the sections below that those words appear in. Layout and Tests always apply.
2. **Answer every question in those sections with evidence**: a `file:line`, or the output of a command. "It looks fine" is not an answer.
3. **For each no: fix it, or report it** with the question, the evidence and the page. Done when every question in every picked section has a yes or a reported no.

## Layout

Every crate is exactly one kind, declared in its manifest (`[package.metadata.style] kind`).

| Kind | Is | May depend on |
|---|---|---|
| contract | values, actions, the rule for each action, errors, service traits. `no_std`, bare name (`transport`) | contracts |
| library | pure code | contracts, libraries |
| implementation | does a contract's job (`transport-engine`, `timeline-doc`) | contracts, libraries |
| fake | an in-memory implementation, for tests | contracts, libraries (and is allowed in anyone's `[dev-dependencies]`) |
| conformance | a contract's promises, as `suite!` every implementation runs (`timeline-conformance`) | contracts, libraries (and only from `[dev-dependencies]`) |
| ui (a screen) | UI for one idea | contracts, libraries, ui |
| assembly | names implementations and wires them, for one app on one platform. No logic | all of the above |
| app | a binary | its own assemblies, ui, libraries, contracts |

- Does `cargo xtask layout` pass? It checks the table above, that contracts are `no_std`, that no crate `pub use`s another workspace crate, that nothing outside an app holds a process-wide instance, the folders, conformance, the budget, and the per-build cap on implementations. A workspace without it: add it (`layout = { path or git to tools/layout }`, one line in xtask's `main`).
- Did a count in `layout-budget.txt` go up? Then the commit says why, and `cargo xtask layout --record` was run on purpose.
- Is every **implementation used by assemblies only**? Measure: `touch` its `lib.rs`, rebuild the apps, count `Compiling` lines. Yes is itself, an assembly and the apps.
- Is it in `features/<area>/<feature>/`, named for what a person would call it, with what an area shares in `shared/`? Shared across apps (the song document, sync) it's still filed by domain, never under the app that first needed it.
- **Several apps:** is each app `apps/<app>/` (one binary package, platform from the target) with its wiring in `apps/<app>/<platform>-assembly/`? Does each app use only its own assemblies, and never another app? One app inside another (Signal in Session) goes through a contract the host defines, implemented in a feature crate the host's assembly names.
- New crate: was it made with `cargo xtask new <kind> <name>`?

Read: `getting-started/crate-layout.md`, `getting-started/builds.md`, `getting-started/adding-a-feature.md`.

## Service, controller or processor?

They answer different questions, so one feature can be more than one.

| The code… | It is | Built with |
|---|---|---|
| is called by other crates | a **service**: a trait in the contract crate | `#[architect::service(fake)]`; callers hold `XRef` in a `#[derive(architect::Deps)]` struct |
| has a deadline (an audio block, a video frame, a lighting tick) | a **processor**, plus the **controller** everything else holds | `#[architect::processor]` |
| is both | the controller **implements** the service trait | `impl transport::Transport for TransportController` |
| is neither | a function in a library, or a rule in the contract | nothing |

A controller is not a kind of service. A **service** is what other crates are allowed to know: a trait. A **controller** is how you reach a real-time thread: a concrete handle, known only to its own crate and the assembly. A media store is a service with no controller. A meter's reader is a controller with no service.

- Does each consumer depend on the **contract**, never on the crate that implements it?
- Does every service have a **fake**, and is each consumer tested against it?
- Is the service wrapped in `Traced` **once, in the assembly**?

Read: `services/defining-services.md`, `services/what-a-feature-needs.md`, `services/testing-with-a-fake.md`, `real-time/controller-processor.md`.

## Processors

- Is every field that crosses declared by its kind?

  | It is | Attribute | Because |
  |---|---|---|
  | a **command**: do this once, in order | `#[command]` | each one counts |
  | a **value** going in: only the latest matters | `#[value]` | a queue would fall behind and fill |
  | **state** coming out, and subscribers are woken | `#[state]` | a change must never be lost |
  | a **measurement** | `#[measure]` | read at the reader's pace |

- Is `process` free of allocation, locks, waiting, logging and panics, **proved** by a test using `rt::assert_no_alloc` that runs while another thread drives the controller?
- Is the processor tested by calling `process` by hand and comparing **frames**, with no device, thread or sleep?
- Is it added to the audio thread through `Meters::add`, so it is timed on its own and its name and latency come from `Processor`?
- Does it follow the document through a controller, never read it?

Read: `real-time/controller-processor.md`, `real-time/following-the-document.md`, `real-time/state-everywhere.md`.

## Actions

- Is everything a person or program can do an **enum variant** in a contract, with one pure `apply` that decides what it does and when it is refused?
- Does every front end (UI, CLI, MCP, HTTP) send the **same value** to one `execute`?
- Is every `match` on our own enums exhaustive, with no `_ =>` arm?
- Is an action stored by diffing before and after `apply`, so storage names no action?

Read: `actions/_index.md`.

## State

- Can you name each field's **kind**: Document, Presence, Room, Device, View, Derived, Measurement?
- Is Document state changed only by actions, Presence in the document's units and never saved, Derived state computed where it's shown and never sent?
- Is undo a property of the document, per person, one step per gesture?
- On a screen: is the session **outside** reactive state, with one signal per thing drawn, each set only when its value changes?

Read: `state/kinds.md`, `state/undo.md`, `collaboration/documents.md`, `collaboration/one-session-every-device.md`.

## Errors

- Is an expected error an enum in the contract (`thiserror`), carrying the data a caller needs?
- Is a bug a panic, with `expect("why this can't happen")`?
- Does an error reach a screen as a **value**, turned into words only where it's drawn?
- Does every ignored result (`let _ =`) say in a comment why ignoring is safe?
- `eyre` only in apps; `anyhow` nowhere.

Read: `error-management/two-kinds-of-errors.md`, `error-management/expected-errors.md`, `error-management/showing-errors-in-the-ui.md`.

## Observability

- Does every service call have a span (through `Traced`), and every free function that matters `#[tracing::instrument]`?
- Is every metric's name a **constant in one list**, used as `{ metric::NAME } = value`?
- Is the real-time thread measured without logging: every processor **timed**, wake-up lateness recorded, reported every few seconds as metrics split by `processor`?
- Does every screen count its own frames, long frames and root re-renders, show them, and report them?
- Is there **one** setup function, called first in each app's `main`, exporting OTLP to the collector (which forwards to OpenObserve)?
- Never logged: secrets, unbounded values, anything from inside `process`.

Read: `observability/logging.md`, `observability/tracing.md`, `observability/metrics.md`, `observability/real-time.md`, `observability/screens.md`, `services/tracing-a-service.md`.

## Performance claims

- Does every claim ("faster", "doesn't allocate", "recompiles three crates") have a **number**, and the **command** that produced it next to it?
- Is the claim kept true by a test with a bound, so a regression fails?

Read: `observability/performance.md`.

## Tests

- Does each crate have the tests its kind owes (the table in `testing/_index.md`): rules with plain values, consumers against fakes, gestures as pure functions, processors by hand with the allocator counting?
- Are the crate's tests **modules of its library** (`#[cfg(test)] mod tests;`, files in `src/tests/`), one test program per crate? Only a test that starts a whole app, crosses processes or machines, or takes seconds is in `tests/integration/main.rs`, with `#[ignore = "integration: …"]`.
- Does every implementation of a contract, fakes included, run the same **conformance** tests?
- For a port: were the old tests ported first, and does the crate have at least the tests it had?
- Was each new check seen to **fail** once, for the right reason?
- Does anything shared by several devices have a convergence test with lost messages?
- Do the tests run without sleeps, devices or a network, in seconds?
- In a docs page: does every quoted excerpt start with `// path/to/file` and match that file word for word? Check: `cargo test --manifest-path docs/tests/Cargo.toml`.

Read: `testing/_index.md`.
