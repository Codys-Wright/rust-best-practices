//! What every [`SharedTimeline`] promises, whoever implements it.
//!
//! Each promise is a function taking a way to make a fresh copy (`make(peer)`,
//! a different `peer` for every copy). An implementation runs them all with
//! one line in a test file:
//!
//! ```ignore
//! timeline_conformance::suite!(timeline_doc::TimelineDoc::new);
//! ```

use timeline::{Clip, ClipId, SharedTimeline, Timeline, TimelineAction};

fn clip(id: u64, track: u32, start_beats: f64) -> Clip {
    Clip { id: ClipId(id), track, start_beats, length_beats: 4.0 }
}

/// The clips, in one order, so copies compare whatever order they hold them in.
fn sorted(timeline: &Timeline) -> Vec<Clip> {
    let mut clips = timeline.clips().to_vec();
    clips.sort_by_key(|clip| clip.id);
    clips
}

/// A step that applies is in the view straight after.
pub fn a_step_shows_in_the_view<T: SharedTimeline>(make: impl Fn(u64) -> T) {
    let mut copy = make(1);
    copy.execute_all(&[TimelineAction::AddClip { clip: clip(1, 0, 0.0) }]).unwrap();
    assert_eq!(copy.view().clips(), [clip(1, 0, 0.0)]);
}

/// A step is all of its actions or none: one that's refused changes nothing.
pub fn a_refused_step_changes_nothing<T: SharedTimeline>(make: impl Fn(u64) -> T) {
    let mut copy = make(1);
    let twice = [TimelineAction::AddClip { clip: clip(1, 0, 0.0) }, TimelineAction::AddClip { clip: clip(1, 0, 0.0) }];
    assert!(copy.execute_all(&twice).is_err());
    assert!(copy.view().clips().is_empty());
}

/// Two copies that take in each other's changes show the same timeline.
pub fn copies_that_swap_changes_agree<T: SharedTimeline>(make: impl Fn(u64) -> T) {
    let (mut a, mut b) = (make(1), make(2));
    let from_a = a.execute_all(&[TimelineAction::AddClip { clip: clip(1, 0, 0.0) }]).unwrap();
    let from_b = b.execute_all(&[TimelineAction::AddClip { clip: clip(2, 1, 8.0) }]).unwrap();
    a.import_all(&[from_b]);
    b.import_all(&[from_a]);
    assert_eq!(sorted(&a.view()), [clip(1, 0, 0.0), clip(2, 1, 8.0)]);
    assert_eq!(sorted(&a.view()), sorted(&b.view()));
}

/// A copy that has nothing catches up from another's `everything`.
pub fn a_new_copy_catches_up_from_everything<T: SharedTimeline>(make: impl Fn(u64) -> T) {
    let mut a = make(1);
    a.execute_all(&[TimelineAction::AddClip { clip: clip(1, 0, 0.0) }]).unwrap();
    a.execute_all(&[TimelineAction::MoveClip { id: ClipId(1), track: 3, start_beats: 4.0 }]).unwrap();
    let mut late = make(2);
    late.import_all(&[a.everything()]);
    assert_eq!(sorted(&late.view()), [clip(1, 3, 4.0)]);
}

/// Every promise as a `#[test]`, for an implementation's test file.
#[macro_export]
macro_rules! suite {
    ($make:expr) => {
        #[test]
        fn a_step_shows_in_the_view() {
            $crate::a_step_shows_in_the_view($make)
        }
        #[test]
        fn a_refused_step_changes_nothing() {
            $crate::a_refused_step_changes_nothing($make)
        }
        #[test]
        fn copies_that_swap_changes_agree() {
            $crate::copies_that_swap_changes_agree($make)
        }
        #[test]
        fn a_new_copy_catches_up_from_everything() {
            $crate::a_new_copy_catches_up_from_everything($make)
        }
    };
}
