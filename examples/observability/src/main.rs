//! `cargo run`: an action, traced end to end, with a metric and an error.

use std::time::{Duration, Instant};

use observability::{meter, telemetry};
use tracing::instrument;

#[derive(Debug, thiserror::Error)]
enum ImportError {
    #[error("the file {name} is empty")]
    Empty { name: String },
}

/// One action. Its span is the one line you'll read about it.
#[instrument(skip_all, fields(file = name, clips = tracing::field::Empty), err)]
fn import(name: &str, bytes: &[u8]) -> Result<usize, ImportError> {
    if bytes.is_empty() {
        return Err(ImportError::Empty { name: name.to_string() });
    }
    let clips = decode(bytes);
    tracing::Span::current().record("clips", clips);
    tracing::info!(monotonic_counter.clips_imported = clips as u64, "imported");
    Ok(clips)
}

#[instrument(skip_all, fields(bytes = bytes.len()))]
fn decode(bytes: &[u8]) -> usize {
    std::thread::sleep(Duration::from_millis(20));
    bytes.len() / 4
}

fn main() -> Result<(), telemetry::TelemetryError> {
    let _telemetry = telemetry::init("observability-example")?;

    let _ = import("song.mid", &[0; 64]);
    let _ = import("empty.mid", &[]);

    // A stand-in for a real-time thread: 1,000 blocks, each timed.
    let (recorder, reader) = meter::block_stats();
    let before = reader.snapshot();
    let audio = std::thread::spawn(move || {
        let mut sum = 0.0_f32;
        for n in 0..1_000 {
            let began = Instant::now();
            sum += (0..256).map(|i| ((n * i) as f32).sin()).sum::<f32>();
            recorder.record(began.elapsed().as_nanos() as u64, 5_333_333);
        }
        sum
    });
    let _ = audio.join();
    meter::report("example", &reader.snapshot(), &before);
    Ok(())
}
