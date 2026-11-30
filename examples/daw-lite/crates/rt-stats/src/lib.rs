//! How long each block took, measured on the real-time thread and read
//! anywhere else.
//!
//! A real-time thread can't log, trace or lock. So it records into plain
//! atomics ([`Recorder::record`]: a few adds, no allocation), and whoever
//! wants the numbers takes a [`Snapshot`] at their own pace: a `/stats`
//! route, a metrics exporter, a test.
//!
//! Durations go into buckets that double in width (under 1 µs, under 2,
//! under 4 … ), so percentiles are right to within a factor of two across
//! nanoseconds to seconds, in 32 counters.
//!
//! [`timed`] wraps one processor so every call is measured on its own:
//! that's how an engine knows which processor in a chain costs what.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::sync::Arc;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use serde::Serialize;

const BUCKETS: usize = 32;

#[derive(Default)]
struct Shared {
    blocks: AtomicU64,
    total_nanos: AtomicU64,
    /// The budgets of every block recorded, added up.
    total_budget_nanos: AtomicU64,
    /// The budget of the latest block.
    budget_nanos: AtomicU64,
    max_nanos: AtomicU64,
    over_budget: AtomicU64,
    /// `buckets[n]` counts durations under 2ⁿ microseconds (and not under 2ⁿ⁻¹).
    buckets: [AtomicU64; BUCKETS],
}

/// Make the pair: the recorder for the real-time thread, the reader for
/// everyone else.
pub fn block_stats() -> (Recorder, Reader) {
    let shared = Arc::new(Shared::default());
    (Recorder(shared.clone()), Reader(shared))
}

/// The real-time thread's side.
pub struct Recorder(Arc<Shared>);

impl Recorder {
    /// Record one block that took `nanos`, against a budget of
    /// `budget_nanos` (the block's own length in time). Real-time safe.
    pub fn record(&self, nanos: u64, budget_nanos: u64) {
        let shared = &self.0;
        shared.blocks.fetch_add(1, Relaxed);
        shared.total_nanos.fetch_add(nanos, Relaxed);
        shared.total_budget_nanos.fetch_add(budget_nanos, Relaxed);
        shared.budget_nanos.store(budget_nanos, Relaxed);
        shared.max_nanos.fetch_max(nanos, Relaxed);
        if nanos > budget_nanos {
            shared.over_budget.fetch_add(1, Relaxed);
        }
        let micros = nanos / 1_000;
        let bucket = (u64::BITS - micros.leading_zeros()) as usize; // 0 for under 1 µs
        shared.buckets[bucket.min(BUCKETS - 1)].fetch_add(1, Relaxed);
    }
}

/// Everyone else's side. Cheap to clone.
#[derive(Clone)]
pub struct Reader(Arc<Shared>);

/// The numbers at one moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Snapshot {
    pub blocks: u64,
    /// How much of the time available was used, on average: 100 would mean
    /// every block took its whole budget. What a DAW shows as "CPU".
    pub load_percent: f64,
    /// The same for the single longest block.
    pub peak_load_percent: f64,
    pub mean_micros: f64,
    /// Half of all blocks took less than this.
    pub p50_micros: u64,
    /// 99 in 100 blocks took less than this.
    pub p99_micros: u64,
    pub max_micros: f64,
    /// Blocks that took longer than their budget: each is an audible glitch.
    pub over_budget: u64,
}

impl Reader {
    pub fn snapshot(&self) -> Snapshot {
        let shared = &self.0;
        let blocks = shared.blocks.load(Relaxed);
        let mut counts = [0u64; BUCKETS];
        for (count, bucket) in counts.iter_mut().zip(&shared.buckets) {
            *count = bucket.load(Relaxed);
        }
        // The upper edge of the bucket that holds the given share of blocks.
        let percentile = |share: f64| {
            let (mut seen, target) = (0u64, (blocks as f64 * share) as u64);
            for (n, count) in counts.iter().enumerate() {
                seen += count;
                if seen > target {
                    return 1u64 << n;
                }
            }
            0
        };
        let share = |nanos: u64, of: u64| if of == 0 { 0.0 } else { nanos as f64 / of as f64 * 100.0 };
        Snapshot {
            blocks,
            load_percent: share(shared.total_nanos.load(Relaxed), shared.total_budget_nanos.load(Relaxed)),
            peak_load_percent: share(shared.max_nanos.load(Relaxed), shared.budget_nanos.load(Relaxed)),
            mean_micros: if blocks == 0 { 0.0 } else { shared.total_nanos.load(Relaxed) as f64 / blocks as f64 / 1_000.0 },
            p50_micros: percentile(0.50),
            p99_micros: percentile(0.99),
            max_micros: shared.max_nanos.load(Relaxed) as f64 / 1_000.0,
            over_budget: shared.over_budget.load(Relaxed),
        }
    }
}

/// A processor with a stopwatch round it.
#[cfg(feature = "std")]
pub struct Timed<P> {
    processor: P,
    recorder: Recorder,
}

/// Wrap `processor` so each call through [`Timed::run`] is measured. The
/// reader goes to whoever reports.
#[cfg(feature = "std")]
pub fn timed<P>(processor: P) -> (Timed<P>, Reader) {
    let (recorder, reader) = block_stats();
    (Timed { processor, recorder }, reader)
}

#[cfg(feature = "std")]
impl<P> Timed<P> {
    /// Do one block of work with the processor, and record how long it
    /// took against `budget_nanos`. Real-time safe: reading the clock isn't
    /// a system call, and recording is a few atomic adds.
    #[inline]
    pub fn run<R>(&mut self, budget_nanos: u64, work: impl FnOnce(&mut P) -> R) -> R {
        let began = std::time::Instant::now();
        let result = work(&mut self.processor);
        self.recorder.record(began.elapsed().as_nanos() as u64, budget_nanos);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reports_what_was_recorded() {
        let (recorder, reader) = block_stats();
        // 99 quick blocks (3 µs) and one slow one (9 ms), against a 5 ms budget.
        for _ in 0..99 {
            recorder.record(3_000, 5_000_000);
        }
        recorder.record(9_000_000, 5_000_000);

        let stats = reader.snapshot();
        assert_eq!((stats.blocks, stats.over_budget), (100, 1));
        assert_eq!(stats.p50_micros, 4, "3 µs is in the bucket under 4");
        assert_eq!(stats.p99_micros, 16_384, "the slow block: 9 ms is under 16.384 ms");
        assert_eq!(stats.max_micros, 9_000.0);
        assert!((stats.mean_micros - 92.97).abs() < 0.01);
        // 9,297,000 ns used of 100 × 5 ms available; the worst block used 180% of its own.
        assert!((stats.load_percent - 1.8594).abs() < 0.0001);
        assert_eq!(stats.peak_load_percent, 180.0);
    }

    #[test]
    fn a_timed_processor_is_measured_every_call() {
        let (mut doubler, reader) = timed(|x: u32| x * 2);
        assert_eq!(doubler.run(5_000_000, |double| double(21)), 42);
        assert_eq!(doubler.run(5_000_000, |double| double(4)), 8);
        assert_eq!(reader.snapshot().blocks, 2);
        assert_eq!(reader.snapshot().over_budget, 0);
    }

    #[test]
    fn an_empty_recorder_reads_as_zeroes() {
        let (_recorder, reader) = block_stats();
        assert_eq!(reader.snapshot().blocks, 0);
        assert_eq!(reader.snapshot().p99_micros, 0);
    }
}
