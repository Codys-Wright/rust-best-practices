//! The numbers on the Performance and Real-time pages. `cargo bench`.

use std::time::Instant;

use divan::{AllocProfiler, Bencher, black_box};
use observability::meter;
use transport::{TransportAction, TransportState};

// Counts allocations in every benchmark, next to its time.
#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

/// Recording one block's duration on the real-time thread.
#[divan::bench]
fn record_block(bencher: Bencher) {
    let (recorder, _reader) = meter::block_stats();
    bencher.bench_local(|| recorder.record(black_box(42_000), black_box(5_333_333)));
}

/// Reading the clock twice, which is what timing a block costs.
#[divan::bench]
fn clock_twice() -> u128 {
    let started = Instant::now();
    black_box(started.elapsed().as_nanos())
}

/// daw-lite's transport: one 256-frame block while playing.
#[divan::bench]
fn transport_block(bencher: Bencher) {
    let (controller, mut processor) = transport_engine::transport(TransportState::new(120.0, 1.0e9), 48_000);
    controller.execute(TransportAction::Play).unwrap();
    bencher.bench_local(|| black_box(processor.process(black_box(256))));
}

#[tracing::instrument(skip_all, fields(clip = id))]
fn traced(id: u64) -> u64 {
    id + 1
}

/// An instrumented function with nobody listening.
#[divan::bench]
fn span_nobody_listening() -> u64 {
    traced(black_box(7))
}

/// The same function with a subscriber that records the span.
#[divan::bench(sample_size = 1000)]
fn span_recorded(bencher: Bencher) {
    use tracing_subscriber::layer::SubscriberExt;
    let subscriber = tracing_subscriber::registry().with(tracing_subscriber::fmt::layer().with_writer(std::io::sink));
    tracing::subscriber::with_default(subscriber, || bencher.bench_local(|| traced(black_box(7))));
}

/// A metric written as a field on an event, through `MetricsLayer`.
#[divan::bench(sample_size = 1000)]
fn metric_as_event(bencher: Bencher) {
    use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider};
    use tracing_subscriber::layer::SubscriberExt;
    let provider = SdkMeterProvider::builder().with_periodic_exporter(InMemoryMetricExporter::default()).build();
    let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider));
    tracing::subscriber::with_default(subscriber, || {
        bencher.bench_local(|| tracing::info!(monotonic_counter.clips_imported = black_box(1_u64), source = "file"));
    });
}

/// The same metric through an OpenTelemetry counter held in a variable.
#[divan::bench(sample_size = 1000)]
fn metric_as_instrument(bencher: Bencher) {
    use opentelemetry::{KeyValue, metrics::MeterProvider};
    use opentelemetry_sdk::metrics::{InMemoryMetricExporter, SdkMeterProvider};
    let provider = SdkMeterProvider::builder().with_periodic_exporter(InMemoryMetricExporter::default()).build();
    let counter = provider.meter("bench").u64_counter("clips_imported").build();
    let attributes = [KeyValue::new("source", "file")];
    bencher.bench_local(|| counter.add(black_box(1), &attributes));
}
