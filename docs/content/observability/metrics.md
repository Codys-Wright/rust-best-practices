+++
title = "Metrics"
weight = 3
+++

A metric is a number we want to watch over time: how many, how big, how long. We write one the same way we write a log line, as a field on a `tracing` event, with a prefix that says what kind of number it is:

```rust
# fn main() {
# let clips = 16_u64;
tracing::info!(monotonic_counter.clips_imported = clips, source = "file", "imported");
# }
```

That event is a log line, an event on the current span in the trace, and an increase of the `clips_imported` counter, with `source="file"` as an attribute. There's one thing to write and nothing to keep in sync.

It also means a library crate needs only `tracing` to have metrics. The layer that turns these fields into OpenTelemetry instruments is installed by the app's [setup function](/observability/tracing/), and without it the field is just a field.

## The four kinds

| Prefix | Kind | It answers | Examples |
|---|---|---|---|
| `monotonic_counter.` | a count that only goes up | how many times did this happen? | clips imported, frames sent, actions refused |
| `counter.` | a count that goes up and down | how many are there right now, counted by adding and removing? | connections open, clips sounding |
| `gauge.` | a value as it is now | what is it at this moment? | queue depth, memory in use, a block's worst time |
| `histogram.` | a spread of values | how are they distributed: typical, worst, 99th percentile? | how long an import took, how many changes in a batch |

## Counting things that happened

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
/// One span per import. The event inside it is also the metric.
#[tracing::instrument(skip_all, fields(file = name))]
fn import(name: &str, bytes: &[u8]) -> u64 {
    let clips = bytes.len() as u64 / 4;
    tracing::info!(monotonic_counter.clips_imported = clips, "imported");
    clips
}

# fn main() {
let metrics = measured(|| {
    import("verse.mid", &[0; 12]);
    import("chorus.mid", &[0; 16]);
});
assert_eq!(metrics["clips_imported"], 7.0); // 3, then 4
# }
```

`measured` is a test helper, folded away here and shown in full under [Reading a metric in a test](#reading-a-metric-in-a-test).

## Counting what's there now

A `counter.` takes negative numbers. Add when something arrives, subtract when it leaves, and the total is how many there are:

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
fn connected() {
    tracing::info!(counter.connections_open = 1, "peer connected");
}
fn disconnected() {
    tracing::info!(counter.connections_open = -1, "peer disconnected");
}

# fn main() {
let metrics = measured(|| {
    connected();
    connected();
    connected();
    disconnected();
});
assert_eq!(metrics["connections_open"], 2.0);
# }
```

If something else already knows the number (a queue knows its length), report it as a gauge instead of keeping a second count that can drift:

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
# fn main() {
# let queue = vec![1, 2, 3];
let metrics = measured(|| {
    tracing::debug!(gauge.outbox_depth = queue.len() as u64, "outbox");
});
assert_eq!(metrics["outbox_depth"], 3.0);
# }
```

A metric is recorded whatever the event's level and whatever `RUST_LOG` says. The level only decides whether the line is also printed, so a number that changes often can be a `debug!` event and still be charted.

## Spreads: how long, how big

One average hides the slow cases, and the slow cases are usually the question. A histogram keeps a count per range of values, so the backend can give the median, the 99th percentile and the worst.

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
use std::time::Instant;

fn import_batch(changes: &[u32]) {
    let began = Instant::now();
    let _total: u32 = changes.iter().sum(); // the work
    tracing::info!(
        histogram.import_ms = began.elapsed().as_secs_f64() * 1_000.0,
        histogram.import_changes = changes.len() as u64,
        "imported a batch"
    );
}

# fn main() {
let metrics = measured(|| {
    import_batch(&[1; 200]);
    import_batch(&[1; 400]);
});
assert_eq!(metrics["import_ms.count"], 2.0);
assert_eq!(metrics["import_changes"], 600.0); // the sum of what was recorded
# }
```

Three things about histograms:

- **You often don't need one for time.** Every span already has a duration, and a trace viewer can chart the durations of all spans with one name. Add a histogram when you need the number on a dashboard or in an alert, or when the thing timed isn't a span.
- **Record time in milliseconds, as `f64`.** The default ranges (0, 5, 10, 25, 50, 75, 100, 250, 500, 750, 1000, 2500, 5000, 7500, 10000) are made for milliseconds. Anything finer (microseconds per block) needs its own ranges.
- **Ranges are set in the app's setup function**, since only it knows OpenTelemetry. A *view* matches a metric by name:

