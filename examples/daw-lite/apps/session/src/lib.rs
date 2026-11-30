//! What every participant in a session holds, whatever it runs on: a
//! browser tab, a desktop app, the engine.
//!
//! - the **Document**: the shared timeline, in a `TimelineDoc`;
//! - **Presence**: where each person's cursor is, what they've selected,
//!   what they're dragging;
//! - [`Frame`]: the messages participants exchange. A frame is bytes, so it
//!   travels over anything: a WebSocket, iroh-gossip, a test's `Vec`.
//!
//! Nothing here touches a network.

use loro::{LoroValue, awareness::EphemeralStore};
use serde::{Deserialize, Serialize};
use timeline::{ClipId, Timeline, TimelineAction, TimelineError};
use timeline_doc::TimelineDoc;
use transport::{TransportAction, TransportError, Update};

/// Presence entries expire if their owner goes quiet for this long.
pub const PRESENCE_TIMEOUT_MS: i64 = 6_000;

/// One message between participants.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// Changes to the document. Reliable: every one must arrive (or be repaired).
    Doc(Vec<u8>),
    /// Someone's presence. Latest wins; a lost one doesn't matter.
    Presence(Vec<u8>),
    /// "Here is what I have": the receiver answers with what the sender lacks.
    Version(Vec<u8>),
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

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let (tag, body) = match self {
            Frame::Doc(bytes) => (0, bytes.clone()),
            Frame::Presence(bytes) => (1, bytes.clone()),
            Frame::Version(bytes) => (2, bytes.clone()),
            Frame::Transport(update) => (3, serde_json::to_vec(update).unwrap_or_default()),
            Frame::Action(action) => (4, serde_json::to_vec(action).unwrap_or_default()),
            Frame::Refused(why) => (5, serde_json::to_vec(why).unwrap_or_default()),
            Frame::Perf(perf) => (6, serde_json::to_vec(perf).unwrap_or_default()),
        };
        [&[tag], body.as_slice()].concat()
    }

    /// `None` for bytes that aren't a frame: they're dropped, never trusted.
    pub fn decode(bytes: &[u8]) -> Option<Frame> {
        let (tag, body) = bytes.split_first()?;
        Some(match tag {
            0 => Frame::Doc(body.to_vec()),
            1 => Frame::Presence(body.to_vec()),
            2 => Frame::Version(body.to_vec()),
            3 => Frame::Transport(serde_json::from_slice(body).ok()?),
            4 => Frame::Action(serde_json::from_slice(body).ok()?),
            5 => Frame::Refused(serde_json::from_slice(body).ok()?),
            6 => Frame::Perf(serde_json::from_slice(body).ok()?),
            _ => return None,
        })
    }
}

/// The tool someone is holding.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Tool {
    #[default]
    Pointer,
    /// Cuts a clip in two where it's clicked.
    Razor,
    /// Over the ruler: selects a span of time, or seeks.
    Time,
    /// Dragging the selected clips.
    Move,
}

/// What one person is doing right now. Never saved.
///
/// Positions are in the timeline's own units, not pixels, so they mean the
/// same on every screen: *rows* down from the top of the tracks (2.5 is the
/// middle of the third track) and *beats* along.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Presence {
    pub name: String,
    /// The colour others draw this person in, 0 to 359.
    pub hue: u16,
    /// Where their pointer is: rows, beats. Row 0 is the top of the first
    /// track; the ruler above it has negative rows.
    pub cursor: Option<(f64, f64)>,
    /// What their pointer would do here, which is also how it's drawn.
    pub tool: Tool,
    /// The clips they have selected.
    pub selected: Vec<ClipId>,
    /// While they drag their selection: how far it has moved, in tracks and beats.
    pub dragging: Option<(i32, f64)>,
    /// A marquee being drawn: two opposite corners, each rows and beats.
    pub marquee: Option<((f64, f64), (f64, f64))>,
    /// A span of time they have selected: from and to, in beats.
    pub time_selection: Option<(f64, f64)>,
}

