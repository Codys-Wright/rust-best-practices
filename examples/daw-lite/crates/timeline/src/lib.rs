//! The timeline contract: clips on tracks, as Document state.
//!
//! [`Timeline::apply`] is the rule for every action, as a pure function of
//! plain values. An implementation that keeps the clips somewhere else (a
//! shared document, see `timeline-doc`) is tested against it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many tracks the timeline has.
pub const TRACKS: u32 = 4;

/// Chosen at random by whoever creates the clip, so two people creating
/// clips at once never pick the same one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ClipId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Clip {
    pub id: ClipId,
    pub track: u32,
    pub start_beats: f64,
    pub length_beats: f64,
}

impl Clip {
    /// On a real track, at or after the start, and longer than nothing.
    pub fn is_valid(&self) -> bool {
        self.track < TRACKS && self.start_beats >= 0.0 && self.length_beats > 0.0
    }
}

/// Everything anyone can do to the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum TimelineAction {
    /// Add a clip.
    AddClip { clip: Clip },
    /// Move a clip to a track and a position, in beats.
    MoveClip { id: ClipId, track: u32, start_beats: f64 },
    /// Remove a clip.
    RemoveClip { id: ClipId },
    /// Cut a clip in two at a position inside it. The second half gets `new_id`.
    SplitClip { id: ClipId, at_beats: f64, new_id: ClipId },
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error, Serialize, Deserialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum TimelineError {
    #[error("there is no clip {}", id.0)]
    NoSuchClip { id: ClipId },
    #[error("clip {} already exists", id.0)]
    ClipExists { id: ClipId },
    #[error("that position is off the timeline")]
    OffTheTimeline,
    #[error("that position isn't inside the clip")]
    NotInsideClip,
}

/// The clips, in id order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Timeline {
    clips: Vec<Clip>,
}

impl Timeline {
    /// A timeline of `clips`. Invalid clips are left out: a merged document
    /// can hold anything, and this is where it becomes safe to show.
    pub fn from_clips(clips: impl IntoIterator<Item = Clip>) -> Self {
        let mut clips: Vec<Clip> = clips.into_iter().filter(Clip::is_valid).collect();
        clips.sort_by_key(|clip| clip.id);
        clips.dedup_by_key(|clip| clip.id);
        Self { clips }
    }

    pub fn clips(&self) -> &[Clip] {
        &self.clips
    }

    pub fn clip(&self, id: ClipId) -> Option<&Clip> {
        self.clips.iter().find(|clip| clip.id == id)
    }

    /// The timeline after `action`, or why the action is refused.
    pub fn apply(&self, action: TimelineAction) -> Result<Self, TimelineError> {
        let mut clips = self.clips.clone();
        match action {
            TimelineAction::AddClip { clip } if self.clip(clip.id).is_some() => return Err(TimelineError::ClipExists { id: clip.id }),
            TimelineAction::AddClip { clip } if !clip.is_valid() => return Err(TimelineError::OffTheTimeline),
            TimelineAction::AddClip { clip } => clips.push(clip),
            TimelineAction::MoveClip { id, track, start_beats } => {
                let clip = clips.iter_mut().find(|clip| clip.id == id).ok_or(TimelineError::NoSuchClip { id })?;
                (clip.track, clip.start_beats) = (track, start_beats);
                if !clip.is_valid() {
                    return Err(TimelineError::OffTheTimeline);
                }
            }
            TimelineAction::RemoveClip { id } => {
                let before = clips.len();
                clips.retain(|clip| clip.id != id);
                if clips.len() == before {
                    return Err(TimelineError::NoSuchClip { id });
                }
            }
            TimelineAction::SplitClip { new_id, .. } if self.clip(new_id).is_some() => return Err(TimelineError::ClipExists { id: new_id }),
            TimelineAction::SplitClip { id, at_beats, new_id } => {
                let clip = clips.iter_mut().find(|clip| clip.id == id).ok_or(TimelineError::NoSuchClip { id })?;
                let end = clip.start_beats + clip.length_beats;
                if !(at_beats > clip.start_beats && at_beats < end) {
                    return Err(TimelineError::NotInsideClip);
                }
                clip.length_beats = at_beats - clip.start_beats;
                let second = Clip { id: new_id, track: clip.track, start_beats: at_beats, length_beats: end - at_beats };
                clips.push(second);
            }
        }
        Ok(Self::from_clips(clips))
    }
}

