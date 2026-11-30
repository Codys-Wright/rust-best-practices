//! Plays the timeline's clips, as a Controller/Processor pair.
//!
//! - [`ClipPlayerController`] follows the document. Whenever the timeline
//!   changes, [`follow`](ClipPlayerController::follow) turns it into a
//!   *schedule* (what to play, sorted) and publishes it.
//! - [`ClipPlayerProcessor`] runs on the audio thread. Each block it takes
//!   the latest schedule and sends a note on where a clip starts and a note
//!   off where it ends, on the exact frame.
//!
//! The schedule is a **value**: only the newest matters. So it's marked
//! `#[value]`, and crosses in a triple buffer: three lists that the two
//! sides pass around by swapping. The controller fills one and publishes
//! it; the processor swaps to the newest. Nothing is copied, allocated or
//! freed on the audio thread, the controller never waits, and if the
//! document changes ten times in one block the processor sees only the last.
//!
//! The controller implements the [`playback::Playback`] service.
//!
//! Each track plays one note ([`FIRST_NOTE`] and up) for as long as a clip
//! on it is under the playhead.

use midi::{MidiEvent, MidiOut};
use timeline::{Clip, ClipId, Timeline};
use transport::Block;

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

/// Plays the clips under the playhead.
#[architect::processor(name = "clip player")]
pub struct ClipPlayer {
    /// What to play, sorted by clip id. Private, so `follow` is the one way in.
    #[value]
    #[init(Vec::new())]
    schedule: Vec<Voice>,
    /// How many clips are sounding right now.
    #[measure]
    pub sounding: u32,
    /// The clips that have had a note on and no note off yet.
    #[init([None; MAX_SOUNDING])]
    voices: [Option<Voice>; MAX_SOUNDING],
}

/// Make the pair. The processor goes to the audio thread.
pub fn clip_player() -> (ClipPlayerController, ClipPlayerProcessor) {
    ClipPlayer::pair()
}

// ── the control half ─────────────────────────────────────────────────────

impl ClipPlayerController {
    /// Play this timeline from now on. Call it whenever the document
    /// changes. It never waits for the audio thread, and can't fail.
    pub fn follow(&self, timeline: &Timeline) {
        self.set_schedule_with(|voices| {
            voices.clear();
            voices.extend(timeline.clips().iter().map(Voice::from));
            voices.sort_by_key(|voice| voice.id); // the processor looks clips up by id
        });
    }
}

impl playback::Playback for ClipPlayerController {
    fn follow(&self, timeline: &Timeline) {
        ClipPlayerController::follow(self, timeline)
    }

    fn sounding(&self) -> u32 {
        ClipPlayerController::sounding(self)
    }
}

// ── the real-time half ───────────────────────────────────────────────────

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
        for slot in &mut self.voices {
            let Some(was) = *slot else { continue };
            let now = voices.binary_search_by_key(&was.id, |voice| voice.id).ok().map(|at| voices[at]);
            *slot = match now {
                Some(voice) if under_playhead(&voice) && voice.note == was.note && voice.end_beats > end => Some(voice),
                Some(voice) if under_playhead(&voice) && voice.note == was.note => {
                    out.send(MidiEvent::note_off(frame_of(voice.end_beats), was.note)); // ends in this block, on this frame
                    None
                }
                // Moved away, on another track now, or gone from the schedule.
                Some(_) | None => {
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
            if !(starts_here || carries_on) || self.voices.iter().flatten().any(|s| s.id == voice.id) {
                continue;
            }
            let on = MidiEvent::note_on(if starts_here { frame_of(voice.start_beats) } else { 0 }, voice.note, VELOCITY);
            if !carries_on {
                // Shorter than a block: on and off inside it.
                out.send(on);
                out.send(MidiEvent::note_off(frame_of(voice.end_beats), voice.note));
            } else if let Some(free) = self.voices.iter_mut().find(|slot| slot.is_none()) {
                out.send(on);
                *free = Some(*voice);
            }
        }

        self.sounding.set(self.voices.iter().flatten().count() as u32);
    }
}
