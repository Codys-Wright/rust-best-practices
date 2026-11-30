//! Two devices: the document agrees with the contract, merges, and undoes
//! per person.

use timeline::{Clip, ClipId, Timeline, TimelineAction::*, TimelineError};
use timeline_doc::TimelineDoc;

fn clip(id: u64, track: u32, start: f64) -> Clip {
    Clip { id: ClipId(id), track, start_beats: start, length_beats: 4.0 }
}

#[test]
fn the_document_does_what_the_contract_says() {
    // The same actions through the pure rule and through the document.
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
    let (mut model, mut doc) = (Timeline::default(), TimelineDoc::new(1));
    for action in actions {
        let expected = model.apply(action);
        let got = doc.execute(action).map(|_| ());
        assert_eq!(got, expected.clone().map(|_| ()), "{action:?}");
        model = expected.unwrap_or(model);
        assert_eq!(doc.view(), model, "after {action:?}");
    }
    assert_eq!(doc.execute(RemoveClip { id: ClipId(1) }), Err(TimelineError::NoSuchClip { id: ClipId(1) }));
}

#[test]
fn edits_made_apart_merge() {
    let (mut laptop, mut phone) = (TimelineDoc::new(1), TimelineDoc::new(2));
    phone.import(&laptop.execute(AddClip { clip: clip(1, 0, 0.0) }).unwrap());

    // Offline: each edits its own copy. Nothing is sent.
    let from_laptop = laptop.execute(AddClip { clip: clip(2, 1, 8.0) }).unwrap();
    let from_phone = phone.execute(MoveClip { id: ClipId(1), track: 2, start_beats: 16.0 }).unwrap();
    assert_ne!(laptop.view(), phone.view());

    // Back online, in either order, even twice.
    laptop.import(&from_phone);
    phone.import(&from_laptop);
    phone.import(&from_laptop);
    assert_eq!(laptop.view(), phone.view());
    assert_eq!(laptop.view().clips(), [clip(1, 2, 16.0), clip(2, 1, 8.0)]);
}

#[test]
fn undo_takes_back_your_own_action_only() {
    let (mut cody, mut carter) = (TimelineDoc::new(1), TimelineDoc::new(2));
    carter.import(&cody.execute(AddClip { clip: clip(1, 0, 0.0) }).unwrap());

    let codys_move = cody.execute(MoveClip { id: ClipId(1), track: 0, start_beats: 8.0 }).unwrap();
    let carters_clip = carter.execute(AddClip { clip: clip(2, 3, 0.0) }).unwrap();
    cody.import(&carters_clip);
    carter.import(&codys_move);

    let undone = cody.undo().expect("something to undo");
    carter.import(&undone);
    // Cody's move is taken back. Carter's clip is still there.
    assert_eq!(cody.view().clips(), [clip(1, 0, 0.0), clip(2, 3, 0.0)]);
    assert_eq!(carter.view(), cody.view());
}

#[test]
fn several_actions_are_one_step_and_all_or_nothing() {
    let (mut cody, mut carter) = (TimelineDoc::new(1), TimelineDoc::new(2));
    let setup = cody.execute_all(&[AddClip { clip: clip(1, 0, 0.0) }, AddClip { clip: clip(2, 1, 0.0) }]).unwrap();
    carter.import(&setup);

    // Move both clips together: one change to send.
    let moved = cody
        .execute_all(&[MoveClip { id: ClipId(1), track: 0, start_beats: 8.0 }, MoveClip { id: ClipId(2), track: 1, start_beats: 8.0 }])
        .unwrap();
    carter.import(&moved);
    assert_eq!(carter.view().clips(), [clip(1, 0, 8.0), clip(2, 1, 8.0)]);

    // One undo takes both moves back.
    carter.import(&cody.undo().unwrap());
    assert_eq!(carter.view().clips(), [clip(1, 0, 0.0), clip(2, 1, 0.0)]);

    // If any action in a batch is refused, none of them happens.
    let bad = cody.execute_all(&[MoveClip { id: ClipId(1), track: 3, start_beats: 4.0 }, RemoveClip { id: ClipId(9) }]);
    assert_eq!(bad, Err(TimelineError::NoSuchClip { id: ClipId(9) }));
    assert_eq!(cody.view().clips(), [clip(1, 0, 0.0), clip(2, 1, 0.0)]);
}
