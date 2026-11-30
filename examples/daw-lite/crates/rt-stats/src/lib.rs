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
#![no_std]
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
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Snapshot {
    pub blocks: u64,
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
        Snapshot {
            blocks,
            mean_micros: if blocks == 0 { 0.0 } else { shared.total_nanos.load(Relaxed) as f64 / blocks as f64 / 1_000.0 },
            p50_micros: percentile(0.50),
            p99_micros: percentile(0.99),
            max_micros: shared.max_nanos.load(Relaxed) as f64 / 1_000.0,
            over_budget: shared.over_budget.load(Relaxed),
        }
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
    }

    #[test]
    fn an_empty_recorder_reads_as_zeroes() {
        let (_recorder, reader) = block_stats();
        assert_eq!(reader.snapshot().blocks, 0);
        assert_eq!(reader.snapshot().p99_micros, 0);
    }
}
