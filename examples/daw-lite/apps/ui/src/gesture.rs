//! What the pointer does, as a pure function.
//!
//! [`step`] takes what the pointer just did ([`Input`]) and changes two
//! things: the gesture in progress (View state) and our presence (what
//! everyone else sees of us). It returns what should now *happen*: actions
//! on the timeline, a seek.
//!
//! Nothing here knows about a screen, a mouse event or a network, so every
//! gesture is tested by calling `step` with plain values.

use session::{Cursor, Drag, Marquee, Point, Presence, TimeSpan, Tool};
use timeline::{Clip, ClipId, TRACKS, Timeline, TimelineAction};

/// A new clip is this long.
pub const NEW_CLIP_BEATS: f64 = 4.0;
/// The razor cuts on this fraction of a beat.
const RAZOR_SNAP: f64 = 4.0;
/// A press and release on the ruler closer than this is a click, not a drag.
const CLICK_BEATS: f64 = 0.25;

/// View state: what the pointer is in the middle of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    /// Dragging the selection, from this point.
    Drag(Point),
    /// Drawing a marquee, from this corner.
    Marquee(Point),
    /// Selecting time on the ruler, from this beat.
    Time(f64),
}

/// What the pointer just did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    /// Moved over the tracks. `razor`: the razor key is held.
    Move { at: Point, razor: bool },
    /// Pressed on the tracks. `shift` adds to the selection.
    Press { at: Point, razor: bool, shift: bool },
    /// Released over the tracks.
    Release,
    /// Left the tracks.
    Leave,
    /// Double-clicked the tracks.
    DoubleClick { at: Point },
    /// Moved over the ruler. `down` is how far down it, from 0 to 1.
    RulerMove { beats: f64, down: f64 },
    RulerPress { beats: f64 },
    RulerRelease { beats: f64 },
    RulerLeave,
}

/// What should happen because of an input.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// Run these on the timeline, as one step.
    pub actions: Vec<TimelineAction>,
    /// Ask the engine to move the playhead here.
    pub seek_beats: Option<f64>,
}

/// Where a clip is drawn for someone, given what they have selected and how
/// far they've dragged it: moved along with their selection. Used for our own clips, for other people's ghosts, and for
/// the drop itself, so all three always agree.
pub fn placed(clip: &Clip, selected: &[ClipId], dragging: Option<Drag>, length_beats: f64) -> (u32, f64) {
    match dragging {
        Some(drag) if selected.contains(&clip.id) => (
            (i64::from(clip.track) + i64::from(drag.tracks)).clamp(0, i64::from(TRACKS) - 1) as u32,
            (clip.start_beats + drag.beats).clamp(0.0, (length_beats - clip.length_beats).max(0.0)),
        ),
        Some(_) | None => (clip.track, clip.start_beats),
    }
}

/// The topmost clip under a point.
pub fn clip_at(timeline: &Timeline, at: Point) -> Option<Clip> {
    timeline.clips().iter().rev().find(|clip| clip.track == at.row as u32 && at.beats >= clip.start_beats && at.beats < clip.start_beats + clip.length_beats).copied()
}

