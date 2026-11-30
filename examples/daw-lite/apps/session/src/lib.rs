//! What every participant in a session holds, whatever it runs on: a
//! browser tab, a desktop app, the engine.
//!
//! - the **Document**: the shared timeline, in a `TimelineDoc`;
//! - **Presence**: where each person's pointer is, what they've selected,
//!   what they're dragging;
//! - [`Frame`]: the messages participants exchange. A frame is bytes, so it
//!   travels over anything: a WebSocket, iroh-gossip, a test's `Vec`.
//!
//! Nothing here touches a network.

use loro::{LoroValue, awareness::EphemeralStore};
use serde::{Deserialize, Serialize};
use telemetry::metric;
use timeline::{ClipId, Timeline, TimelineAction, TimelineError};
use timeline_doc::TimelineDoc;
use transport::{TransportAction, TransportError, Update};

/// Presence entries expire if their owner goes quiet for this long.
pub const PRESENCE_TIMEOUT_MS: i64 = 6_000;

// ── frames ───────────────────────────────────────────────────────────────

/// One message between participants.
///
/// Adding a kind of message is adding a variant. The encoding is derived,
/// and every `match` on a frame is exhaustive, so the compiler lists each
/// place that has to decide what the new one means.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Frame {
    /// Changes to the document. Reliable: every one must arrive (or be repaired).
    Doc(#[serde(with = "serde_bytes")] Vec<u8>),
    /// Someone's presence. Latest wins; a lost one doesn't matter.
    Presence(#[serde(with = "serde_bytes")] Vec<u8>),
    /// "Here is what I have": the receiver answers with what the sender lacks.
    Version(#[serde(with = "serde_bytes")] Vec<u8>),
    /// The engine's transport, when it changes.
    Transport(Update),
    /// Ask the engine to run a transport action.
    Action(TransportAction),
    /// The engine refused an action, and why: the error itself, so whoever
    /// shows it decides the words.
    Refused(TransportError),
    /// How one screen has been performing, for the engine to report.
    Perf(Perf),
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        rmp_serde::to_vec_named(self).expect("a frame is plain data, which always encodes")
    }

    /// `None` for bytes that aren't a frame: they're dropped, never trusted.
    pub fn decode(bytes: &[u8]) -> Option<Frame> {
        rmp_serde::from_slice(bytes).ok()
    }
}

/// Measurement: one screen's last second or so. Each screen measures
/// itself and sends this to the engine, which turns it into metrics, so
/// a browser tab needs no telemetry code of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Perf {
    /// "web" or "desktop".
    pub platform: String,
    /// How long this covers, in seconds.
    pub seconds: f64,
    /// Frames drawn in that time.
    pub frames: u32,
    /// The usual time between frames, in milliseconds (the median).
    pub frame_ms: f64,
    /// 99 in 100 frames came sooner than this.
    pub frame_p99_ms: f64,
    pub frame_max_ms: f64,
    /// Frames that took more than half again as long as usual: each is a
    /// visible stutter.
    pub long_frames: u32,
    /// How many times the screen's root re-rendered.
    pub renders: u32,
    /// Frames (messages) taken in from the session.
    pub messages_in: u32,
}

impl Perf {
    pub fn fps(&self) -> f64 {
        if self.seconds > 0.0 { f64::from(self.frames) / self.seconds } else { 0.0 }
    }
}

// ── presence ─────────────────────────────────────────────────────────────

/// A place on the tracks, in the document's own units, never pixels:
/// everyone's window is a different size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    /// Rows down from the top of the first track. 1.5 is halfway down the second.
    pub row: f64,
    pub beats: f64,
}

/// What a pointer over the tracks would do.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    #[default]
    Pointer,
    /// Cuts a clip in two where it's clicked.
    Razor,
    /// Dragging the selected clips.
    Move,
}

/// Where someone's pointer is, which also says how it's drawn. A razor on
/// the ruler can't be written down.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Cursor {
    /// Over the tracks, holding a tool.
    Tracks { at: Point, tool: Tool },
    /// Over the ruler, where a drag selects time and a click seeks.
    /// `down` is how far down the ruler it is, from 0 to 1.
    Ruler { beats: f64, down: f64 },
}

/// How far a drag has moved the selection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Drag {
    pub tracks: i32,
    pub beats: f64,
}

/// A marquee being drawn, by two opposite corners.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Marquee {
    pub from: Point,
    pub to: Point,
}

/// A span of time someone has selected.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimeSpan {
    pub from_beats: f64,
    pub to_beats: f64,
}

