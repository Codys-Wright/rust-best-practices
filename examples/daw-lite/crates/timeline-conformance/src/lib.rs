//! The timeline contract's promises, as tests any [`SharedTimeline`] can run.
//!
//! Each promise is a function that takes a way to make a copy (given a
//! peer id, different for every copy) and panics if the copy breaks the
//! promise. An implementation runs them all with one line in a test file:
//!
//! ```ignore
//! timeline_conformance::suite!(timeline_doc::TimelineDoc::new);
//! ```
//!
//! That becomes one `#[test]` per promise, named after it, so a failure
//! says which promise was broken.
//!
//! These are what the contract promises, not how one implementation
//! behaves. How two edits to the same clip merge, for instance, is each
//! implementation's own business, and its own tests.

use timeline::{Clip, ClipId, SharedTimeline, Timeline, TimelineAction::*, TimelineError};

fn clip(id: u64, track: u32, start: f64) -> Clip {
    Clip { id: ClipId(id), track, start_beats: start, length_beats: 4.0 }
}

/// Every action does what [`Timeline::apply`] says, and is refused when it says.
pub fn every_action_does_what_the_rule_says<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let actions = [
        AddClip { clip: clip(1, 0, 0.0) },
        AddClip { clip: clip(2, 1, 4.0) },
        AddClip { clip: clip(1, 3, 8.0) },                        // refused: exists
        MoveClip { id: ClipId(2), track: 3, start_beats: 12.0 },
        MoveClip { id: ClipId(2), track: 9, start_beats: 0.0 },   // refused: no such track
        RemoveClip { id: ClipId(1) },
        RemoveClip { id: ClipId(1) },                             // refused: gone
        SplitClip { id: ClipId(2), at_beats: 13.0, new_id: ClipId(3) },
        SplitClip { id: ClipId(2), at_beats: 15.0, new_id: ClipId(4) }, // refused: no longer inside
    ];
    let (mut model, mut copy) = (Timeline::default(), new(1));
    for action in actions {
        let expected = model.apply(action);
        let got = copy.execute_all(&[action]).map(|_change| ());
        assert_eq!(got, expected.clone().map(|_| ()), "{action:?}");
        model = expected.unwrap_or(model);
        assert_eq!(copy.view(), model, "after {action:?}");
    }
}

/// A step with a refused action in it changes nothing: the same timeline,
/// the same version, and the first refusal as the error.
pub fn a_refused_step_changes_nothing<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let mut copy = new(1);
    copy.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }, AddClip { clip: clip(2, 1, 0.0) }]).expect("two new clips");
    let (view, version) = (copy.view(), copy.version());

    let refused = copy.execute_all(&[MoveClip { id: ClipId(1), track: 3, start_beats: 4.0 }, RemoveClip { id: ClipId(9) }, RemoveClip { id: ClipId(8) }]);

    assert_eq!(refused, Err(TimelineError::NoSuchClip { id: ClipId(9) }), "the first refusal is the error");
    assert_eq!(copy.view(), view, "none of the step happened, not even the move before the refusal");
    assert_eq!(copy.version(), version, "and there's nothing new to send");
}

/// A step is one change: another copy that takes it in shows the same timeline.
pub fn a_step_is_one_change_to_send<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let (mut cody, mut carter) = (new(1), new(2));
    let step = [AddClip { clip: clip(1, 0, 0.0) }, AddClip { clip: clip(2, 1, 0.0) }, MoveClip { id: ClipId(1), track: 2, start_beats: 8.0 }];

    let change = cody.execute_all(&step).expect("two new clips, and a move of one");
    carter.import_all(&[change]);

    assert_eq!(carter.view().clips(), [clip(1, 2, 8.0), clip(2, 1, 0.0)]);
    assert_eq!(carter.view(), cody.view());
}

/// Copies that have taken in the same changes show the same timeline,
/// whatever order the changes came in, late, or twice.
pub fn copies_that_saw_the_same_changes_agree<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let (mut laptop, mut phone, mut tablet) = (new(1), new(2), new(3));
    let first = laptop.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }]).expect("a new clip");
    phone.import_all(std::slice::from_ref(&first));

    // Apart: each edits its own copy, and nothing is sent.
    let from_laptop = laptop.execute_all(&[AddClip { clip: clip(2, 1, 8.0) }]).expect("another new clip");
    let from_phone = phone.execute_all(&[MoveClip { id: ClipId(1), track: 2, start_beats: 16.0 }]).expect("a clip the phone has");
    assert_ne!(laptop.view(), phone.view());

    // Together again: in either order, one of them twice, and the tablet
    // gets everything backwards, one change at a time.
    laptop.import_all(std::slice::from_ref(&from_phone));
    phone.import_all(&[from_laptop.clone(), from_laptop.clone()]);
    for change in [&from_phone, &from_laptop, &first] {
        tablet.import_all(std::slice::from_ref(change));
    }

    for (name, copy) in [("laptop", &laptop), ("phone", &phone), ("tablet", &tablet)] {
        assert_eq!(copy.view().clips(), [clip(1, 2, 16.0), clip(2, 1, 8.0)], "the {name}'s copy");
    }
}