/// Take one input. `new_id` is asked for an id when a clip is created.
pub fn step(gesture: &mut Option<Gesture>, me: &mut Presence, timeline: &Timeline, length_beats: f64, input: Input, mut new_id: impl FnMut() -> ClipId) -> Outcome {
    let mut outcome = Outcome::default();
    match input {
        Input::Move { at, razor } => {
            let tool = match *gesture {
                _ if razor => Tool::Razor,
                Some(Gesture::Drag(_)) => Tool::Move,
                Some(Gesture::Marquee(_) | Gesture::Time(_)) | None => Tool::Pointer,
            };
            me.cursor = Some(Cursor::Tracks { at, tool });
            match *gesture {
                Some(Gesture::Drag(from)) => me.dragging = Some(Drag { tracks: at.row as i32 - from.row as i32, beats: (at.beats - from.beats).round() }),
                Some(Gesture::Marquee(from)) => me.marquee = Some(Marquee { from, to: at }),
                Some(Gesture::Time(_)) | None => {}
            }
        }
        Input::Press { at, razor, shift } => match clip_at(timeline, at) {
            // The razor: cut the clip under the pointer.
            Some(clip) if razor => {
                outcome.actions.push(TimelineAction::SplitClip { id: clip.id, at_beats: (at.beats * RAZOR_SNAP).round() / RAZOR_SNAP, new_id: new_id() });
            }
            None if razor => {}
            // A clip: select it (Shift adds), and start dragging the selection.
            Some(clip) => {
                if !me.selected.contains(&clip.id) {
                    if !shift {
                        me.selected.clear();
                    }
                    me.selected.push(clip.id);
                }
                me.dragging = Some(Drag { tracks: 0, beats: 0.0 });
                *gesture = Some(Gesture::Drag(at));
            }
            // Empty space: start a marquee.
            None => {
                if !shift {
                    me.selected.clear();
                }
                me.marquee = Some(Marquee { from: at, to: at });
                *gesture = Some(Gesture::Marquee(at));
            }
        },
        Input::Release => {
            match gesture.take() {
                // The drop: every selected clip moves, as one step.
                Some(Gesture::Drag(_)) => {
                    outcome.actions = timeline
                        .clips()
                        .iter()
                        .filter(|clip| me.selected.contains(&clip.id))
                        .filter_map(|clip| {
                            let (track, start_beats) = placed(clip, &me.selected, me.dragging, length_beats);
                            ((track, start_beats) != (clip.track, clip.start_beats)).then_some(TimelineAction::MoveClip { id: clip.id, track, start_beats })
                        })
                        .collect();
                }
                // The marquee: select what it covers.
                Some(Gesture::Marquee(_)) => {
                    if let Some(Marquee { from, to }) = me.marquee {
                        let (top, bottom) = (from.row.min(to.row), from.row.max(to.row));
                        let (left, right) = (from.beats.min(to.beats), from.beats.max(to.beats));
                        for clip in timeline.clips() {
                            let covered = f64::from(clip.track) < bottom && f64::from(clip.track + 1) > top && clip.start_beats < right && clip.start_beats + clip.length_beats > left;
                            if covered && !me.selected.contains(&clip.id) {
                                me.selected.push(clip.id);
                            }
                        }
                    }
                }
                Some(Gesture::Time(_)) | None => {}
            }
            (me.dragging, me.marquee) = (None, None);
            if let Some(Cursor::Tracks { at, tool: Tool::Move }) = me.cursor {
                me.cursor = Some(Cursor::Tracks { at, tool: Tool::Pointer });
            }
        }
        Input::Leave => {
            *gesture = None;
            (me.cursor, me.dragging, me.marquee) = (None, None, None);
        }
        Input::DoubleClick { at } => {
            if clip_at(timeline, at).is_none() {
                let id = new_id();
                outcome.actions.push(TimelineAction::AddClip { clip: Clip { id, track: at.row as u32, start_beats: at.beats.floor(), length_beats: NEW_CLIP_BEATS } });
                me.selected = vec![id];
            }
        }
        Input::RulerMove { beats, down } => {
            me.cursor = Some(Cursor::Ruler { beats, down });
            if let Some(Gesture::Time(from)) = *gesture
                && (beats - from).abs() > CLICK_BEATS
            {
                me.time_selection = Some(TimeSpan { from_beats: from.min(beats).round(), to_beats: from.max(beats).round() });
            }
        }
        Input::RulerPress { beats } => *gesture = Some(Gesture::Time(beats)),
        Input::RulerRelease { beats } => {
            // A click (no real drag) seeks, and clears the time selection.
            if let Some(Gesture::Time(from)) = gesture.take()
                && (beats - from).abs() <= CLICK_BEATS
            {
                me.time_selection = None;
                outcome.seek_beats = Some(beats.clamp(0.0, length_beats));
            }
        }
        Input::RulerLeave => {
            *gesture = None;
            me.cursor = None;
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENGTH: f64 = 64.0;

    fn clip(id: u64, track: u32, start: f64) -> Clip {
        Clip { id: ClipId(id), track, start_beats: start, length_beats: 4.0 }
    }

    fn at(row: f64, beats: f64) -> Point {
        Point { row, beats }
    }

    /// A person, their gesture and a timeline, to feed inputs to.
    struct Hand {
        gesture: Option<Gesture>,
        me: Presence,
        timeline: Timeline,
        next_id: u64,
    }

    impl Hand {
        fn on(clips: impl IntoIterator<Item = Clip>) -> Self {
            Self { gesture: None, me: Presence::new(1, "Cody"), timeline: Timeline::from_clips(clips), next_id: 100 }
        }

        fn does(&mut self, input: Input) -> Outcome {
            let next_id = &mut self.next_id;
            step(&mut self.gesture, &mut self.me, &self.timeline, LENGTH, input, || {
                *next_id += 1;
                ClipId(*next_id)
            })
        }
    }

    #[test]
    fn moving_the_pointer_changes_only_the_cursor() {
        let mut hand = Hand::on([clip(1, 0, 0.0)]);
        let outcome = hand.does(Input::Move { at: at(1.5, 6.0), razor: false });
        assert_eq!(outcome, Outcome::default());
        assert_eq!(hand.me.cursor, Some(Cursor::Tracks { at: at(1.5, 6.0), tool: Tool::Pointer }));
        assert_eq!((hand.me.selected.len(), hand.me.dragging, hand.gesture), (0, None, None));
    }

    #[test]
    fn dragging_a_selection_moves_every_selected_clip_in_one_step() {
        let mut hand = Hand::on([clip(1, 0, 0.0), clip(2, 1, 8.0), clip(3, 3, 20.0)]);
        hand.does(Input::Press { at: at(0.5, 1.0), razor: false, shift: false });
        hand.does(Input::Release);
        hand.does(Input::Press { at: at(1.5, 9.0), razor: false, shift: true }); // Shift adds clip 2
        assert_eq!(hand.me.selected, [ClipId(1), ClipId(2)]);

        // Drag two tracks down and four beats along. Nothing happens to the document yet.
        let dragging = hand.does(Input::Move { at: at(3.5, 13.0), razor: false });
        assert_eq!(dragging, Outcome::default());
        assert_eq!(hand.me.dragging, Some(Drag { tracks: 2, beats: 4.0 }));
        assert_eq!(hand.me.tool(), Some(Tool::Move));
        assert_eq!(placed(&clip(1, 0, 0.0), &hand.me.selected, hand.me.dragging, LENGTH), (2, 4.0), "drawn where it will land");

        // The drop: both clips move, as one step. Clip 3 wasn't selected.
        let dropped = hand.does(Input::Release);
        assert_eq!(
            dropped.actions,
            [TimelineAction::MoveClip { id: ClipId(1), track: 2, start_beats: 4.0 }, TimelineAction::MoveClip { id: ClipId(2), track: 3, start_beats: 12.0 }]
        );
        assert_eq!((hand.me.dragging, hand.gesture, hand.me.tool()), (None, None, Some(Tool::Pointer)));
    }

    #[test]
    fn a_click_that_moves_nothing_changes_nothing() {
        let mut hand = Hand::on([clip(1, 0, 0.0)]);
        hand.does(Input::Press { at: at(0.5, 1.0), razor: false, shift: false });
        assert_eq!(hand.does(Input::Release), Outcome::default());
        assert_eq!(hand.me.selected, [ClipId(1)]);
    }

    #[test]
    fn a_marquee_selects_what_it_covers() {
        let mut hand = Hand::on([clip(1, 0, 0.0), clip(2, 1, 8.0), clip(3, 3, 20.0)]);
        // Press on empty space past clip 2, and drag back up and to the left.
        hand.does(Input::Press { at: at(1.8, 13.0), razor: false, shift: false });
        hand.does(Input::Move { at: at(0.2, 2.0), razor: false });
        assert_eq!(hand.me.marquee, Some(Marquee { from: at(1.8, 13.0), to: at(0.2, 2.0) }), "others see it being drawn");
        assert_eq!(hand.does(Input::Release), Outcome::default(), "selecting isn't a change to the document");
        assert_eq!(hand.me.selected, [ClipId(1), ClipId(2)]);
        assert_eq!(hand.me.marquee, None);
    }

    #[test]
    fn the_razor_cuts_on_the_quarter_beat() {
        let mut hand = Hand::on([clip(1, 0, 0.0)]);
        let cut = hand.does(Input::Press { at: at(0.5, 1.37), razor: true, shift: false });
        assert_eq!(cut.actions, [TimelineAction::SplitClip { id: ClipId(1), at_beats: 1.25, new_id: ClipId(101) }]);
        assert_eq!(hand.gesture, None, "a cut isn't a drag");
        // On empty space it does nothing.
        assert_eq!(hand.does(Input::Press { at: at(2.5, 30.0), razor: true, shift: false }), Outcome::default());
    }

    #[test]
    fn a_double_click_on_empty_space_adds_a_clip_and_selects_it() {
        let mut hand = Hand::on([]);
        let added = hand.does(Input::DoubleClick { at: at(2.7, 9.6) });
        assert_eq!(added.actions, [TimelineAction::AddClip { clip: Clip { id: ClipId(101), track: 2, start_beats: 9.0, length_beats: NEW_CLIP_BEATS } }]);
        assert_eq!(hand.me.selected, [ClipId(101)]);
    }

    #[test]
    fn a_click_on_the_ruler_seeks_and_a_drag_selects_time() {
        let mut hand = Hand::on([]);
        hand.does(Input::RulerPress { beats: 8.0 });
        let clicked = hand.does(Input::RulerRelease { beats: 8.1 });
        assert_eq!(clicked.seek_beats, Some(8.1));

        hand.does(Input::RulerPress { beats: 8.0 });
        hand.does(Input::RulerMove { beats: 15.6, down: 0.5 });
        assert_eq!(hand.me.cursor, Some(Cursor::Ruler { beats: 15.6, down: 0.5 }));
        assert_eq!(hand.me.time_selection, Some(TimeSpan { from_beats: 8.0, to_beats: 16.0 }));
        assert_eq!(hand.does(Input::RulerRelease { beats: 15.6 }).seek_beats, None, "a drag doesn't seek");
        assert_eq!(hand.me.tool(), None, "there's no tool on the ruler");
    }

    #[test]
    fn leaving_ends_whatever_was_going_on() {
        let mut hand = Hand::on([clip(1, 0, 0.0)]);
        hand.does(Input::Press { at: at(0.5, 1.0), razor: false, shift: false });
        hand.does(Input::Move { at: at(2.5, 9.0), razor: false });
        hand.does(Input::Leave);
        assert_eq!((hand.gesture, hand.me.cursor, hand.me.dragging), (None, None, None));
        assert_eq!(hand.does(Input::Release), Outcome::default(), "nothing is dropped after leaving");
    }
}
