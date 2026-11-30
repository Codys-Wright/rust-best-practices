//! The playback contract's promises, as tests any [`Playback`] can run.
//!
//! Playback happens on the audio thread, so a player is checked through a
//! [`Rig`]: the player, and a way to run one block. The promises say what
//! the transport did in that block; how the block reaches the player is
//! the rig's business.
//!
//! An implementation runs them all with one line in a test file:
//!
//! ```ignore
//! playback_conformance::suite!(Player::new); // Player: a `Rig`
//! ```

use playback::Playback;
use timeline::{Clip, ClipId, Timeline};
use transport::Block;

/// One player under test, and a way to run the audio thread.
pub trait Rig {
    type Playback: Playback;

    /// The player under test.
    fn playback(&self) -> &Self::Playback;

    /// Run one block in which the transport did `block`, and return once
    /// what the block did can be read. It must not sleep: a rig runs the
    /// real-time side by hand.
    fn play(&mut self, block: Block);
}

/// One 256-frame block from `beats`, a hundredth of a beat long.
fn block(beats: f64, playing: bool) -> Block {
    Block { frames: 256, playing, start_beats: beats, end_beats: beats + 0.01 }
}

/// Clips eight beats long, as (id, track, start).
fn timeline(clips: &[(u64, u32, f64)]) -> Timeline {
    Timeline::from_clips(clips.iter().map(|&(id, track, start)| Clip { id: ClipId(id), track, start_beats: start, length_beats: 8.0 }))
}

/// Nothing sounds before the player has a timeline, or before a block has run.
pub fn nothing_sounds_until_a_block_plays_a_clip<R: Rig>(new: impl Fn() -> R) {
    let mut rig = new();
    rig.play(block(1.0, true));
    assert_eq!(rig.playback().sounding(), 0, "no timeline yet");

    rig.playback().follow(&timeline(&[(1, 0, 0.0)]));
    assert_eq!(rig.playback().sounding(), 0, "following a timeline plays nothing by itself");
}

/// A clip under the playhead sounds from the next block.
pub fn a_clip_under_the_playhead_sounds<R: Rig>(new: impl Fn() -> R) {
    let mut rig = new();
    rig.playback().follow(&timeline(&[(1, 0, 0.0)]));
    rig.play(block(1.0, true));
    assert_eq!(rig.playback().sounding(), 1);
}

/// Only clips under the playhead sound, one count each.
pub fn only_clips_under_the_playhead_sound<R: Rig>(new: impl Fn() -> R) {
    let mut rig = new();
    rig.playback().follow(&timeline(&[(1, 0, 0.0), (2, 1, 0.0), (3, 2, 20.0)]));
    rig.play(block(4.0, true));
    assert_eq!(rig.playback().sounding(), 2, "clips 1 and 2 are under the playhead at beat 4; clip 3 starts at 20");
}

/// When the transport stops, everything stops sounding.
pub fn stopping_silences_everything<R: Rig>(new: impl Fn() -> R) {
    let mut rig = new();
    rig.playback().follow(&timeline(&[(1, 0, 0.0), (2, 1, 0.0)]));
    rig.play(block(1.0, true));
    rig.play(block(1.01, false));
    assert_eq!(rig.playback().sounding(), 0);
}

/// The latest timeline wins: following several before a block plays only
/// the last, and following an empty one silences what was sounding.
pub fn the_latest_timeline_wins<R: Rig>(new: impl Fn() -> R) {
    let mut rig = new();
    rig.playback().follow(&timeline(&[(1, 0, 0.0)]));
    rig.playback().follow(&timeline(&[]));
    rig.playback().follow(&timeline(&[(2, 0, 0.0), (3, 1, 0.0), (4, 2, 0.0)]));
    rig.play(block(1.0, true));
    assert_eq!(rig.playback().sounding(), 3, "only the last timeline is played");

    rig.playback().follow(&timeline(&[]));
    rig.play(block(1.01, true));
    assert_eq!(rig.playback().sounding(), 0, "an empty timeline silences everything");
}

/// Every promise above as a `#[test]` of its own, in a module called
/// `conformance`. Give it a way to make a rig: `Fn() -> impl Rig`. One call
/// per test file.
#[macro_export]
macro_rules! suite {
    ($new:expr) => {
        /// The playback contract's promises (`playback-conformance`), one test each.
        #[allow(unused_imports)]
        mod conformance {
            use super::*;

            #[test]
            fn nothing_sounds_until_a_block_plays_a_clip() {
                $crate::nothing_sounds_until_a_block_plays_a_clip($new);
            }

            #[test]
            fn a_clip_under_the_playhead_sounds() {
                $crate::a_clip_under_the_playhead_sounds($new);
            }

            #[test]
            fn only_clips_under_the_playhead_sound() {
                $crate::only_clips_under_the_playhead_sound($new);
            }

            #[test]
            fn stopping_silences_everything() {
                $crate::stopping_silences_everything($new);
            }

            #[test]
            fn the_latest_timeline_wins() {
                $crate::the_latest_timeline_wins($new);
            }
        }
    };
}
