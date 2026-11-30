//! What the pages claim about events, metrics and trace ids, asserted with
//! everything kept in memory. Nothing here touches a network.

use std::{collections::HashMap, io, sync::{Arc, Mutex}};

use opentelemetry::{global, trace::{TraceContextExt, TracerProvider}};
use opentelemetry_sdk::{
    metrics::{InMemoryMetricExporter, SdkMeterProvider, data::{AggregatedMetrics, MetricData}},
    propagation::TraceContextPropagator,
    trace::SdkTracerProvider,
};
use tracing::instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{fmt::{MakeWriter, format::FmtSpan}, layer::SubscriberExt};

/// Run `work` and return everything it logged, as text.
fn logged(work: impl FnOnce()) -> String {
    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);
    impl io::Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl<'a> MakeWriter<'a> for Buffer {
        type Writer = Buffer;
        fn make_writer(&'a self) -> Buffer {
            self.clone()
        }
    }
    let buffer = Buffer::default();
    let subscriber = tracing_subscriber::fmt().with_writer(buffer.clone()).with_ansi(false).without_time().with_span_events(FmtSpan::CLOSE).finish();
    tracing::subscriber::with_default(subscriber, work);
    String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap()
}

#[derive(Debug, thiserror::Error)]
#[error("no clip {id}")]
struct NoSuchClip {
    id: u64,
}

#[instrument(skip_all, fields(clip = id), err)]
fn remove_clip(id: u64) -> Result<(), NoSuchClip> {
    if id == 7 { Ok(()) } else { Err(NoSuchClip { id }) }
}

#[test]
fn an_error_is_logged_once_with_the_spans_fields() {
    let log = logged(|| {
        let _ = remove_clip(9);
    });
    assert!(log.contains("ERROR"), "{log}");
    assert!(log.contains("remove_clip{clip=9}"), "{log}");
    assert!(log.contains("no clip 9"), "{log}");
}

#[test]
fn a_field_on_an_event_is_a_metric() {
    let exporter = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
    let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));

    tracing::subscriber::with_default(subscriber, || {
        for clips in [3_u64, 4] {
            tracing::info!(monotonic_counter.clips_imported = clips, source = "file", "imported");
        }
    });
    provider.force_flush().unwrap();

    let mut total = None;
    for resource in exporter.get_finished_metrics().unwrap() {
        for metric in resource.scope_metrics().flat_map(|scope| scope.metrics()) {
            if let (true, AggregatedMetrics::U64(MetricData::Sum(sum))) = (metric.name() == "clips_imported", metric.data()) {
                total = sum.data_points().map(|point| point.value()).next();
            }
        }
    }
    assert_eq!(total, Some(7));
}

#[test]
fn turning_the_terminal_down_keeps_the_metrics() {
    use tracing_subscriber::{Layer, filter::LevelFilter};
    let exporter = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
    // As in `telemetry::init`: the console has its own filter (here: warnings only).
    let console = tracing_subscriber::fmt::layer().with_writer(io::sink).with_filter(LevelFilter::WARN);
    let subscriber = tracing_subscriber::registry().with(console).with(tracing_opentelemetry::MetricsLayer::new(provider.clone()));

    tracing::subscriber::with_default(subscriber, || tracing::debug!(monotonic_counter.frames_sent = 5_u64));
    provider.force_flush().unwrap();

    let exported = exporter.get_finished_metrics().unwrap();
    let names: Vec<&str> = exported.iter().flat_map(|r| r.scope_metrics()).flat_map(|s| s.metrics()).map(|m| m.name()).collect();
    assert_eq!(names, ["frames_sent"]);
}

#[test]
fn a_trace_continues_in_another_process() {
    let provider = SdkTracerProvider::builder().build();
    global::set_text_map_propagator(TraceContextPropagator::new());
    let subscriber = tracing_subscriber::registry().with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));

    tracing::subscriber::with_default(subscriber, || {
        // The sender: put the current span's identity into the message.
        let mut carried = HashMap::<String, String>::new();
        let sent = tracing::info_span!("send action");
        let context = sent.context();
        global::get_text_map_propagator(|propagator| propagator.inject_context(&context, &mut carried));
        assert!(carried.contains_key("traceparent"));

        // The receiver: its span becomes a child of the sender's.
        let received = tracing::info_span!("run action");
        let parent = global::get_text_map_propagator(|propagator| propagator.extract(&carried));
        received.set_parent(parent).unwrap();

        let (theirs, ours) = (sent.context(), received.context());
        assert_eq!(theirs.span().span_context().trace_id(), ours.span().span_context().trace_id());
    });
}

#[test]
fn the_recorder_counts_blocks_and_the_ones_over_budget() {
    let (recorder, reader) = observability::meter::block_stats();
    // 99 quick blocks (3 µs) and one slow one (9 ms), against a 5 ms budget.
    for _ in 0..99 {
        recorder.record(3_000, 5_000_000);
    }
    recorder.record(9_000_000, 5_000_000);

    let stats = reader.snapshot();
    assert_eq!((stats.blocks, stats.over_budget), (100, 1));
    assert_eq!(stats.p50_micros, 4); // 3 µs is in the bucket under 4
    assert_eq!(stats.max_micros, 9_000.0);
}
