//! The clip player, driven by hand: known blocks in, exact MIDI out. No
//! audio device, no threads, no waiting.

use clip_player::{FIRST_NOTE, VELOCITY, clip_player};
use midi::{MidiEvent, MidiOut};
use timeline::{Clip, ClipId, Timeline};
use transport::Block;

const FRAMES: u32 = 256;
/// One block at 120 bpm and 48 kHz, in beats.
const BLOCK_BEATS: f64 = 256.0 / 48_000.0 * 2.0;

#[derive(Default)]
struct Sent(Vec<(u64, MidiEvent)>, u64);
impl MidiOut for Sent {
    fn send(&mut self, event: MidiEvent) {
        self.0.push((self.1 + u64::from(event.frame), event));
    }
}

fn clip(id: u64, track: u32, start: f64, length: f64) -> Clip {
    Clip { id: ClipId(id), track, start_beats: start, length_beats: length }
}

/// Block number `n` of steady playback from the start.
fn block(n: u64, playing: bool) -> Block {
    Block { frames: FRAMES, playing, start_beats: n as f64 * BLOCK_BEATS, end_beats: (n + 1) as f64 * BLOCK_BEATS }
}

/// The frame, counted from the start, where `beats` falls.
fn frame_at(beats: f64) -> u64 {
    (beats / 2.0 * 48_000.0).round() as u64
}

#[test]
fn a_clip_plays_from_its_first_frame_to_its_last() {
    let (controller, mut processor) = clip_player();
    controller.follow(&Timeline::from_clips([clip(1, 2, 1.0, 0.5)]));

    let mut sent = Sent::default();
    for n in 0..200 {
        sent.1 = n * u64::from(FRAMES);
        processor.process(&block(n, true), &mut sent);
    }
    let note = FIRST_NOTE + 2;
    assert_eq!(
        sent.0.iter().map(|(frame, event)| (*frame, event.bytes().to_vec())).collect::<Vec<_>>(),
        [(frame_at(1.0), vec![0x90, note, VELOCITY]), (frame_at(1.5), vec![0x80, note, 0])],
        "on and off land on the exact frames, not on block boundaries"
    );
}

#[test]
fn it_follows_the_document_while_playing() {
    let (controller, mut processor) = clip_player();
    let mut sent = Sent::default();
    let run = |processor: &mut clip_player::ClipPlayerProcessor, sent: &mut Sent, n: u64, playing: bool| {
        sent.0.clear();
        processor.process(&block(n, playing), sent);
        sent.0.iter().map(|(_, event)| event.status()).collect::<Vec<u8>>()
    };

    // Nothing to play yet.
    assert_eq!(run(&mut processor, &mut sent, 10, true), Vec::<u8>::new());

    // Someone drops a clip under the playhead: it sounds from the next block.
    controller.follow(&Timeline::from_clips([clip(1, 0, 0.0, 8.0)]));
    assert_eq!(run(&mut processor, &mut sent, 11, true), [0x90]);
    assert_eq!(controller.sounding(), 1);

    // An edit somewhere else doesn't retrigger it.
    controller.follow(&Timeline::from_clips([clip(1, 0, 0.0, 8.0), clip(2, 1, 40.0, 4.0)]));
    assert_eq!(run(&mut processor, &mut sent, 12, true), Vec::<u8>::new());

    // Moved to another track: the old note stops and the new one starts.
    controller.follow(&Timeline::from_clips([clip(1, 3, 0.0, 8.0)]));
    assert_eq!(run(&mut processor, &mut sent, 13, true), [0x80, 0x90]);

    // Removed: it stops.
    controller.follow(&Timeline::from_clips([]));
    assert_eq!(run(&mut processor, &mut sent, 14, true), [0x80]);
    assert_eq!(controller.sounding(), 0);
}

#[test]
fn stopping_the_transport_silences_everything() {
    let (controller, mut processor) = clip_player();
    controller.follow(&Timeline::from_clips([clip(1, 0, 0.0, 8.0), clip(2, 1, 0.0, 8.0)]));
    let mut sent = Sent::default();
    processor.process(&block(0, true), &mut sent);
    assert_eq!(controller.sounding(), 2);

    sent.0.clear();
    let stopped = Block { frames: FRAMES, playing: false, start_beats: BLOCK_BEATS, end_beats: BLOCK_BEATS };
    processor.process(&stopped, &mut sent);
    assert_eq!(sent.0.iter().map(|(_, event)| event.status()).collect::<Vec<_>>(), [0x80, 0x80]);
    assert_eq!(controller.sounding(), 0);
}
