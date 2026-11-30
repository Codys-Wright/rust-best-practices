//! The playback contract's promises, kept by the clip player.

use clip_player::{ClipPlayerController, ClipPlayerProcessor, clip_player};
use midi::MidiEvent;
use transport::Block;

struct Player {
    controller: ClipPlayerController,
    processor: ClipPlayerProcessor,
}

impl Player {
    fn new() -> Self {
        let (controller, processor) = clip_player();
        Self { controller, processor }
    }
}

impl playback_conformance::Rig for Player {
    type Playback = ClipPlayerController;

    fn playback(&self) -> &ClipPlayerController {
        &self.controller
    }

    /// One block on the audio thread, by hand. The MIDI it sends is
    /// dropped: the promises are about what sounds, and the clip player's
    /// own tests check every frame of the MIDI.
    fn play(&mut self, block: Block) {
        self.processor.process(&block, &mut |_: MidiEvent| {});
    }
}

playback_conformance::suite!(Player::new);
