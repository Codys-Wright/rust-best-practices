//! Plays the timeline's clips, as a Controller/Processor pair.
//!
//! - [`ClipPlayerController`] follows the document. Whenever the timeline
//!   changes, [`follow`](ClipPlayerController::follow) turns it into a
//!   *schedule* (what to play, sorted) and publishes it.
//! - [`ClipPlayerProcessor`] runs on the audio thread. Each block it takes
//!   the latest schedule and sends a note on where a clip starts and a note
//!   off where it ends, on the exact frame.
//!
//! The schedule crosses in a triple buffer: three lists that the two sides
//! pass around by swapping. The controller fills one and publishes it; the
//! processor swaps to the newest. Nothing is copied, allocated or freed on
//! the audio thread, the controller never waits, and if the document
//! changes ten times in one block the processor sees only the last.
//!
//! Each track plays one note ([`FIRST_NOTE`] and up) for as long as a clip
//! on it is under the playhead.

use std::sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}};

use midi::{MidiEvent, MidiOut};
use timeline::{Clip, ClipId, Timeline};
use transport::Block;
use triple_buffer::{Input, Output, triple_buffer};

/// Track 0 plays this note, track 1 the next, and so on.
pub const FIRST_NOTE: u8 = 60;
pub const VELOCITY: u8 = 100;
/// How many clips can sound at once. More than this are skipped.
pub const MAX_SOUNDING: usize = 32;

/// One clip, as the audio thread needs it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Voice {
    id: ClipId,
    start_beats: f64,
    end_beats: f64,
    note: u8,
}

impl From<&Clip> for Voice {
    fn from(clip: &Clip) -> Self {
        Voice { id: clip.id, start_beats: clip.start_beats, end_beats: clip.start_beats + clip.length_beats, note: FIRST_NOTE.saturating_add(clip.track as u8) }
    }
}

/// Make the pair. The processor goes to the audio thread.
pub fn clip_player() -> (ClipPlayerController, ClipPlayerProcessor) {
    let (schedule_in, schedule) = triple_buffer(&Vec::new());
    let sounding = Arc::new(AtomicU32::new(0));
    (
        ClipPlayerController { schedule: Arc::new(Mutex::new(schedule_in)), sounding: sounding.clone() },
        ClipPlayerProcessor { schedule, sounding: [None; MAX_SOUNDING], count: sounding },
    )
}

// ── the control half ─────────────────────────────────────────────────────

#[derive(Clone)]
pub struct ClipPlayerController {
    schedule: Arc<Mutex<Input<Vec<Voice>>>>,
    sounding: Arc<AtomicU32>,
}

impl ClipPlayerController {
    /// Play this timeline from now on. Call it whenever the document
    /// changes. It never waits for the audio thread, and can't fail.
    pub fn follow(&self, timeline: &Timeline) {
        let mut schedule = self.schedule.lock().expect("schedule lock");
        let voices = schedule.input_buffer_mut();
        voices.clear();
        voices.extend(timeline.clips().iter().map(Voice::from));
        voices.sort_by_key(|voice| voice.id); // the processor looks clips up by id
        schedule.publish();
    }

    /// Measurement: how many clips are sounding right now.
    pub fn sounding(&self) -> u32 {
        self.sounding.load(Ordering::Relaxed)
    }
}

// ── the real-time half ───────────────────────────────────────────────────

pub struct ClipPlayerProcessor {
    schedule: Output<Vec<Voice>>,
    /// The clips that have had a note on and no note off yet.
    sounding: [Option<Voice>; MAX_SOUNDING],
    count: Arc<AtomicU32>,
}

impl ClipPlayerProcessor {
    /// One block. Real-time safe: no allocation, no locks, no waiting.
    pub fn process(&mut self, block: &Block, out: &mut impl MidiOut) {
        let voices: &[Voice] = self.schedule.read(); // the newest schedule: a swap, not a copy
        let (start, end) = (block.start_beats, block.end_beats);
        // The frame a position falls on, rounded to the nearest.
        let frame_of = |beats: f64| match end > start {
            true => (((beats - start) / (end - start) * f64::from(block.frames) + 0.5) as u32).min(block.frames.saturating_sub(1)),
            false => 0,
        };
        let under_playhead = |voice: &Voice| block.playing && voice.start_beats < end && voice.end_beats > start;

        // Note off for what stops in this block: the clip ends here, was
        // moved away or removed, or the transport stopped.
        for slot in &mut self.sounding {
            let Some(was) = *slot else { continue };
            let now = voices.binary_search_by_key(&was.id, |voice| voice.id).ok().map(|at| voices[at]);
            *slot = match now {
                Some(voice) if under_playhead(&voice) && voice.note == was.note && voice.end_beats > end => Some(voice),
                Some(voice) if under_playhead(&voice) && voice.note == was.note => {
                    out.send(MidiEvent::note_off(frame_of(voice.end_beats), was.note)); // ends in this block, on this frame
                    None
                }
                _ => {
                    out.send(MidiEvent::note_off(0, was.note));
                    None
                }
            };
        }

        // Note on for what starts in this block, and for what's already
        // under the playhead but silent (after a seek, or a clip dropped here).
        for voice in voices.iter().filter(|voice| under_playhead(voice)) {
            let starts_here = voice.start_beats >= start;
            let carries_on = voice.end_beats > end;
            if !(starts_here || carries_on) || self.sounding.iter().flatten().any(|s| s.id == voice.id) {
                continue;
            }
            let on = MidiEvent::note_on(if starts_here { frame_of(voice.start_beats) } else { 0 }, voice.note, VELOCITY);
            if !carries_on {
                // Shorter than a block: on and off inside it.
                out.send(on);
                out.send(MidiEvent::note_off(frame_of(voice.end_beats), voice.note));
            } else if let Some(free) = self.sounding.iter_mut().find(|slot| slot.is_none()) {
                out.send(on);
                *free = Some(*voice);
            }
        }

        self.count.store(self.sounding.iter().flatten().count() as u32, Ordering::Relaxed);
    }
}
