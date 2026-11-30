//! MIDI clock that follows the transport, sample-accurately.
//!
//! [`MidiClock`] runs on the audio thread, right after the transport, on the
//! same clock. For each block it works out which clock ticks (24 per beat)
//! fall inside the block and on which frame, so the timing never depends on
//! another thread waking up.
#![no_std]
#![forbid(unsafe_code)]

use transport::Block;

pub const TICKS_PER_BEAT: f64 = 24.0;
pub const TICK: u8 = 0xF8;
pub const START: u8 = 0xFA;
pub const CONTINUE: u8 = 0xFB;
pub const STOP: u8 = 0xFC;

/// One MIDI real-time message, and the frame of the block it belongs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidiEvent {
    pub frame: u32,
    pub status: u8,
}

/// Where the clock sends its messages. Called on the audio thread, so an
/// implementation must not allocate, lock or block.
pub trait MidiOut {
    fn send(&mut self, event: MidiEvent);
}

#[derive(Debug, Default)]
pub struct MidiClock {
    was_playing: bool,
}

impl MidiClock {
    pub fn process(&mut self, block: &Block, out: &mut impl MidiOut) {
        if block.playing != self.was_playing {
            let status = match (block.playing, block.start_beats == 0.0) {
                (true, true) => START,
                (true, false) => CONTINUE,
                (false, _) => STOP,
            };
            out.send(MidiEvent { frame: 0, status });
            self.was_playing = block.playing;
        }
        let (start, end) = (block.start_beats * TICKS_PER_BEAT, block.end_beats * TICKS_PER_BEAT);
        if !block.playing || end <= start {
            return;
        }
        // The first whole tick at or after the block's start.
        let mut tick = start as u64;
        if (tick as f64) < start {
            tick += 1;
        }
        while (tick as f64) < end {
            // Rounded to the nearest frame.
            let frame = ((tick as f64 - start) / (end - start) * f64::from(block.frames) + 0.5) as u32;
            out.send(MidiEvent { frame: frame.min(block.frames - 1), status: TICK });
            tick += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    use transport::{TransportAction, TransportState};

    impl MidiOut for Vec<MidiEvent> {
        fn send(&mut self, event: MidiEvent) {
            self.push(event);
        }
    }

    const RATE: u64 = 48_000;
    const FRAMES: u32 = 256;

    /// Run `blocks` blocks of a playing transport; return each message with
    /// its frame counted from the start of playback.
    fn run(state: TransportState, blocks: u64) -> Vec<(u64, u8)> {
        let micros = |frames: u64| frames * 1_000_000 / RATE;
        let mut clock = MidiClock::default();
        let mut sent = Vec::new();
        for n in 0..blocks {
            let (from, to) = (n * u64::from(FRAMES), (n + 1) * u64::from(FRAMES));
            let block = Block { frames: FRAMES, playing: state.playing, start_beats: state.position_at(micros(from)), end_beats: state.position_at(micros(to)) };
            let mut out = Vec::new();
            clock.process(&block, &mut out);
            sent.extend(out.into_iter().map(|e| (from + u64::from(e.frame), e.status)));
        }
        sent
    }

    #[test]
    fn ticks_land_on_exact_frames_across_blocks() {
        // 120 bpm at 48 kHz: a beat is 24,000 frames, so a tick is every 1,000.
        let playing = TransportState::new(120.0, 64.0).apply(TransportAction::Play, 0).unwrap();
        let sent = run(playing, 100); // 25,600 frames
        assert_eq!(sent[0], (0, START));
        let ticks: Vec<u64> = sent.iter().filter(|(_, s)| *s == TICK).map(|(f, _)| *f).collect();
        let expected: Vec<u64> = (0..26).map(|k| k * 1_000).collect();
        assert_eq!(ticks, expected);
    }

    #[test]
    fn a_tick_that_falls_just_short_of_a_frame_is_rounded_onto_it() {
        // 0.1 beats is 2.4000000000000004 ticks, which puts tick 1 at frame 999.9999999999998.
        let block = Block { frames: 2_400, playing: true, start_beats: 0.0, end_beats: 0.1 };
        let mut out = Vec::new();
        MidiClock::default().process(&block, &mut out);
        let frames: Vec<u32> = out.iter().filter(|e| e.status == TICK).map(|e| e.frame).collect();
        assert_eq!(frames, [0, 1_000, 2_000]);
    }

    #[test]
    fn a_stopped_transport_sends_nothing() {
        assert!(run(TransportState::new(120.0, 64.0), 50).is_empty());
    }
}
