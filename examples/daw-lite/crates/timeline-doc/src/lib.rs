//! The timeline as a shared document.
//!
//! Every device holds a [`TimelineDoc`]. An action edits the local copy at
//! once and yields the bytes of that change, to send to the other devices.
//! Their copies [`import`](TimelineDoc::import) the bytes. Copies that have
//! seen the same changes are identical, whatever order the changes came in.
//!
//! This crate has no networking. How the bytes travel is someone else's job.

use loro::{ExportMode, LoroDoc, LoroMap, LoroValue, UndoManager, VersionVector};
use timeline::{Clip, ClipId, Timeline, TimelineAction, TimelineError};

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
        let clips = self.doc.get_map("clips").get_deep_value();
        let LoroValue::Map(clips) = clips else { return Timeline::default() };
        Timeline::from_clips(clips.iter().filter_map(|(key, fields)| {
            let LoroValue::Map(fields) = fields else { return None };
            let number = |name: &str| match fields.get(name)? {
                LoroValue::Double(n) => Some(*n),
                LoroValue::I64(n) => Some(*n as f64),
                _ => None,
            };
            // A clip missing a field (a merge can leave one) is skipped.
            Some(Clip { id: ClipId(key.parse().ok()?), track: number("track")? as u32, start_beats: number("start")?, length_beats: number("length")? })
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
        // The contract's rule decides, for the whole batch, before anything is written.
        actions.iter().try_fold(self.view(), |timeline, action| timeline.apply(*action))?;
        let before = self.doc.oplog_vv();
        for action in actions {
            self.write(*action).expect("an edit to our own document");
        }
        self.doc.commit();
        Ok(self.changes_since(&before))
    }

    /// Write one action into the document. One field per fact, so edits by
    /// different people to different fields of a clip both survive a merge.
    fn write(&self, action: TimelineAction) -> loro::LoroResult<()> {
        let clips = self.doc.get_map("clips");
        let add = |clip: Clip| -> loro::LoroResult<()> {
            let fields = clips.insert_container(&clip.id.0.to_string(), LoroMap::new())?;
            fields.insert("track", i64::from(clip.track))?;
            fields.insert("start", clip.start_beats)?;
            fields.insert("length", clip.length_beats)
        };
        match action {
            TimelineAction::AddClip { clip } => add(clip)?,
            TimelineAction::MoveClip { id, track, start_beats } => {
                if let Some(fields) = self.fields(id) {
                    fields.insert("track", i64::from(track))?;
                    fields.insert("start", start_beats)?;
                }
            }
            TimelineAction::RemoveClip { id } => clips.delete(&id.0.to_string())?,
            TimelineAction::SplitClip { id, at_beats, new_id } => {
                if let (Some(fields), Some(clip)) = (self.fields(id), self.view().clip(id).copied()) {
                    fields.insert("length", at_beats - clip.start_beats)?;
                    add(Clip { id: new_id, track: clip.track, start_beats: at_beats, length_beats: clip.start_beats + clip.length_beats - at_beats })?;
                }
            }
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
        self.doc.get_map("clips").get(&id.0.to_string())?.into_container().ok()?.into_map().ok()
    }
}