/// What one person is doing right now. Sent live, never saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Presence {
    pub name: String,
    /// The colour others draw this person in, 0 to 359.
    pub hue: u16,
    pub cursor: Option<Cursor>,
    /// The clips they have selected.
    pub selected: Vec<ClipId>,
    /// While they drag their selection.
    pub dragging: Option<Drag>,
    pub marquee: Option<Marquee>,
    pub time_selection: Option<TimeSpan>,
}

impl Presence {
    /// Someone who has just arrived. Their colour comes from their peer number.
    pub fn new(peer: u64, name: impl Into<String>) -> Self {
        Self { name: name.into(), hue: (peer % 360) as u16, cursor: None, selected: Vec::new(), dragging: None, marquee: None, time_selection: None }
    }

    /// The tool they hold, when their pointer is over the tracks.
    pub fn tool(&self) -> Option<Tool> {
        match self.cursor {
            Some(Cursor::Tracks { tool, .. }) => Some(tool),
            Some(Cursor::Ruler { .. }) | None => None,
        }
    }
}

// ── the session ──────────────────────────────────────────────────────────

/// One participant's copy of the document, and everyone else's presence.
///
/// A participant's *own* presence isn't in here: it's theirs to keep,
/// wherever suits them (a screen keeps it in a signal). The session only
/// turns it into a frame.
pub struct Session {
    peer: u64,
    doc: TimelineDoc,
    presence: EphemeralStore,
}

impl Session {
    /// `peer` must be different for every participant.
    pub fn new(peer: u64) -> Self {
        Self { peer, doc: TimelineDoc::new(peer), presence: EphemeralStore::new(PRESENCE_TIMEOUT_MS) }
    }

    pub fn peer(&self) -> u64 {
        self.peer
    }

    // ── the document ─────────────────────────────────────────────────────

    pub fn timeline(&self) -> Timeline {
        self.doc.view()
    }

    /// Run an action on our own copy, at once. The frame is for everyone else.
    pub fn execute(&mut self, action: TimelineAction) -> Result<Frame, TimelineError> {
        self.doc.execute(action).map(Frame::Doc)
    }

    /// Run several actions as one step: one change to send, one undo.
    pub fn execute_all(&mut self, actions: &[TimelineAction]) -> Result<Frame, TimelineError> {
        self.doc.execute_all(actions).map(Frame::Doc)
    }

    /// Take back our last action.
    pub fn undo(&mut self) -> Option<Frame> {
        self.doc.undo().map(Frame::Doc)
    }

    /// Everything we have, for someone who has nothing.
    pub fn snapshot(&self) -> Frame {
        Frame::Doc(self.doc.changes_since(&Default::default()))
    }

    /// "Here is what I have." Sent now and then, so anyone who's missing
    /// something, or has something we lack, finds out.
    pub fn version(&self) -> Frame {
        Frame::Version(self.doc.version().encode())
    }

    // ── presence ─────────────────────────────────────────────────────────

    /// Our presence as a frame. Send it when it changes (at a steady rate:
    /// a pointer moves far more often than it's worth sending), and now and
    /// then anyway, so newcomers see us and our entry doesn't expire.
    pub fn presence_frame(&self, mine: &Presence) -> Frame {
        let key = self.peer.to_string();
        self.presence.set(&key, serde_json::to_string(mine).expect("presence is plain data, which always encodes"));
        Frame::Presence(self.presence.encode(&key))
    }

    /// Everyone else who's here, by peer.
    pub fn others(&self) -> Vec<(u64, Presence)> {
        self.presence.remove_outdated();
        let mut others: Vec<(u64, Presence)> = self
            .presence
            .get_all_states()
            .iter()
            .filter_map(|(key, value)| {
                let peer: u64 = key.parse().ok()?;
                let LoroValue::String(json) = value else { return None };
                (peer != self.peer).then_some((peer, serde_json::from_str(json).ok()?))
            })
            .collect();
        others.sort_by_key(|(peer, _)| *peer);
        others
    }

    // ── receiving ────────────────────────────────────────────────────────