pub struct Session {
    peer: u64,
    doc: TimelineDoc,
    presence: EphemeralStore,
    mine: Presence,
}

impl Session {
    /// `peer` must be different for every participant.
    pub fn new(peer: u64, name: impl Into<String>) -> Self {
        let mine = Presence { name: name.into(), hue: (peer % 360) as u16, ..Presence::default() };
        Self { peer, doc: TimelineDoc::new(peer), presence: EphemeralStore::new(PRESENCE_TIMEOUT_MS), mine }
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

    pub fn me(&self) -> &Presence {
        &self.mine
    }

    /// Change our presence. Returns a frame only if something changed.
    pub fn update_presence(&mut self, change: impl FnOnce(&mut Presence)) -> Option<Frame> {
        let before = self.mine.clone();
        change(&mut self.mine);
        (self.mine != before).then(|| self.presence_frame())
    }

    /// Change our presence without sending anything. Returns whether it
    /// changed. Pointer positions change far more often than they're worth
    /// sending, so the caller sends [`presence_frame`](Self::presence_frame)
    /// at its own steady rate.
    pub fn change_presence(&mut self, change: impl FnOnce(&mut Presence)) -> bool {
        let before = self.mine.clone();
        change(&mut self.mine);
        self.mine != before
    }

    /// Our presence as it is, to send now and then so newcomers see us and
    /// our entry doesn't expire.
    pub fn presence_frame(&mut self) -> Frame {
        let key = self.peer.to_string();
        self.presence.set(&key, serde_json::to_string(&self.mine).unwrap_or_default());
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
                Frame::Transport(_) | Frame::Action(_) | Frame::Refused(_) | Frame::Perf(_) => {}
            }
        }
        if !changes.is_empty() {
            // One import per batch, however many changes arrived: the counter
            // and the histogram together prove it.
            tracing::debug!(monotonic_counter.document_imports = 1_u64, histogram.import_changes = changes.len() as u64, "imported");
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
        let (mut cody, mut carter) = (Session::new(1, "Cody"), Session::new(2, "Carter"));
        let added = cody.execute(TimelineAction::AddClip { clip: clip(1, 0, 0.0) }).unwrap();
        deliver(&mut carter, [added]);
        let moved = carter.execute(TimelineAction::MoveClip { id: ClipId(1), track: 2, start_beats: 8.0 }).unwrap();
        deliver(&mut cody, [moved]);
        assert_eq!(cody.timeline(), carter.timeline());
        assert_eq!(cody.timeline().clips(), [clip(1, 2, 8.0)]);
    }

    #[test]
    fn presence_travels_and_never_touches_the_document() {
        let (mut cody, mut carter) = (Session::new(1, "Cody"), Session::new(2, "Carter"));
        let frame = cody.update_presence(|p| (p.selected, p.dragging) = (vec![ClipId(1)], Some((3, 12.0)))).expect("it changed");
        assert!(cody.update_presence(|p| p.dragging = Some((3, 12.0))).is_none(), "no change, no frame");
        assert!(!cody.change_presence(|p| p.tool = Tool::Pointer) && cody.change_presence(|p| p.tool = Tool::Razor));
        deliver(&mut carter, [frame]);

        let others = carter.others();
        assert_eq!(others.len(), 1);
        assert_eq!((others[0].0, others[0].1.name.as_str(), others[0].1.dragging), (1, "Cody", Some((3, 12.0))));
        assert_eq!(others[0].1.selected, [ClipId(1)]);
        assert!(carter.timeline().clips().is_empty());
        assert!(cody.others().is_empty(), "we don't list ourselves");
    }

    #[test]
    fn a_newcomer_catches_up_from_a_version_exchange() {
        let (mut old, mut new) = (Session::new(1, "Old"), Session::new(2, "New"));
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
    fn frames_that_are_not_frames_are_dropped() {
        assert_eq!(Frame::decode(&[]), None);
        assert_eq!(Frame::decode(&[99, 1, 2]), None);
        assert_eq!(Frame::decode(&[4, b'{']), None); // a broken action
    }
}