/// `missing_from` sends another copy exactly what it lacks, then has
/// nothing more to send. Bytes that aren't a version get nothing.
pub fn missing_from_sends_what_the_other_copy_lacks<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let (mut cody, mut carter) = (new(1), new(2));
    carter.import_all(&[cody.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }]).expect("a new clip")]);
    cody.execute_all(&[AddClip { clip: clip(2, 1, 0.0) }]).expect("another new clip");
    cody.execute_all(&[RemoveClip { id: ClipId(1) }]).expect("a clip cody has");

    let missing = cody.missing_from(&carter.version()).expect("carter lacks two steps");
    carter.import_all(&[missing]);

    assert_eq!(carter.view(), cody.view());
    assert_eq!(cody.missing_from(&carter.version()), None, "nothing more to send");
    assert_eq!(carter.missing_from(&cody.version()), None, "nor the other way");
    assert_eq!(cody.missing_from(&[0xff, 0xfe, 0xfd]), None, "not a version");
}

/// `everything` brings a new copy up to date.
pub fn everything_brings_a_new_copy_up_to_date<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let mut cody = new(1);
    cody.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }, AddClip { clip: clip(2, 3, 4.0) }]).expect("two new clips");
    cody.execute_all(&[SplitClip { id: ClipId(2), at_beats: 5.0, new_id: ClipId(3) }]).expect("a split inside the clip");

    let mut newcomer = new(2);
    newcomer.import_all(&[cody.everything()]);

    assert_eq!(newcomer.view().clips().len(), 3);
    assert_eq!(newcomer.view(), cody.view());
}

/// Undo takes back this copy's own last step, all of it, and leaves
/// everyone else's alone. The change it returns takes it back on the other
/// copies too.
pub fn undo_takes_back_your_own_last_step_only<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let (mut cody, mut carter) = (new(1), new(2));
    carter.import_all(&[cody.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }]).expect("a new clip")]);

    // Two actions, one step.
    let codys_step = cody.execute_all(&[MoveClip { id: ClipId(1), track: 0, start_beats: 8.0 }, AddClip { clip: clip(3, 1, 0.0) }]).expect("a move and a new clip");
    let carters_clip = carter.execute_all(&[AddClip { clip: clip(2, 3, 0.0) }]).expect("a new clip");
    cody.import_all(&[carters_clip]);
    carter.import_all(&[codys_step]);

    let undone = cody.undo().expect("cody has a step to undo");
    carter.import_all(&[undone]);

    assert_eq!(cody.view().clips(), [clip(1, 0, 0.0), clip(2, 3, 0.0)], "both of cody's actions are taken back; carter's clip stays");
    assert_eq!(carter.view(), cody.view());
}

/// A copy that hasn't made a step of its own has nothing to undo, even
/// when it has taken in other people's.
pub fn undo_never_takes_back_someone_elses_step<T: SharedTimeline>(new: impl Fn(u64) -> T) {
    let (mut cody, mut carter) = (new(1), new(2));
    assert_eq!(cody.undo(), None, "a new copy has nothing to undo");

    carter.import_all(&[cody.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }]).expect("a new clip")]);
    let before = carter.view();

    assert_eq!(carter.undo(), None, "carter has made no step");
    assert_eq!(carter.view(), before);
}

/// Every promise above as a `#[test]` of its own, in a module called
/// `conformance`. Give it a way to make a copy: `Fn(u64) -> impl SharedTimeline`.
/// One call per test file.
#[macro_export]
macro_rules! suite {
    ($new:expr) => {
        /// The timeline contract's promises (`timeline-conformance`), one test each.
        #[allow(unused_imports)]
        mod conformance {
            use super::*;

            #[test]
            fn every_action_does_what_the_rule_says() {
                $crate::every_action_does_what_the_rule_says($new);
            }

            #[test]
            fn a_refused_step_changes_nothing() {
                $crate::a_refused_step_changes_nothing($new);
            }

            #[test]
            fn a_step_is_one_change_to_send() {
                $crate::a_step_is_one_change_to_send($new);
            }

            #[test]
            fn copies_that_saw_the_same_changes_agree() {
                $crate::copies_that_saw_the_same_changes_agree($new);
            }

            #[test]
            fn missing_from_sends_what_the_other_copy_lacks() {
                $crate::missing_from_sends_what_the_other_copy_lacks($new);
            }

            #[test]
            fn everything_brings_a_new_copy_up_to_date() {
                $crate::everything_brings_a_new_copy_up_to_date($new);
            }

            #[test]
            fn undo_takes_back_your_own_last_step_only() {
                $crate::undo_takes_back_your_own_last_step_only($new);
            }

            #[test]
            fn undo_never_takes_back_someone_elses_step() {
                $crate::undo_never_takes_back_someone_elses_step($new);
            }
        }
    };
}
