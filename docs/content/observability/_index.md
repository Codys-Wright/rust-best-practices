+++
title = "Observability"
weight = 40
+++

How we find out what a program did: which action ran, what it touched, how long it took, why it failed, and whether it's as fast as we say.

One crate does the writing: [`tracing`](https://docs.rs/tracing). A function gets a span, things that happen inside it are events with named fields, and a number we want to chart is one more field. Library crates depend on `tracing` and nothing else. One function in each app's `main` decides where it all goes: the terminal, and an OpenTelemetry collector when one is configured.

| Page | What it answers |
|---|---|
| [Logging](/observability/logging/) | What happened? Events with named fields, one complete line per action |
| [Tracing](/observability/tracing/) | What called what, and where did the time go? Spans, across threads and processes, and the one setup function |
| [Metrics](/observability/metrics/) | How many, how big, how long, over time? A number is a field on an event |
| [Performance: Proving a Claim](/observability/performance/) | Is it as fast as we say? A claim needs a number, and a number needs a command anyone can run again |
| [Observing a Real-time Thread](/observability/real-time/) | How do you measure a thread that mustn't log? |
| [Measuring a Screen](/observability/screens/) | Is the UI smooth, and if not, why? Frame rates, stutters and re-renders from every screen |
| [Tracking Tasks](/observability/tracking-tasks/) | What's running in the background, and did it end? |

Everything on these pages runs in `examples/observability`: `cargo run`, `cargo test`, `cargo bench`.