    /// Take in what arrived since we last looked. Document changes are
    /// imported as one batch. Returns frames to send in reply (to a
    /// `Version` from someone who lacks what we have).
    pub fn receive(&mut self, frames: impl IntoIterator<Item = Frame>) -> Vec<Frame> {
        let (mut changes, mut replies) = (Vec::new(), Vec::new());
        for frame in frames {
            match frame {
                Frame::Doc(bytes) => changes.push(bytes),
                Frame::Presence(bytes) => {
                    // Bytes that aren't presence are dropped.
                    let _ = self.presence.apply(&bytes);
                }
                Frame::Version(bytes) => {
                    if let Ok(theirs) = loro::VersionVector::decode(&bytes) {
                        let missing = self.doc.changes_since(&theirs);
                        // Only answer if we really have something they lack.
                        if self.doc.version().partial_cmp(&theirs).is_none_or(|order| order.is_gt()) {
                            replies.push(Frame::Doc(missing));
                        }
                    }
                }
                // These are between a screen and the engine. They mean
                // nothing to the document or to presence.
                Frame::Transport(_) | Frame::Action(_) | Frame::Refused(_) | Frame::Perf(_) => {}
            }
        }
        if !changes.is_empty() {
            // One import per batch, however many changes arrived: the counter
            // and the histogram together prove it.
            tracing::debug!({ metric::DOCUMENT_IMPORTS } = 1_u64, { metric::IMPORT_CHANGES } = changes.len() as u64, "imported");
            self.doc.import_all(&changes);
        }
        replies
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::Clip;

    fn clip(id: u64, track: u32, start: f64) -> Clip {
        Clip { id: ClipId(id), track, start_beats: start, length_beats: 4.0 }
    }

    /// Send every frame through bytes, as a network would.
    fn deliver(to: &mut Session, frames: impl IntoIterator<Item = Frame>) -> Vec<Frame> {
        to.receive(frames.into_iter().map(|f| Frame::decode(&f.encode()).expect("a frame")))
    }

    #[test]
    fn two_people_see_each_others_edits() {
        let (mut cody, mut carter) = (Session::new(1), Session::new(2));
        let added = cody.execute(TimelineAction::AddClip { clip: clip(1, 0, 0.0) }).unwrap();
        deliver(&mut carter, [added]);
        let moved = carter.execute(TimelineAction::MoveClip { id: ClipId(1), track: 2, start_beats: 8.0 }).unwrap();
        deliver(&mut cody, [moved]);
        assert_eq!(cody.timeline(), carter.timeline());
        assert_eq!(cody.timeline().clips(), [clip(1, 2, 8.0)]);
    }

    #[test]
    fn presence_travels_and_never_touches_the_document() {
        let (cody, mut carter) = (Session::new(1), Session::new(2));
        let mut me = Presence::new(1, "Cody");
        me.selected = vec![ClipId(1)];
        me.dragging = Some(Drag { tracks: 3, beats: 12.0 });
        me.cursor = Some(Cursor::Tracks { at: Point { row: 1.5, beats: 6.0 }, tool: Tool::Move });
        deliver(&mut carter, [cody.presence_frame(&me)]);

        let others = carter.others();
        assert_eq!(others, [(1, me.clone())], "it arrives whole");
        assert_eq!(others[0].1.tool(), Some(Tool::Move));
        assert!(carter.timeline().clips().is_empty());
        assert!(cody.others().is_empty(), "we don't list ourselves");
    }

    #[test]
    fn a_newcomer_catches_up_from_a_version_exchange() {
        let (mut old, mut new) = (Session::new(1), Session::new(2));
        old.execute(TimelineAction::AddClip { clip: clip(1, 0, 0.0) }).unwrap();
        old.execute(TimelineAction::AddClip { clip: clip(2, 1, 4.0) }).unwrap();

        // The newcomer says what it has (nothing); the old hand answers with what's missing.
        let replies = deliver(&mut old, [new.version()]);
        assert_eq!(replies.len(), 1);
        deliver(&mut new, replies);
        assert_eq!(new.timeline(), old.timeline());

        // Once they agree, a version gets no answer.
        assert!(deliver(&mut old, [new.version()]).is_empty());
        assert!(deliver(&mut new, [old.version()]).is_empty());
    }

    #[test]
    fn every_kind_of_frame_survives_the_trip() {
        use transport::{TransportAction, TransportError, TransportState};
        let perf = Perf { platform: "web".into(), seconds: 1.0, frames: 60, frame_ms: 16.7, frame_p99_ms: 17.0, frame_max_ms: 18.0, long_frames: 0, renders: 3, messages_in: 1 };
        for frame in [
            Frame::Doc(vec![0, 1, 2, 255]),
            Frame::Presence(vec![]),
            Frame::Version(vec![7; 300]),
            Frame::Transport(Update { state: TransportState::new(120.0, 64.0), now: 42 }),
            Frame::Action(TransportAction::Seek { beats: 8.0 }),
            Frame::Refused(TransportError::OutOfRange { beats: 99.0, length: 64.0 }),
            Frame::Perf(perf),
        ] {
            assert_eq!(Frame::decode(&frame.encode()), Some(frame));
        }
    }

    #[test]
    fn frames_that_are_not_frames_are_dropped() {
        assert_eq!(Frame::decode(&[]), None);
        assert_eq!(Frame::decode(&[99, 1, 2]), None);
        assert_eq!(Frame::decode(b"{\"Action\":"), None);
    }
}
