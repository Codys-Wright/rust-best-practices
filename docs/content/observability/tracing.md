+++
title = "Tracing"
weight = 2
+++

A **span** is one piece of work with a start, an end, a name and fields. Spans nest: a span opened while another is running is its child. A **trace** is one tree of spans, from the action that started it down to the last function it called, across threads and across processes.

Logs tell you something happened. A trace tells you where the time went and what called what, so it's the first thing we look at for "why was that slow" and "what did that action actually do".

Spans are made with [`tracing`](https://docs.rs/tracing), the same crate as [logging](/observability/logging/). An event logged inside a span is part of that span. They aren't two systems.

## Creating a span

```rust
use tracing::instrument;

/// The whole function is a span, named after it.
#[instrument(skip_all)]
fn program() {
    std::thread::sleep(std::time::Duration::from_millis(1));
}

# fn main() {
program();

// A span for part of a function: it lasts as long as the closure.
let total = tracing::info_span!("add up", items = 3).in_scope(|| 1 + 2 + 3);
# assert_eq!(total, 6);
# }
```

Adding a span changes nothing about the function's type or its result.

**Which functions get a span:**

- every method of a [service](/services/defining-services/). You don't write those: the service is wrapped in `Traced` once, where the app is built, and every call through it has a span (see [Tracing a Service](/services/tracing-a-service/));
- free functions that wait on the outside world (a file, a socket, another process): `#[tracing::instrument]`;
- anything you've ever asked "how long does that take" about: `#[tracing::instrument]`.

Small pure functions don't. A span costs about 3 ns when nobody's listening and about 300 ns when someone is (see [Performance](/observability/performance/)), so they're cheap, but a trace with ten thousand spans is hard to read. And nothing in `process` gets one (see [Observing a Real-time Thread](/observability/real-time/)).

daw-lite's `execute` is the model. One line on the service trait, and every transport action from the UI, the CLI, HTTP or an MCP client is a span named `action`, with the action as a field and the refusal recorded if there is one:

```rust,ignore
// examples/daw-lite/crates/transport/src/lib.rs
#[traced(name = "action", record(action))]
fn execute(&self, action: TransportAction) -> Result<(), TransportError>;
```

```text
 INFO action{action=Play}: close time.busy=6.02µs time.idle=8.52µs
ERROR action{action=Play}: failed error=already playing
```

(From the engine: `daw do play` twice. The second is refused, and the reason is inside its span.)

## Seeing spans

The terminal layer prints one line when each span closes. No exporter or collector is needed to see spans while you work:

```rust
# use std::{io, sync::{Arc, Mutex}};
use tracing_subscriber::fmt::format::FmtSpan;

#[tracing::instrument(skip_all)]
fn myspan() {
    std::thread::sleep(std::time::Duration::from_millis(100));
}

# fn main() {
# struct Sink(Arc<Mutex<Vec<u8>>>);
# impl io::Write for Sink {
#     fn write(&mut self, bytes: &[u8]) -> io::Result<usize> { self.0.lock().unwrap().extend_from_slice(bytes); Ok(bytes.len()) }
#     fn flush(&mut self) -> io::Result<()> { Ok(()) }
# }
# let text = Arc::new(Mutex::new(Vec::new()));
# let sink = text.clone();
# let stderr = move || Sink(sink.clone());
let subscriber = tracing_subscriber::fmt().with_span_events(FmtSpan::CLOSE).with_writer(stderr).finish();
# tracing::subscriber::with_default(subscriber, || {
myspan();
# });
# let log = String::from_utf8(text.lock().unwrap().clone()).unwrap();
# assert!(log.contains("myspan") && log.contains("close") && log.contains("time.busy"), "{log}");
# }
```

```text
2026-11-30T09:59:45.048950Z  INFO myspan: close time.busy=100ms time.idle=4.1µs
```

`time.busy` is how long the span was running. `time.idle` is how long it existed but wasn't (an async function waiting at an `.await`).

## A span that ends in an error

`err` on the attribute does it. When the function returns `Err`, the error is logged at error level with the span's fields, and the exported span is marked failed and carries an `exception` event with the error's message:

```rust
# use opentelemetry::trace::{Status, TracerProvider};
# use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
# use tracing_subscriber::layer::SubscriberExt;
use tracing::instrument;

#[derive(Debug, thiserror::Error)]
#[error("no clip {id}")]
pub struct NoSuchClip {
    id: u64,
}

#[instrument(skip_all, fields(clip = id), err)]
fn remove_clip(id: u64) -> Result<(), NoSuchClip> {
    Err(NoSuchClip { id })
}

# fn main() {
# let exported = InMemorySpanExporter::default();
# let provider = SdkTracerProvider::builder().with_simple_exporter(exported.clone()).build();
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("docs")));
# tracing::subscriber::with_default(subscriber, || {
let _ = remove_clip(9);
# });
# let spans = exported.get_finished_spans().unwrap();
# assert_eq!(spans[0].name, "remove_clip");
# assert!(matches!(spans[0].status, Status::Error { .. }));
# let event = &spans[0].events.events[0];
# assert_eq!(event.name, "exception");
# assert!(event.attributes.iter().any(|kv| kv.key.as_str() == "exception.message" && kv.value.as_str() == "no clip 9"));
# }
```

Combined with [typed errors](/error-management/expected-errors/), the trace shows which span failed and why, and every span above it that passed the error up with `?` and `err` shows the same failure at its own level.

## Adding fields as you learn them

```rust
use tracing::{Span, field::Empty, instrument};

/// A field that's filled in later is declared `Empty` up front.
#[instrument(skip_all, fields(file = name, clips = Empty))]
fn import(name: &str, bytes: &[u8]) -> usize {
    let clips = bytes.len() / 4;
    Span::current().record("clips", clips);
    clips
}

# fn main() {
# assert_eq!(import("song.mid", &[0; 64]), 16);
# }
```

A span's field names are fixed when it's created. Recording a field that wasn't declared does nothing, silently. So the attribute lists every field the span can have, which also makes the attribute the place to read what an action reports.

## Events inside a span

The same here. `tracing::info!` inside a span is exported as an event on that span, with its fields, at the moment it happened:

```rust
# use opentelemetry::trace::TracerProvider;
# use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
# use tracing_subscriber::layer::SubscriberExt;
#[tracing::instrument(skip_all)]
fn myspan() {
    tracing::info!(clips = 16, "imported");
}

# fn main() {
# let exported = InMemorySpanExporter::default();
# let provider = SdkTracerProvider::builder().with_simple_exporter(exported.clone()).build();
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("docs")));
# tracing::subscriber::with_default(subscriber, || {
myspan();
# });
# let spans = exported.get_finished_spans().unwrap();
# assert_eq!(spans[0].events.events[0].name, "imported");
# }
```

## Nesting

Calling an instrumented function from another one is all it takes:

```rust
# use opentelemetry::trace::TracerProvider;
# use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
# use tracing_subscriber::layer::SubscriberExt;
use tracing::instrument;

#[instrument(skip_all)]
fn child() {}

#[instrument(skip_all)]
fn parent() {
    child();
}

# fn main() {
# let exported = InMemorySpanExporter::default();
# let provider = SdkTracerProvider::builder().with_simple_exporter(exported.clone()).build();
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("docs")));
# tracing::subscriber::with_default(subscriber, || {
parent();
# });
# let spans = exported.get_finished_spans().unwrap(); // children finish first
# assert_eq!((spans[0].name.as_ref(), spans[1].name.as_ref()), ("child", "parent"));
# assert_eq!(spans[0].parent_span_id, spans[1].span_context.span_id());
# assert_eq!(spans[0].span_context.trace_id(), spans[1].span_context.trace_id());
# }
```

## Async code and spawned tasks

Two things to know.

**`#[instrument]` on an `async fn` just works.** The span is entered each time the future is polled and left at each `.await`.

**A spawned task starts with no span.** It's a new root unless you hand it one. `.in_current_span()` makes the task a child of whoever spawned it:

```rust
# use opentelemetry::trace::TracerProvider;
# use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
# use tracing_subscriber::layer::SubscriberExt;
use tracing::{Instrument, instrument};

#[instrument(skip_all)]
async fn save(clip: u64) {
    tokio::task::yield_now().await;
    tracing::info!(clip, "saved");
}

#[instrument(skip_all)]
async fn save_all() {
    // Without `.in_current_span()`, this `save` would be a trace of its own.
    let background = tokio::spawn(save(1).in_current_span());
    save(2).await;
    let _ = background.await;
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
# let exported = InMemorySpanExporter::default();
# let provider = SdkTracerProvider::builder().with_simple_exporter(exported.clone()).build();
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("docs")));
# let _installed = tracing::subscriber::set_default(subscriber);
save_all().await;
# let spans = exported.get_finished_spans().unwrap();
# let parent = spans.iter().find(|s| s.name == "save_all").unwrap();
# let saves: Vec<_> = spans.iter().filter(|s| s.name == "save").collect();
# assert_eq!(saves.len(), 2);
# assert!(saves.iter().all(|s| s.parent_span_id == parent.span_context.span_id()));
# }
```

Never hold `span.enter()` across an `.await`. The guard stays entered while the task is parked, and whatever else runs on that thread is recorded inside your span. Use `#[instrument]`, `.instrument(span)` or `span.in_scope(|| ...)`.

## One trace across processes

An action that starts in a UI and runs in the engine should be one trace. The sender puts the current span's identity into the message as a short string (the W3C `traceparent`), and the receiver opens a span that continues from it:

```rust
# use opentelemetry::trace::{TraceContextExt, TracerProvider};
# use opentelemetry_sdk::trace::SdkTracerProvider;
# use tracing_subscriber::layer::SubscriberExt;
use std::collections::HashMap;

use opentelemetry::global;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Sender: what to put in the message, next to the action.
fn trace_to_send() -> HashMap<String, String> {
    let mut carried = HashMap::new();
    let context = Span::current().context();
    global::get_text_map_propagator(|propagator| propagator.inject_context(&context, &mut carried));
    carried
}

/// Receiver: a span that continues the sender's trace. The parent has to
/// be set before the span is first entered; after that it's refused.
fn received(carried: &HashMap<String, String>) -> Span {
    let span = tracing::info_span!("received");
    let parent = global::get_text_map_propagator(|propagator| propagator.extract(carried));
    let _ = span.set_parent(parent);
    span
}

#[tracing::instrument(name = "action", skip_all)]
fn execute() -> opentelemetry::trace::TraceId {
#     use opentelemetry::trace::TraceContextExt;
    Span::current().context().span().span_context().trace_id()
}

# fn main() {
# let provider = SdkTracerProvider::builder().build();
# global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("docs")));
# tracing::subscriber::with_default(subscriber, || {
// In the UI:
let click = tracing::info_span!("click play");
let carried = click.in_scope(trace_to_send);
assert!(carried["traceparent"].starts_with("00-"));

// In the engine, when the message arrives: run the action inside the
// continued span, and its own span becomes part of the same trace.
let in_engine = received(&carried).in_scope(execute);

# let in_ui = click.context().span().span_context().trace_id();
assert_eq!(in_ui, in_engine); // one trace, from the click to the engine
# });
# }
```

Over HTTP the string travels as the `traceparent` header. For daw-lite's session frames, the plan is a `trace` field on `Frame::Action`, filled by `trace_to_send` in the UI and read by `received` in the hub, which calls `execute` inside that span. **That's a design. It isn't built**, and today a click in the browser and its `action` span in the engine are two traces.

Presence and document frames don't carry one. They aren't actions, and there are thirty of them a second.

## The one setup function

Everything above is library code that only knows `tracing`. Where it goes is decided once, in a function an app's `main` calls first:

```rust,no_run
use opentelemetry::{global, trace::TracerProvider};
use opentelemetry_otlp::{MetricExporter, SpanExporter};
use opentelemetry_sdk::{Resource, metrics::SdkMeterProvider, propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_subscriber::{EnvFilter, Layer, filter::LevelFilter, fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

/// Flushes what's still queued when dropped. Keep it alive for the whole of `main`.
pub struct Telemetry {
    export: Option<(SdkTracerProvider, SdkMeterProvider)>,
}

/// Spans and events are printed to stderr, one line per span when it
/// closes; `RUST_LOG` chooses how much. With `OTEL_EXPORTER_OTLP_ENDPOINT`
/// set, spans at info and above and every metric are also exported there.
pub fn init(service: &'static str) -> Result<Telemetry, opentelemetry_otlp::ExporterBuildError> {
    // RUST_LOG decides what's printed. It doesn't change what's exported.
    let printed = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let console = tracing_subscriber::fmt::layer().with_writer(std::io::stderr).with_span_events(FmtSpan::CLOSE).with_filter(printed);
    let registry = tracing_subscriber::registry().with(console);

    if std::env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT").is_none() {
        registry.init();
        return Ok(Telemetry { export: None });
    }

    let resource = Resource::builder().with_service_name(service).build();
    let traces = SdkTracerProvider::builder().with_batch_exporter(SpanExporter::builder().with_http().build()?).with_resource(resource.clone()).build();
    let metrics = SdkMeterProvider::builder().with_periodic_exporter(MetricExporter::builder().with_http().build()?).with_resource(resource).build();
    global::set_text_map_propagator(TraceContextPropagator::new());
    registry
        .with(tracing_opentelemetry::layer().with_tracer(traces.tracer(service)).with_filter(LevelFilter::INFO))
        .with(tracing_opentelemetry::MetricsLayer::new(metrics.clone())) // every metric, at any level
        .init();
    Ok(Telemetry { export: Some((traces, metrics)) })
}

impl Drop for Telemetry {
    fn drop(&mut self) {
        if let Some((traces, metrics)) = self.export.take() {
            let _ = traces.shutdown();
            let _ = metrics.shutdown();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _telemetry = init("daw-engine")?;
    // ... the rest of the app
    Ok(())
}
```

That's `examples/observability/src/telemetry.rs`, whole. What it decides:

- **No endpoint, no export.** Tests and a plain `cargo run` send nothing anywhere. Export turns on when the environment names a collector.
- **`RUST_LOG` changes what's printed, never what's exported.** Each layer has its own filter. Turning the terminal down to `warn` doesn't make traces or metrics disappear, and turning it up to `debug` doesn't flood the collector.
- **The exporters use their own threads**, so this works with or without an async runtime, and before one starts.
- **Dropping the guard flushes.** A program that exits without it loses its last few seconds of spans.
- **A failed export is reported**, as a warning from `opentelemetry-otlp` on stderr (its `internal-logs` feature). It never fails the app.

One thing it doesn't show, because the small example doesn't need it. In an app that also depends on `iroh`, the exporter's HTTP client is built without a TLS provider and panics on start ("No rustls crypto provider is configured"). The fix is one line before the exporters are built, which daw-lite's copy has (`examples/daw-lite/crates/telemetry/src/setup.rs`, shared by its apps):

```rust,ignore
// Harmless if one is already chosen.
let _ = rustls::crypto::ring::default_provider().install_default();
```

Each app has this function in its own crate. It's a few dozen lines of choices that belong to the app (which collector, what the service is called), so it's a pattern to copy, not a crate to depend on.

The crates, and only an app depends on the last four:

| Crate | Version | Who depends on it |
|---|---|---|
| `tracing` | 0.1 | every crate |
| `tracing-subscriber` | 0.3 | apps (and tests that read logs) |
| `tracing-opentelemetry` | 0.34 | apps |
| `opentelemetry`, `opentelemetry_sdk` | 0.33 | apps |
| `opentelemetry-otlp` | 0.33 | apps |

## Looking at traces on your machine

We look at traces, logs and metrics in [OpenObserve](https://openobserve.ai). Apps don't talk to it directly. They export to an OpenTelemetry Collector, and the collector forwards to OpenObserve:

- the **collector** listens on `127.0.0.1:4318`, which is what `OTEL_EXPORTER_OTLP_ENDPOINT` points at;
- **OpenObserve** is at `http://127.0.0.1:5080`: one UI over traces, logs and metrics, where every span field and metric attribute can be searched and charted.

The `telemetry` module from `devenv-fleet` runs both under `devenv up`, and sets the endpoint for every process it starts.

For a program you start by hand:

```sh
OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318 cargo run
```

The collector doesn't keep everything. It keeps a trace if it has an error, if it took longer than a threshold, or if a span has the field `keep = true`. So an action you always want to find later says so:

```rust
/// Every edit to the timeline is kept, however quick it was.
#[tracing::instrument(skip_all, fields(keep = true, clip = id))]
fn remove_clip(id: u64) {}
# fn main() { remove_clip(1); }
```

This repo's own `devenv.yaml` doesn't import the `telemetry` module yet. The example was checked against a collector another repo had started: after one `cargo run` with the endpoint set, the collector's file output (`~/.local/state/otelcol/telemetry.jsonl`) held the `import` and `decode` spans and the example's metrics.

daw-lite's engine is set up this way. Started with the endpoint set, its action spans, its per-processor metrics and each screen's frame rates all arrive in OpenObserve (see [Observing a Real-time Thread](/observability/real-time/) and [Measuring a Screen](/observability/screens/)).

Because apps only speak OTLP to a collector, changing where telemetry ends up is a change to the collector's configuration. Nothing in the code changes.

## Rules

- **A service is wrapped in `Traced` where the app is built.** Its methods don't carry `#[tracing::instrument]`.
- **`#[tracing::instrument(skip_all, fields(...))]` on free functions that wait on the outside world.**
- **`err` on every instrumented function that returns `Result`.**
- **Declare every field a span can have**, with `Empty` for the ones filled in later.
- **A spawned task gets `.in_current_span()`** (or `.instrument(span)`), or it's a trace of its own.
- **Never hold `span.enter()` across an `.await`.**
- **An action that crosses a process carries its `traceparent`.**
- **Mark what must always be findable with `keep = true`.**
- **Only an app's setup function names OpenTelemetry.** Everything else depends on `tracing` alone.
- **No spans, events or metrics from inside `process`.**
