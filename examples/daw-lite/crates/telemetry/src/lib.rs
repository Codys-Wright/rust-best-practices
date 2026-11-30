//! Telemetry for the whole app, in two parts.
//!
//! [`metric`] is every metric's name, in one list. A metric is a field on a
//! `tracing` event, and its name is the field's name, so a misspelt name
//! would quietly start a new metric. Using these constants makes that a
//! compile error, and makes this file the answer to "what do we measure?".
//!
//! ```ignore
//! tracing::info!({ metric::DOCUMENT_CHANGES } = 1_u64, "document changed");
//! ```
//!
//! [`setup`] (the `setup` feature, apps only) is the one function that
//! decides where spans, events and metrics go.
#![cfg_attr(not(feature = "setup"), no_std)]

#[cfg(feature = "setup")]
pub mod setup;

/// Every metric. The prefix is the kind: `monotonic_counter.` only goes up,
/// `counter.` goes up and down, `gauge.` is a reading, `histogram.` is a
/// spread of values.
pub mod metric {
    // ── the session ──
    /// Changes to the document the engine took in.
    pub const DOCUMENT_CHANGES: &str = "monotonic_counter.document_changes";
    /// The size of each change, in bytes.
    pub const DOCUMENT_CHANGE_BYTES: &str = "histogram.document_change_bytes";
    /// Clips on the timeline now.
    pub const TIMELINE_CLIPS: &str = "gauge.timeline_clips";
    /// Batches of changes imported. One per batch, however many changes.
    pub const DOCUMENT_IMPORTS: &str = "monotonic_counter.document_imports";
    /// How many changes each imported batch held.
    pub const IMPORT_CHANGES: &str = "histogram.import_changes";
    /// Presence messages passed on.
    pub const PRESENCE_FRAMES: &str = "monotonic_counter.presence_frames";
    /// Actions the engine refused. Split by `reason`.
    pub const ACTIONS_REFUSED: &str = "monotonic_counter.actions_refused";
    /// Browser tabs connected now.
    pub const CONNECTIONS_OPEN: &str = "counter.connections_open";

    // ── the audio thread. Split by `processor`. ──
    pub const PROCESSOR_BLOCKS: &str = "monotonic_counter.processor_blocks";
    /// Blocks that took longer than the block lasts. Each is a glitch.
    pub const PROCESSOR_BLOCKS_OVER_BUDGET: &str = "monotonic_counter.processor_blocks_over_budget";
    /// The share of the block's time used, on average: a DAW's "CPU".
    pub const PROCESSOR_LOAD_PERCENT: &str = "gauge.processor_load_percent";
    pub const PROCESSOR_PEAK_LOAD_PERCENT: &str = "gauge.processor_peak_load_percent";
    pub const PROCESSOR_BLOCK_P50_US: &str = "gauge.processor_block_p50_us";
    pub const PROCESSOR_BLOCK_P99_US: &str = "gauge.processor_block_p99_us";
    pub const PROCESSOR_BLOCK_MAX_US: &str = "gauge.processor_block_max_us";
    /// Frames the processor delays its output by.
    pub const PROCESSOR_LATENCY_FRAMES: &str = "gauge.processor_latency_frames";
    pub const CLIPS_SOUNDING: &str = "gauge.clips_sounding";

    // ── screens. Split by `platform`. Histograms: several screens report. ──
    pub const UI_FPS: &str = "histogram.ui_fps";
    /// The usual time between frames, in milliseconds.
    pub const UI_FRAME_MS: &str = "histogram.ui_frame_ms";
    pub const UI_FRAME_P99_MS: &str = "histogram.ui_frame_p99_ms";
    pub const UI_FRAME_MAX_MS: &str = "histogram.ui_frame_max_ms";
    pub const UI_FRAMES: &str = "monotonic_counter.ui_frames";
    /// Frames that took half again as long as usual: visible stutters.
    pub const UI_LONG_FRAMES: &str = "monotonic_counter.ui_long_frames";
    /// Times a screen's root re-rendered.
    pub const UI_RENDERS: &str = "monotonic_counter.ui_renders";
    pub const UI_MESSAGES_IN: &str = "monotonic_counter.ui_messages_in";
}
