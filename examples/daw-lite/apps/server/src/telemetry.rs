//! The one place that knows where spans, events and metrics go.
//!
//! Library crates only use `tracing`. An app calls [`init`] first thing in
//! `main` and keeps the guard until it exits.

use opentelemetry::{global, trace::TracerProvider};
use opentelemetry_otlp::{MetricExporter, SpanExporter};
use opentelemetry_sdk::{Resource, metrics::SdkMeterProvider, propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_subscriber::{EnvFilter, Layer, filter::LevelFilter, fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

/// Flushes what's still queued when dropped. Keep it alive for the whole of `main`.
pub struct Telemetry {
    export: Option<(SdkTracerProvider, SdkMeterProvider)>,
}

#[derive(Debug, thiserror::Error)]
#[error("couldn't set up the OTLP exporter: {0}")]
pub struct TelemetryError(#[from] opentelemetry_otlp::ExporterBuildError);

/// Spans and events are printed to stderr, one line per span when it
/// closes; `RUST_LOG` chooses how much. With `OTEL_EXPORTER_OTLP_ENDPOINT`
/// set (as `devenv up` sets it), spans at info and above and every metric
/// are also exported there.
pub fn init(service: &'static str) -> Result<Telemetry, TelemetryError> {
    // RUST_LOG decides what's printed. It doesn't change what's exported.
    // By default: ours at info, and only warnings from the libraries that
    // open spans of their own for every small step.
    let printed = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,loro_internal=warn,iroh=warn,iroh_relay=warn,iroh_gossip=warn,noq=warn,portmapper=warn,netwatch=warn"));
    let console = tracing_subscriber::fmt::layer().with_writer(std::io::stderr).with_span_events(FmtSpan::CLOSE).with_filter(printed);
    let registry = tracing_subscriber::registry().with(console);

    if std::env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT").is_none() {
        registry.init();
        return Ok(Telemetry { export: None });
    }

    // The exporter's HTTP client is built without a TLS provider when any
    // crate in the app (iroh, here) asks for that. Choose one before it's
    // built, or the client panics. Harmless if one is already chosen.
    let _ = rustls::crypto::ring::default_provider().install_default();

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