```rust
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
use opentelemetry_sdk::metrics::{Aggregation, Instrument, SdkMeterProvider, Stream};

/// Ranges for metrics the defaults don't suit.
fn ranges(instrument: &Instrument) -> Option<Stream> {
    let boundaries = match instrument.name() {
        "import_changes" => vec![1.0, 10.0, 100.0, 1_000.0, 10_000.0],
        _ => return None, // everything else keeps the defaults
    };
    Stream::builder().with_aggregation(Aggregation::ExplicitBucketHistogram { boundaries, record_min_max: true }).build().ok()
}

# fn main() {
# let exporter = InMemoryMetricExporter::default();
let provider = SdkMeterProvider::builder()
    .with_view(ranges)
#     .with_periodic_exporter(exporter.clone())
    // .with_periodic_exporter(...) as in the setup function
    .build();
# let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
# tracing::subscriber::with_default(subscriber, || tracing::info!(histogram.import_changes = 600_u64));
# provider.force_flush().unwrap();
# let exported = exporter.get_finished_metrics().unwrap();
# let metric = exported[0].scope_metrics().flat_map(|scope| scope.metrics()).next().unwrap();
# let AggregatedMetrics::U64(MetricData::Histogram(histogram)) = metric.data() else { panic!("not a histogram") };
# let point = histogram.data_points().next().unwrap();
# assert_eq!(point.bounds().collect::<Vec<_>>(), [1.0, 10.0, 100.0, 1_000.0, 10_000.0]);
# assert_eq!(point.bucket_counts().collect::<Vec<_>>(), [0, 0, 0, 1, 0, 0]); // 600 is in "100 to 1,000"
# }
```

## Attributes: splitting a metric

Every other field on the event becomes an attribute of the metric, and each combination of values is charted separately:

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
#[derive(Debug, Clone, Copy)]
enum Refusal {
    AlreadyPlaying,
    PastTheEnd,
}

fn refused(why: Refusal) {
    // `?why` records the variant's name: "AlreadyPlaying", "PastTheEnd".
    tracing::warn!(monotonic_counter.actions_refused = 1_u64, reason = ?why, "refused");
}

# fn main() {
let metrics = measured(|| {
    refused(Refusal::AlreadyPlaying);
    refused(Refusal::AlreadyPlaying);
    refused(Refusal::PastTheEnd);
});
assert_eq!(metrics["actions_refused"], 3.0);
assert_eq!(metrics["actions_refused.series"], 2.0); // one series per reason
# }
```

That's how to answer "which kind of failure happens most": one counter, with the error's variant as an attribute.

**An attribute must have few possible values.** Each distinct value is a new series that the backend stores forever. An enum variant, a track number, `true`/`false` are fine. A clip id, a peer id, a file name or an error message are not: with those, one metric becomes a million. Ids go on the **span**, where each one costs nothing extra. A useful test: could you list every value the attribute can take? If not, it isn't an attribute.

The fields of the surrounding span are *not* added to the metric, so putting `clip = id` on a span is always safe.

What describes the whole process (which service, which version, which machine) isn't an attribute on each event. It's the `Resource` in the setup function, and it's attached to everything the process exports.

## Names

| Rule | Example |
|---|---|
| lower case with underscores, the thing first and then what's measured | `clips_imported`, `connections_open` |
| the unit is the last word, when there is one | `import_ms`, `document_bytes`, `processor_block_max_us` |
| one name, one meaning, one type, everywhere | never `import_ms` as an integer in one crate and a float in another |
| counters are named for what's counted, in the plural | `actions_refused`, not `refuse_count` |

The type matters: all the values recorded under one name must be the same type, so write `1_u64` or `1.0` deliberately. Whole numbers are `u64`; anything measured is `f64`.

**One list of names.** A metric's name is a field name, so a misspelt one doesn't fail: it quietly starts a second metric. In an app with more than a handful, keep every name as a constant in one module, and use the constant as the field name (the braces tell `tracing` to use the constant's value):

```rust
pub mod metric {
    /// Changes to the document the engine took in.
    pub const DOCUMENT_CHANGES: &str = "monotonic_counter.document_changes";
    /// The size of each change, in bytes.
    pub const DOCUMENT_CHANGE_BYTES: &str = "histogram.document_change_bytes";
}

# fn main() {
# let bytes = [0_u8; 40];
tracing::info!({ metric::DOCUMENT_CHANGES } = 1_u64, { metric::DOCUMENT_CHANGE_BYTES } = bytes.len() as u64, "document changed");
# }
```

Now a typo is a compile error, and that module is the answer to "what do we measure?". daw-lite's is `examples/daw-lite/crates/telemetry/src/lib.rs`: 28 names, each with a line saying what it means.

## Reading a metric in a test

A metric that backs a claim is behaviour, so a test reads it. The helper installs the metrics layer for one closure, with an exporter that keeps everything in memory:

```rust
use std::collections::HashMap;

use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
use tracing_subscriber::layer::SubscriberExt;

/// Run `work` and return each counter's total, by name.
fn counted(work: impl FnOnce()) -> HashMap<String, u64> {
    let exporter = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
    let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
    tracing::subscriber::with_default(subscriber, work);
    provider.force_flush().unwrap();

    let mut totals = HashMap::new();
    for resource in exporter.get_finished_metrics().unwrap() {
        for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
            if let AggregatedMetrics::U64(MetricData::Sum(sum)) = metric.data() {
                totals.insert(metric.name().to_string(), sum.data_points().map(|point| point.value()).sum());
            }
        }
    }
    totals
}

