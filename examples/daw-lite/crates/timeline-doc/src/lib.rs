//! The timeline as a shared document.
//!
//! Every device holds a [`TimelineDoc`]. An action edits the local copy at
//! once and yields the bytes of that change, to send to the other devices.
//! Their copies [`import`](TimelineDoc::import) the bytes. Copies that have
//! seen the same changes are identical, whatever order the changes came in.
//!
//! This crate has no networking. How the bytes travel is someone else's job.

use loro::{ExportMode, LoroDoc, LoroMap, LoroValue, UndoManager, VersionVector};
use timeline::{Clip, ClipId, SharedTimeline, Timeline, TimelineAction, TimelineError};

/// Where the document keeps things. Written and read through these names
/// only, so a name can't be spelled two ways.
const CLIPS: &str = "clips";
const TRACK: &str = "track";
const START: &str = "start";
const LENGTH: &str = "length";

fn key(id: ClipId) -> String {
    id.0.to_string()
}

pub struct TimelineDoc {
    doc: LoroDoc,
    undo: UndoManager,
}

impl TimelineDoc {
    /// A new, empty copy. `peer` must be different on every device.
    pub fn new(peer: u64) -> Self {
        let doc = LoroDoc::new();
        doc.set_peer_id(peer).expect("a peer id");
        let mut undo = UndoManager::new(&doc);
        undo.set_merge_interval(0); // one action is one undo step
        Self { doc, undo }
    }

    /// The timeline to show and play: whatever is in the document, made valid.
    pub fn view(&self) -> Timeline {
        let clips = self.doc.get_map(CLIPS).get_deep_value();
        let LoroValue::Map(clips) = clips else { return Timeline::default() };
        Timeline::from_clips(clips.iter().filter_map(|(key, fields)| {
            let LoroValue::Map(fields) = fields else { return None };
            let number = |name: &str| match fields.get(name)? {
                LoroValue::Double(n) => Some(*n),
                LoroValue::I64(n) => Some(*n as f64),
                _ => None,
            };
            // A clip missing a field (a merge can leave one) is skipped.
            Some(Clip { id: ClipId(key.parse().ok()?), track: number(TRACK)? as u32, start_beats: number(START)?, length_beats: number(LENGTH)? })
        }))
    }

    /// Run an action on this copy. Returns the bytes of the change, to send
    /// to every other device.
    pub fn execute(&mut self, action: TimelineAction) -> Result<Vec<u8>, TimelineError> {
        self.execute_all(&[action])
    }

    /// Run several actions as **one step**: all of them or none, one change
    /// to send, and one press of Undo to take them all back.
    pub fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Vec<u8>, TimelineError> {
        // The contract's rule decides everything: whether the batch is
        // allowed, and what the timeline is afterwards.
        let before = self.view();
        let after = actions.iter().try_fold(before.clone(), |timeline, action| timeline.apply(*action))?;
        let version = self.doc.oplog_vv();
        self.write(&before, &after).expect("an edit to our own document");
        self.doc.commit();
        Ok(self.changes_since(&version))
    }

    /// Write the difference between two timelines into the document.
    ///
    /// No action is named here, so a new action needs no code in this
    /// crate. Only the fields that changed are written, one field per fact,
    /// so edits by different people to different fields of a clip both
    /// survive a merge.
    fn write(&self, before: &Timeline, after: &Timeline) -> loro::LoroResult<()> {
        let clips = self.doc.get_map(CLIPS);
        for clip in after.clips() {
            match before.clip(clip.id) {
                None => {
                    let fields = clips.insert_container(&key(clip.id), LoroMap::new())?;
                    fields.insert(TRACK, i64::from(clip.track))?;
                    fields.insert(START, clip.start_beats)?;
                    fields.insert(LENGTH, clip.length_beats)?;
                }
                Some(was) => {
                    let Some(fields) = self.fields(clip.id) else { continue };
                    if was.track != clip.track {
                        fields.insert(TRACK, i64::from(clip.track))?;
                    }
                    if was.start_beats != clip.start_beats {
                        fields.insert(START, clip.start_beats)?;
                    }
                    if was.length_beats != clip.length_beats {
                        fields.insert(LENGTH, clip.length_beats)?;
                    }
                }
            }
        }
        for gone in before.clips().iter().filter(|clip| after.clip(clip.id).is_none()) {
            clips.delete(&key(gone.id))?;
        }
        Ok(())
    }

    /// Take back this device's last action, leaving everyone else's alone.
    /// Returns the bytes of that change, or `None` if there's nothing to undo.
    pub fn undo(&mut self) -> Option<Vec<u8>> {
        let before = self.doc.oplog_vv();
        self.undo.undo().ok()?.then(|| self.changes_since(&before))
    }

    /// Take in changes from another device. Safe to call with changes this
    /// copy already has, or whose earlier changes haven't arrived yet.
    pub fn import(&mut self, bytes: &[u8]) {
        if let Err(error) = self.doc.import(bytes) {
            // Bytes that aren't a change (corrupt, or not ours) are dropped.
            debug_assert!(false, "import failed: {error}");
        }
    }

    /// Take in several changes at once. Much cheaper than one at a time:
    /// the document works out what changed once, not once per change. Import
    /// everything that arrived since the last frame this way.
    pub fn import_all(&mut self, changes: &[Vec<u8>]) {
        if let Err(error) = self.doc.import_batch(changes) {
            debug_assert!(false, "import failed: {error}");
        }
    }

    /// What this copy has seen.
    pub fn version(&self) -> VersionVector {
        self.doc.oplog_vv()
    }

    /// Everything this copy has that a copy at `version` lacks.
    pub fn changes_since(&self, version: &VersionVector) -> Vec<u8> {
        self.doc.export(ExportMode::updates(version)).expect("an export of our own document")
    }

    fn fields(&self, id: ClipId) -> Option<LoroMap> {
        self.doc.get_map(CLIPS).get(&key(id))?.into_container().ok()?.into_map().ok()
    }
}

/// The contract, so whoever holds a timeline needn't know it's a Loro document.
impl SharedTimeline for TimelineDoc {
    fn view(&self) -> Timeline {
        TimelineDoc::view(self)
    }

    fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Vec<u8>, TimelineError> {
        TimelineDoc::execute_all(self, actions)
    }

    fn undo(&mut self) -> Option<Vec<u8>> {
        TimelineDoc::undo(self)
    }

    fn import_all(&mut self, changes: &[Vec<u8>]) {
        TimelineDoc::import_all(self, changes);
    }

    fn version(&self) -> Vec<u8> {
        TimelineDoc::version(self).encode()
    }

    fn missing_from(&self, their_version: &[u8]) -> Option<Vec<u8>> {
        let theirs = VersionVector::decode(their_version).ok()?;
        // Only if we really have something they lack.
        let ahead = TimelineDoc::version(self).partial_cmp(&theirs).is_none_or(|order| order.is_gt());
        ahead.then(|| self.changes_since(&theirs))
    }

    fn everything(&self) -> Vec<u8> {
        self.changes_since(&VersionVector::default())
    }
}
