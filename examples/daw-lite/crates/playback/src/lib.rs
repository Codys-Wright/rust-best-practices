//! The playback contract: what the rest of the app says to whatever plays
//! the timeline. The engine's clip player implements it; a test uses
//! `FakePlayback`.
#![no_std]
#![forbid(unsafe_code)]

use timeline::Timeline;

/// Whatever plays the timeline.
// conformance:none. One implementation (clip-player), tested in its crate;
// the fake the macro makes has no behaviour to check.
#[architect::service(fake)]
pub trait Playback {
    /// Play this timeline from now on. Call it whenever the document
    /// changes. It never waits for the audio thread, and can't fail.
    fn follow(&self, timeline: &Timeline);

    /// Measurement: how many clips are sounding right now.
    #[traced(skip)]
    fn sounding(&self) -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::{Clip, ClipId};

    #[test]
    fn the_fake_keeps_the_timeline_it_was_told_to_follow() {
        let fake = FakePlayback::new();
        fake.on_sounding(|| 1);
        let timeline = Timeline::from_clips([Clip { id: ClipId(1), track: 0, start_beats: 0.0, length_beats: 4.0 }]);

        fake.follow(&timeline);
        assert_eq!(fake.sounding(), 1);
        assert_eq!(fake.calls(), [PlaybackCall::Follow { timeline }, PlaybackCall::Sounding]);
    }
}
