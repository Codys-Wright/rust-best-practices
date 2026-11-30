//! How a real-time thread measures itself.
//!
//! `process` can't log, allocate or lock. So it writes numbers into
//! atomics that were allocated up front, and a thread on the control side
//! reads them now and then and turns them into events and metrics.
//!
//! This is daw-lite's `rt-stats` crate with one addition, [`report`].

use std::sync::{Arc, atomic::{AtomicU64, Ordering::Relaxed}};

const BUCKETS: usize = 32;

#[derive(Default)]
struct Shared {
    blocks: AtomicU64,
    total_nanos: AtomicU64,
    max_nanos: AtomicU64,
    over_budget: AtomicU64,
    /// `buckets[n]` counts blocks that took under 2ⁿ microseconds (and not under 2ⁿ⁻¹).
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
    /// `budget_nanos` (the block's own length in time). A few atomic adds:
    /// no allocation, no lock, no system call.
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

/// The numbers at one moment, since the pair was made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub blocks: u64,
    pub mean_micros: f64,
    /// Half of all blocks took less than this.
    pub p50_micros: u64,
    /// 99 in 100 blocks took less than this.
    pub p99_micros: u64,
    pub max_micros: f64,
    /// Blocks that took longer than their budget.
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

/// The control side's job: now and then, say what the real-time thread
/// did, as one event. Its numbers are metrics too (see `telemetry::init`).
pub fn report(processor: &'static str, now: &Snapshot, before: &Snapshot) {
    tracing::info!(
        processor,
        monotonic_counter.processor_blocks = now.blocks - before.blocks,
        monotonic_counter.processor_blocks_over_budget = now.over_budget - before.over_budget,
        gauge.processor_block_p50_us = now.p50_micros,
        gauge.processor_block_p99_us = now.p99_micros,
        gauge.processor_block_max_us = now.max_micros,
        "processor report"
    );
}
