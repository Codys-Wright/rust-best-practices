//! Measurement: how this screen is performing.
//!
//! The screen counts its own frames, re-renders and incoming messages, and
//! about once a second turns them into a [`Perf`]. That goes two places:
//! a line at the bottom of the screen, and the engine, which reports it as
//! metrics. Nothing here is exact to the microsecond, and it doesn't need to
//! be: a stutter is a frame that took half again as long as its neighbours.

use session::Perf;

/// How often a report is made, in seconds.
const REPORT_EVERY: f64 = 1.0;
/// Longer than this between frames is a pause, not a frame.
const PAUSE_MS: f64 = 250.0;

/// Counts what has happened since the last report. Plain fields: a screen
/// runs on one thread.
pub struct FrameMeter {
    platform: &'static str,
    since_micros: f64,
    last_frame_micros: Option<f64>,
    /// The time between each frame and the one before, in milliseconds.
    intervals_ms: Vec<f64>,
    renders: u32,
    messages_in: u32,
}

impl FrameMeter {
    pub fn new(platform: &'static str, now_micros: f64) -> Self {
        Self { platform, since_micros: now_micros, last_frame_micros: None, intervals_ms: Vec::with_capacity(256), renders: 0, messages_in: 0 }
    }

    /// The screen's root re-rendered.
    pub fn rendered(&mut self) {
        self.renders += 1;
    }

    /// Messages were taken in from the session.
    pub fn took_in(&mut self, messages: usize) {
        self.messages_in += messages as u32;
    }

    /// Call once per screen refresh. Returns a report when one is due, and
    /// starts counting again.
    pub fn frame(&mut self, now_micros: f64) -> Option<Perf> {
        if let Some(last) = self.last_frame_micros.replace(now_micros) {
            let interval_ms = (now_micros - last) / 1_000.0;
            // A gap this long isn't a slow frame: the window was hidden or
            // the machine slept, and nothing was drawn at all.
            if interval_ms < PAUSE_MS {
                self.intervals_ms.push(interval_ms);
            }
        }
        let seconds = (now_micros - self.since_micros) / 1_000_000.0;
        if seconds < REPORT_EVERY || self.intervals_ms.is_empty() {
            return None;
        }
        let report = summarise(self.platform, seconds, &mut self.intervals_ms, self.renders, self.messages_in);
        (self.since_micros, self.renders, self.messages_in) = (now_micros, 0, 0);
        self.intervals_ms.clear();
        Some(report)
    }
}

/// Turn the time between frames into a report. A pure function, so the
/// arithmetic is tested without a screen.
pub fn summarise(platform: &str, seconds: f64, intervals_ms: &mut [f64], renders: u32, messages_in: u32) -> Perf {
    intervals_ms.sort_by(f64::total_cmp);
    let at = |share: f64| intervals_ms.get(((intervals_ms.len() as f64 * share) as usize).min(intervals_ms.len().saturating_sub(1))).copied().unwrap_or(0.0);
    let usual = at(0.5);
    Perf {
        platform: platform.to_owned(),
        seconds,
        frames: intervals_ms.len() as u32,
        frame_ms: usual,
        frame_p99_ms: at(0.99),
        frame_max_ms: intervals_ms.last().copied().unwrap_or(0.0),
        long_frames: intervals_ms.iter().filter(|interval| **interval > usual * 1.5).count() as u32,
        renders,
        messages_in,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steady_screen_reports_its_rate_and_no_long_frames() {
        let mut intervals = vec![16.7; 60];
        let perf = summarise("web", 1.002, &mut intervals, 12, 30);
        assert_eq!((perf.frames, perf.long_frames), (60, 0));
        assert!((perf.fps() - 59.88).abs() < 0.01);
        assert_eq!((perf.frame_ms, perf.frame_p99_ms, perf.frame_max_ms), (16.7, 16.7, 16.7));
    }

    #[test]
    fn a_stutter_is_counted_and_shows_as_the_longest_frame() {
        // 57 normal frames and one that took three frames' time.
        let mut intervals = vec![16.7; 57];
        intervals.push(50.1);
        let perf = summarise("web", 1.0, &mut intervals, 0, 0);
        assert_eq!(perf.long_frames, 1);
        assert_eq!((perf.frame_ms, perf.frame_max_ms), (16.7, 50.1));
    }

    #[test]
    fn the_meter_reports_once_a_second_and_starts_again() {
        let mut meter = FrameMeter::new("desktop", 0.0);
        meter.rendered();
        meter.took_in(3);
        let mut reports = Vec::new();
        for frame in 1..=125 {
            reports.extend(meter.frame(f64::from(frame) * 16_667.0)); // 60 Hz for a little over two seconds
        }
        assert_eq!(reports.len(), 2);
        assert_eq!((reports[0].frames, reports[0].renders, reports[0].messages_in), (59, 1, 3));
        assert_eq!((reports[1].renders, reports[1].messages_in), (0, 0), "counts start again");
    }

    #[test]
    fn a_hidden_window_is_a_pause_not_a_slow_frame() {
        let mut meter = FrameMeter::new("web", 0.0);
        for frame in 1..=30 {
            meter.frame(f64::from(frame) * 16_667.0);
        }
        // The tab is hidden for five seconds, then frames resume.
        let report = meter.frame(5_500_000.0).expect("a report is due");
        assert_eq!((report.frames, report.long_frames), (29, 0));
        assert!(report.frame_max_ms < 17.0);
    }
}