/// A copy of the timeline that can be edited here and kept in step with
/// other people's copies.
///
/// Whoever holds one doesn't know how it's stored or merged. `timeline-doc`
/// implements this over a shared document; a test can implement it over a
/// plain [`Timeline`]. Changes and versions are opaque bytes: only the
/// implementation that made them reads them.
pub trait SharedTimeline {
    /// The timeline to show and play.
    fn view(&self) -> Timeline;

    /// Run several actions as one step: all of them or none, one change to
    /// send to the other copies, and one undo.
    fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Vec<u8>, TimelineError>;

    /// Take back this copy's own last step. Returns the change to send.
    fn undo(&mut self) -> Option<Vec<u8>>;

    /// Take in changes from other copies, as one batch.
    fn import_all(&mut self, changes: &[Vec<u8>]);

    /// What this copy has seen.
    fn version(&self) -> Vec<u8>;

    /// What this copy has that a copy at `their_version` lacks. `None` when
    /// there's nothing (or `their_version` isn't a version).
    fn missing_from(&self, their_version: &[u8]) -> Option<Vec<u8>>;

    /// Everything, for a copy that has nothing.
    fn everything(&self) -> Vec<u8>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use TimelineAction::*;

    fn clip(id: u64, track: u32, start: f64) -> Clip {
        Clip { id: ClipId(id), track, start_beats: start, length_beats: 4.0 }
    }

    #[test]
    fn add_move_remove() {
        let timeline = Timeline::default().apply(AddClip { clip: clip(1, 0, 0.0) }).unwrap();
        let moved = timeline.apply(MoveClip { id: ClipId(1), track: 2, start_beats: 8.0 }).unwrap();
        assert_eq!(moved.clips(), [clip(1, 2, 8.0)]);
        assert!(moved.apply(RemoveClip { id: ClipId(1) }).unwrap().clips().is_empty());
    }

    #[test]
    fn actions_are_refused_with_a_reason() {
        let timeline = Timeline::default().apply(AddClip { clip: clip(1, 0, 0.0) }).unwrap();
        assert_eq!(timeline.apply(AddClip { clip: clip(1, 1, 4.0) }), Err(TimelineError::ClipExists { id: ClipId(1) }));
        assert_eq!(timeline.apply(MoveClip { id: ClipId(1), track: 9, start_beats: 0.0 }), Err(TimelineError::OffTheTimeline));
        assert_eq!(timeline.apply(MoveClip { id: ClipId(1), track: 0, start_beats: f64::NAN }), Err(TimelineError::OffTheTimeline));
        assert_eq!(timeline.apply(RemoveClip { id: ClipId(7) }), Err(TimelineError::NoSuchClip { id: ClipId(7) }));
    }

    #[test]
    fn a_split_makes_two_clips_that_cover_the_same_time() {
        let timeline = Timeline::default().apply(AddClip { clip: clip(1, 2, 8.0) }).unwrap(); // beats 8 to 12
        let split = timeline.apply(SplitClip { id: ClipId(1), at_beats: 9.0, new_id: ClipId(2) }).unwrap();
        assert_eq!(split.clips(), [
            Clip { id: ClipId(1), track: 2, start_beats: 8.0, length_beats: 1.0 },
            Clip { id: ClipId(2), track: 2, start_beats: 9.0, length_beats: 3.0 },
        ]);
        for outside in [8.0, 12.0, 20.0, f64::NAN] {
            assert_eq!(timeline.apply(SplitClip { id: ClipId(1), at_beats: outside, new_id: ClipId(2) }), Err(TimelineError::NotInsideClip));
        }
        assert_eq!(timeline.apply(SplitClip { id: ClipId(1), at_beats: 9.0, new_id: ClipId(1) }), Err(TimelineError::ClipExists { id: ClipId(1) }));
    }

    #[test]
    fn invalid_clips_from_a_merge_are_left_out() {
        let merged = Timeline::from_clips([clip(1, 0, 0.0), clip(2, 99, 0.0), clip(3, 1, -4.0)]);
        assert_eq!(merged.clips(), [clip(1, 0, 0.0)]);
    }
}
