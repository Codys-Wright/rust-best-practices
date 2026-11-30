//! What the document does beyond the contract. The contract's own
//! promises (the rule, merging, undo, catching up) are in
//! `tests/conformance.rs`, the same tests the fake runs.

use timeline::{Clip, ClipId, Timeline, TimelineAction::*};
use timeline_doc::TimelineDoc;

fn clip(id: u64, track: u32, start: f64, length: f64) -> Clip {
    Clip { id: ClipId(id), track, start_beats: start, length_beats: length }
}

#[test]
fn edits_to_different_fields_of_one_clip_both_survive() {
    let (mut laptop, mut phone) = (TimelineDoc::new(1), TimelineDoc::new(2));
    phone.import(&laptop.execute(AddClip { clip: clip(1, 0, 0.0, 8.0) }).unwrap());

    // Offline: the laptop moves the clip to another track, and the phone
    // cuts it in two. One writes the track, the other the length.
    let moved = laptop.execute(MoveClip { id: ClipId(1), track: 2, start_beats: 0.0 }).unwrap();
    let split = phone.execute(SplitClip { id: ClipId(1), at_beats: 4.0, new_id: ClipId(2) }).unwrap();
    laptop.import(&split);
    phone.import(&moved);

    // The document keeps both: clip 1 is on the new track *and* shorter.
    // (A copy that replays whole actions in turn can't do this, which is
    // why it isn't one of the contract's promises.)
    let both = Timeline::from_clips([clip(1, 2, 0.0, 4.0), clip(2, 0, 4.0, 4.0)]);
    assert_eq!(laptop.view(), both);
    assert_eq!(phone.view(), both);
}