# fn main() {
let totals = counted(|| tracing::info!(monotonic_counter.clips_imported = 3_u64));
assert_eq!(totals["clips_imported"], 3);
# }
```

`opentelemetry_sdk` needs its `testing` feature for the in-memory exporter, and it's a dev-dependency of the crate whose test this is. Like the log helper, it's short enough to copy.

## A metric that proves a claim

The claim, from [A Hundred People in One Session](/collaboration/scaling/): *however many changes arrive in a frame, a device imports them as one batch.* A comment can say that. A counter proves it, and keeps proving it after the next refactor:

```rust
# use std::collections::HashMap;
# use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}};
# use tracing_subscriber::layer::SubscriberExt;
# /// Run `work` and return what it measured: each metric's total (or latest
# /// value, for a gauge), plus `name.count` for histograms and `name.series`
# /// for how many attribute combinations it has.
# fn measured(work: impl FnOnce()) -> HashMap<String, f64> {
#     let exporter = InMemoryMetricExporter::default();
#     let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
#     let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));
#     tracing::subscriber::with_default(subscriber, work);
#     provider.force_flush().unwrap();
#     let mut out = HashMap::new();
#     macro_rules! read {
#         ($name:expr, $data:expr) => {
#             match $data {
#                 MetricData::Sum(sum) => {
#                     out.insert($name.to_string(), sum.data_points().map(|p| p.value() as f64).sum());
#                     out.insert(format!("{}.series", $name), sum.data_points().count() as f64);
#                 }
#                 MetricData::Gauge(gauge) => {
#                     out.insert($name.to_string(), gauge.data_points().map(|p| p.value() as f64).last().unwrap_or(0.0));
#                 }
#                 MetricData::Histogram(histogram) => {
#                     out.insert($name.to_string(), histogram.data_points().map(|p| p.sum() as f64).sum());
#                     out.insert(format!("{}.count", $name), histogram.data_points().map(|p| p.count() as f64).sum());
#                 }
#                 _ => {}
#             }
#         };
#     }
#     for resource in exporter.get_finished_metrics().unwrap() {
#         for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
#             match metric.data() {
#                 AggregatedMetrics::U64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::I64(data) => read!(metric.name(), data),
#                 AggregatedMetrics::F64(data) => read!(metric.name(), data),
#             }
#         }
#     }
#     out
# }
/// Takes in everything that arrived since the last frame.
fn take_in(arrived: &mut Vec<Vec<u8>>) {
    if arrived.is_empty() {
        return;
    }
    let changes = std::mem::take(arrived);
    // ... import them, as one batch ...
    tracing::debug!(monotonic_counter.document_imports = 1_u64, histogram.import_changes = changes.len() as u64, "imported");
}

# fn main() {
let metrics = measured(|| {
    // Three frames. 600 changes arrive across them.
    for arriving in [250, 0, 350] {
        let mut inbox = vec![vec![0u8; 8]; arriving];
        take_in(&mut inbox);
    }
});
assert_eq!(metrics["document_imports"], 2.0);  // one per frame that had anything
assert_eq!(metrics["import_changes"], 600.0);  // and nothing was dropped
# }
```

The same two numbers on a dashboard show the claim holding in a real session: `import_changes` divided by `document_imports` is the batch size, and it should rise with the number of people while imports per second stays at the frame rate.

More on turning claims into numbers: [Performance: Proving a Claim](/observability/performance/).

## What this costs, and the exception

Measured with `cargo bench` in `examples/observability` (the machine and the full table are on the [Performance](/observability/performance/) page):

| | Median |
|---|---|
| A metric as a field on an event (`metric_as_event`) | 105 ns |
| The same counter through an OpenTelemetry instrument held in a variable (`metric_as_instrument`) | 41 ns |

The event form is about two and a half times the cost, because it finds the instrument by name each time. At a few hundred a second that's nothing, and it's what we use. Two exceptions:

- **A loop that records many thousands of times a second** holds the instrument: `opentelemetry::global::meter("crate").u64_counter("name").build()`, kept in a field. That crate then depends on `opentelemetry`, so it's an app or an implementation crate, never a contract.
- **A real-time thread records nothing this way.** It writes to atomics, and the control side reports them (see [Observing a Real-time Thread](/observability/real-time/)).

## Rules

- **A metric is a field on a `tracing` event**: `monotonic_counter.`, `counter.`, `gauge.` or `histogram.`, then the name.
- **Only the app's setup function names OpenTelemetry.** Histogram ranges and the process's `Resource` are set there.
- **Attributes have few possible values, and you can list them.** Ids, names and messages go on the span.
- **Names are lower case with underscores and end in the unit.** One name has one type.
- **Time is recorded in milliseconds as `f64`**, unless the metric has its own ranges.
- **Prefer the span's own duration to a histogram** unless a dashboard or an alert needs the number.
- **A claim about behaviour gets a metric, and the metric gets a test.**
- **Nothing in `process` records a metric.**
