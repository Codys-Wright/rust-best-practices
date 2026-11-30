//! A shared timeline for tests.
//!
//! The real one (`timeline-doc`) is a CRDT document. This one is the
//! simplest thing that keeps the contract's promise: every copy keeps every
//! step anyone has made, and the timeline is those steps replayed in one
//! agreed order (by who made them, then when). Copies that have seen the
//! same steps therefore show the same timeline, whatever order they arrived
//! in. A step that no longer applies after a merge is skipped.
//!
//! It doesn't merge field by field as the real document does, so it's for
//! testing what *holds* a timeline (a session, a hub), not merging itself.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use timeline::{SharedTimeline, Timeline, TimelineAction, TimelineError};

/// One step: who made it, their count of steps so far, and what it did.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Step {
    peer: u64,
    number: u64,
    actions: Vec<TimelineAction>,
}

pub struct FakeTimeline {
    peer: u64,
    /// Every step this copy has seen, in the order all copies replay them.
    steps: BTreeMap<(u64, u64), Step>,
}

impl FakeTimeline {
    /// A new, empty copy. `peer` must be different for every copy.
    pub fn new(peer: u64) -> Self {
        Self { peer, steps: BTreeMap::new() }
    }

    fn have(&self) -> BTreeSet<(u64, u64)> {
        self.steps.keys().copied().collect()
    }

    fn encode(steps: &[&Step]) -> Vec<u8> {
        serde_json::to_vec(steps).expect("steps are plain data, which always encodes")
    }
}

impl SharedTimeline for FakeTimeline {
    fn view(&self) -> Timeline {
        self.steps.values().fold(Timeline::default(), |timeline, step| {
            // All of a step or none of it; one that no longer applies is skipped.
            step.actions.iter().try_fold(timeline.clone(), |t, action| t.apply(*action)).unwrap_or(timeline)
        })
    }

    fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Vec<u8>, TimelineError> {
        actions.iter().try_fold(self.view(), |timeline, action| timeline.apply(*action))?;
        let number = self.steps.keys().filter(|(peer, _)| *peer == self.peer).count() as u64 + 1;
        let step = Step { peer: self.peer, number, actions: actions.to_vec() };
        let change = Self::encode(&[&step]);
        self.steps.insert((self.peer, number), step);
        Ok(change)
    }

    fn undo(&mut self) -> Option<Vec<u8>> {
        None // tests of undo belong with the real document
    }

    fn import_all(&mut self, changes: &[Vec<u8>]) {
        for change in changes {
            // Bytes that aren't steps are dropped.
            for step in serde_json::from_slice::<Vec<Step>>(change).unwrap_or_default() {
                self.steps.entry((step.peer, step.number)).or_insert(step);
            }
        }
    }

    fn version(&self) -> Vec<u8> {
        serde_json::to_vec(&self.have()).expect("a version is plain data, which always encodes")
    }

    fn missing_from(&self, their_version: &[u8]) -> Option<Vec<u8>> {
        let theirs: BTreeSet<(u64, u64)> = serde_json::from_slice(their_version).ok()?;
        let missing: Vec<&Step> = self.steps.iter().filter(|(key, _)| !theirs.contains(key)).map(|(_, step)| step).collect();
        (!missing.is_empty()).then(|| Self::encode(&missing))
    }

    fn everything(&self) -> Vec<u8> {
        Self::encode(&self.steps.values().collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::{Clip, ClipId};

    #[test]
    fn copies_that_saw_the_same_steps_agree_whatever_the_order() {
        let clip = |id, track| TimelineAction::AddClip { clip: Clip { id: ClipId(id), track, start_beats: 0.0, length_beats: 4.0 } };
        let (mut a, mut b) = (FakeTimeline::new(1), FakeTimeline::new(2));
        let from_a = a.execute_all(&[clip(1, 0)]).unwrap();
        let from_b = b.execute_all(&[clip(2, 1)]).unwrap();
        a.import_all(std::slice::from_ref(&from_b));
        b.import_all(&[from_b, from_a.clone(), from_a]); // late, and twice
        assert_eq!(a.view(), b.view());
        assert_eq!(a.view().clips().len(), 2);
        assert_eq!(a.missing_from(&b.version()), None);
    }
}
