//! A shared timeline for tests.
//!
//! The real one (`timeline-doc`) is a CRDT document. This one is the
//! simplest thing that keeps the contract's promises: every copy keeps every
//! step anyone has made, and the timeline is those steps replayed in one
//! agreed order (by who made them, then when). Copies that have seen the
//! same steps therefore show the same timeline, whatever order they arrived
//! in. A step that no longer applies after a merge is skipped. Undo is a
//! step too: it names the step it takes back, and the replay leaves that
//! one out.
//!
//! It keeps the same promises as the document (`timeline-conformance`
//! checks both), but it doesn't merge field by field as the document does.
//! So it's for testing what *holds* a timeline (a session, a hub), not
//! merging itself.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use timeline::{SharedTimeline, Timeline, TimelineAction, TimelineError};

/// Who made a step, and their count of steps so far.
type Key = (u64, u64);

/// One step: who made it, their count of steps so far, and what it did.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Step {
    peer: u64,
    number: u64,
    actions: Vec<TimelineAction>,
    /// The step this one takes back, if it's an undo.
    undoes: Option<Key>,
}

pub struct FakeTimeline {
    peer: u64,
    /// Every step this copy has seen, in the order all copies replay them.
    steps: BTreeMap<Key, Step>,
}

impl FakeTimeline {
    /// A new, empty copy. `peer` must be different for every copy.
    pub fn new(peer: u64) -> Self {
        Self { peer, steps: BTreeMap::new() }
    }

    fn have(&self) -> BTreeSet<Key> {
        self.steps.keys().copied().collect()
    }

    fn undone(&self) -> BTreeSet<Key> {
        self.steps.values().filter_map(|step| step.undoes).collect()
    }

    /// Add a step of this copy's own, and return it as a change to send.
    fn add(&mut self, actions: &[TimelineAction], undoes: Option<Key>) -> Vec<u8> {
        let number = self.steps.keys().filter(|(peer, _)| *peer == self.peer).count() as u64 + 1;
        let step = Step { peer: self.peer, number, actions: actions.to_vec(), undoes };
        let change = Self::encode(&[&step]);
        self.steps.insert((self.peer, number), step);
        change
    }

    fn encode(steps: &[&Step]) -> Vec<u8> {
        serde_json::to_vec(steps).expect("steps are plain data, which always encodes")
    }
}

impl SharedTimeline for FakeTimeline {
    fn view(&self) -> Timeline {
        let undone = self.undone();
        self.steps.iter().filter(|(key, _)| !undone.contains(key)).fold(Timeline::default(), |timeline, (_, step)| {
            // All of a step or none of it; one that no longer applies is skipped.
            step.actions.iter().try_fold(timeline.clone(), |t, action| t.apply(*action)).unwrap_or(timeline)
        })
    }

    fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Vec<u8>, TimelineError> {
        actions.iter().try_fold(self.view(), |timeline, action| timeline.apply(*action))?;
        Ok(self.add(actions, None))
    }

    fn undo(&mut self) -> Option<Vec<u8>> {
        // This copy's last step that is neither an undo nor undone already.
        let undone = self.undone();
        let last = self.steps.iter().rev().find(|(key, step)| key.0 == self.peer && step.undoes.is_none() && !undone.contains(key));
        let key = *last?.0;
        Some(self.add(&[], Some(key)))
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
        let theirs: BTreeSet<Key> = serde_json::from_slice(their_version).ok()?;
        let missing: Vec<&Step> = self.steps.iter().filter(|(key, _)| !theirs.contains(key)).map(|(_, step)| step).collect();
        (!missing.is_empty()).then(|| Self::encode(&missing))
    }

    fn everything(&self) -> Vec<u8> {
        Self::encode(&self.steps.values().collect::<Vec<_>>())
    }
}
