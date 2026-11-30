//! The engine as the session's always-on participant. It keeps a copy of
//! the timeline (so there's always someone to catch up from), passes frames
//! between everyone connected, and is where a frame becomes a call on a
//! service.
//!
//! It holds services by their handles, so it knows nothing about audio
//! threads, and its tests run against fakes with no engine and no network.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, atomic::{AtomicU64, Ordering}};

use playback::{Playback, PlaybackRef};
use session::{Frame, Session};
use telemetry::metric;
use tokio::sync::broadcast;
use transport::{Transport, TransportRef, Update};

/// What the hub needs. Where the app is built, these are the engine's;
/// in a test, fakes.
#[derive(Clone, architect::Deps)]
pub struct HubDeps {
    pub transport: TransportRef,
    /// Whatever plays the timeline: told whenever the document changes.
    pub playback: PlaybackRef,
}

#[derive(Clone)]
pub struct Hub {
    pub deps: HubDeps,
    session: Arc<Mutex<Session>>,
    /// Frames to pass on, with the connection they came from.
    relay: broadcast::Sender<(u64, Vec<u8>)>,
    connections: Arc<AtomicU64>,
}

impl Hub {
    pub fn new(deps: HubDeps) -> Self {
        Self { deps, session: Arc::new(Mutex::new(session_assembly::session(1))), relay: broadcast::channel(1024).0, connections: Arc::default() }
    }

    /// The engine's copy of the session. If a thread panicked while holding
    /// it, the copy is still the best there is: carry on with it.
    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A number for a new connection, different from every other.
    pub fn next_connection(&self) -> u64 {
        self.connections.fetch_add(1, Ordering::Relaxed)
    }

    /// Every frame passed on from now, with the connection it came from.
    pub fn relayed(&self) -> broadcast::Receiver<(u64, Vec<u8>)> {
        self.relay.subscribe()
    }

    /// Pass a frame on to everyone else.
    fn pass_on(&self, from: u64, bytes: &[u8]) {
        // An error only means nobody else is connected right now.
        let _ = self.relay.send((from, bytes.to_vec()));
    }

    /// Everything the engine has, for someone who has nothing.
    pub fn snapshot(&self) -> Frame {
        self.session().snapshot()
    }

    /// "Here is what I have", to send now and then.
    pub fn version(&self) -> Frame {
        self.session().version()
    }

    /// The transport as it is now.
    pub fn transport_frame(&self) -> Frame {
        Frame::Transport(Update { state: self.deps.transport.state(), now: self.deps.transport.now() })
    }

    /// Take in one frame from a participant. Returns what to send back to
    /// whoever sent it. Browsers and gossip peers both come through here.
    ///
    /// Presence arrives thirty times a second per person, so this span is
    /// at debug level: counted always, printed and exported only on request.
    #[tracing::instrument(name = "frame", level = "debug", skip_all, fields(from, bytes = bytes.len()))]
    pub fn take_in(&self, from: u64, bytes: &[u8]) -> Vec<Frame> {
        match Frame::decode(bytes) {
            // Transport actions go through the same `execute` as every other
            // front end. The service's own span records the action and the error.
            Some(Frame::Action(action)) => match self.deps.transport.execute(action) {
                Ok(()) => Vec::new(),
                Err(refused) => {
                    tracing::warn!({ metric::ACTIONS_REFUSED } = 1_u64, reason = %refused, "refused");
                    vec![Frame::Refused(refused)]
                }
            },
            // Document changes: keep a copy, have the audio thread play the
            // result, and pass them on.
            Some(frame @ Frame::Doc(_)) => {
                let timeline = {
                    let mut session = self.session();
                    session.receive([frame]);
                    session.timeline()
                };
                self.deps.playback.follow(&timeline);
                tracing::info!(
                    { metric::DOCUMENT_CHANGES } = 1_u64,
                    { metric::DOCUMENT_CHANGE_BYTES } = bytes.len() as u64,
                    { metric::TIMELINE_CLIPS } = timeline.clips().len() as u64,
                    from,
                    "document changed"
                );
                self.pass_on(from, bytes);
                Vec::new()
            }
            // "Here is what I have": answer with what they lack, and the
            // transport as it is now, so a newcomer has everything at once.
            Some(frame @ Frame::Version(_)) => {
                let mut answer = self.session().receive([frame]);
                answer.push(self.transport_frame());
                answer
            }
            // A screen saying how it's performing: the engine reports it, so
            // a browser tab needs no telemetry code of its own. Histograms,
            // because several screens report and each one counts.
            Some(Frame::Perf(perf)) => {
                tracing::debug!(
                    platform = %perf.platform,
                    { metric::UI_FPS } = perf.fps(),
                    { metric::UI_FRAME_MS } = perf.frame_ms,
                    { metric::UI_FRAME_P99_MS } = perf.frame_p99_ms,
                    { metric::UI_FRAME_MAX_MS } = perf.frame_max_ms,
                    { metric::UI_FRAMES } = u64::from(perf.frames),
                    { metric::UI_LONG_FRAMES } = u64::from(perf.long_frames),
                    { metric::UI_RENDERS } = u64::from(perf.renders),
                    { metric::UI_MESSAGES_IN } = u64::from(perf.messages_in),
                    "screen report"
                );
                Vec::new()
            }
            // Presence is only passed on. The engine keeps none.
            Some(Frame::Presence(_)) => {
                tracing::trace!({ metric::PRESENCE_FRAMES } = 1_u64, "presence");
                self.pass_on(from, bytes);
                Vec::new()
            }
            // Only the engine sends these. One coming in is ignored.
            Some(Frame::Transport(_) | Frame::Refused(_)) => Vec::new(),
            // Bytes that aren't a frame are dropped.
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use playback::{FakePlayback, PlaybackCall};
    use session::{Perf, Presence};
    use timeline::{Clip, ClipId, Timeline, TimelineAction};
    use tokio::sync::broadcast::error::TryRecvError;
    use transport::{FakeTransport, TransportAction, TransportCall, TransportError, TransportState};
    use transport_fake::InstantTransport;

    use super::*;

    const SENDER: u64 = 7;

    /// A hub over fakes, the fakes themselves, and what the hub passes on.
    struct Rig {
        hub: Hub,
        transport: Arc<FakeTransport>,
        playback: Arc<FakePlayback>,
        relayed: broadcast::Receiver<(u64, Vec<u8>)>,
    }

    fn rig() -> Rig {
        let (transport, playback) = (Arc::new(FakeTransport::new()), Arc::new(FakePlayback::new()));
        transport.on_state(|| TransportState::new(120.0, 64.0)).on_now(|| 5_000);
        let hub = Hub::new(HubDeps::new(transport.clone(), playback.clone()));
        let relayed = hub.relayed();
        Rig { hub, transport, playback, relayed }
    }

    fn clip(id: u64) -> Clip {
        Clip { id: ClipId(id), track: 0, start_beats: 4.0, length_beats: 4.0 }
    }

    /// Someone else in the session adds a clip: the frame they'd send, and their timeline after.
    fn someone_adds(id: u64) -> (Vec<u8>, Timeline) {
        let mut someone = session_assembly::session(2);
        let frame = someone.execute(TimelineAction::AddClip { clip: clip(id) }).expect("a new clip on an empty timeline");
        (frame.encode(), someone.timeline())
    }

    #[test]
    fn an_action_is_executed() {
        let mut rig = rig();
        rig.transport.on_execute(|_| Ok(()));

        let answer = rig.hub.take_in(SENDER, &Frame::Action(TransportAction::Play).encode());

        assert_eq!(answer, []);
        assert_eq!(rig.transport.calls(), [TransportCall::Execute { action: TransportAction::Play }]);
        assert_eq!(rig.relayed.try_recv(), Err(TryRecvError::Empty), "an action is for the engine, not for the others");
    }

    #[test]
    fn a_refused_action_comes_back_as_the_error_itself() {
        let rig = rig();
        rig.transport.on_execute(|_| Err(TransportError::AlreadyPlaying));

        let answer = rig.hub.take_in(SENDER, &Frame::Action(TransportAction::Play).encode());

        assert_eq!(answer, [Frame::Refused(TransportError::AlreadyPlaying)]);
    }

    #[test]
    fn a_document_change_is_kept_played_and_passed_on() {
        let mut rig = rig();
        let (bytes, timeline) = someone_adds(1);

        let answer = rig.hub.take_in(SENDER, &bytes);

        assert_eq!(answer, []);
        assert_eq!(rig.playback.calls(), [PlaybackCall::Follow { timeline: timeline.clone() }], "the audio thread is told to play the result");
        assert_eq!(rig.relayed.try_recv(), Ok((SENDER, bytes)), "everyone else gets the same bytes, marked with who sent them");
        assert_eq!(rig.hub.session().timeline(), timeline, "and the engine keeps a copy");
    }

    #[test]
    fn a_version_gets_what_the_sender_lacks_and_the_transport() {
        let rig = rig();
        let (bytes, timeline) = someone_adds(1);
        rig.hub.take_in(SENDER, &bytes);

        // A newcomer with nothing says what they have.
        let mut newcomer = session_assembly::session(3);
        let answer = rig.hub.take_in(9, &newcomer.version().encode());

        let (transport, changes) = answer.split_last().expect("an answer");
        assert_eq!(*transport, Frame::Transport(Update { state: TransportState::new(120.0, 64.0), now: 5_000 }));
        newcomer.receive(changes.to_vec());
        assert_eq!(newcomer.timeline(), timeline, "the newcomer is now up to date");
    }

    #[test]
    fn a_newcomer_is_told_the_state_an_action_led_to() {
        // A transport that behaves, not one that answers what it's told:
        // what the newcomer hears must come from the Play, not from a script.
        let transport = Arc::new(InstantTransport::new(TransportState::new(120.0, 64.0)));
        let hub = Hub::new(HubDeps::new(transport.clone(), Arc::new(FakePlayback::new())));

        hub.take_in(SENDER, &Frame::Action(TransportAction::Play).encode());
        let answer = hub.take_in(9, &session_assembly::session(3).version().encode());

        assert_eq!(answer, [Frame::Transport(Update { state: transport.state(), now: transport.now() })]);
        assert!(transport.state().playing);
    }

    #[test]
    fn a_version_from_someone_up_to_date_gets_only_the_transport() {
        let rig = rig();
        let answer = rig.hub.take_in(9, &session_assembly::session(3).version().encode());
        assert!(matches!(answer.as_slice(), [Frame::Transport(_)]));
    }

    #[test]
    fn presence_is_passed_on_and_not_kept() {
        let mut rig = rig();
        let bytes = session_assembly::session(2).presence_frame(&Presence::new(2, "Sam")).encode();

        let answer = rig.hub.take_in(SENDER, &bytes);

        assert_eq!(answer, []);
        assert_eq!(rig.relayed.try_recv(), Ok((SENDER, bytes)));
        assert!(rig.hub.session().others().is_empty(), "the engine keeps nobody's presence");
        assert_eq!((rig.transport.calls(), rig.playback.calls()), (vec![], vec![]));
    }

    #[test]
    fn a_screen_report_gets_no_reply_and_goes_no_further() {
        let mut rig = rig();
        let perf = Perf { platform: "web".into(), seconds: 1.0, frames: 60, frame_ms: 16.7, frame_p99_ms: 17.0, frame_max_ms: 18.0, long_frames: 0, renders: 3, messages_in: 1 };

        let answer = rig.hub.take_in(SENDER, &Frame::Perf(perf).encode());

        assert_eq!(answer, []);
        assert_eq!(rig.relayed.try_recv(), Err(TryRecvError::Empty));
    }

    #[test]
    fn frames_only_the_engine_sends_are_ignored() {
        let mut rig = rig();
        let update = Update { state: TransportState::new(90.0, 8.0), now: 1 };
        for frame in [Frame::Transport(update), Frame::Refused(TransportError::Busy)] {
            assert_eq!(rig.hub.take_in(SENDER, &frame.encode()), []);
        }
        assert_eq!(rig.relayed.try_recv(), Err(TryRecvError::Empty));
        assert_eq!((rig.transport.calls(), rig.playback.calls()), (vec![], vec![]));
    }

    #[test]
    fn bytes_that_are_not_a_frame_are_dropped() {
        let mut rig = rig();
        for bytes in [&b""[..], &b"\xff\xfe not a frame"[..], &[0u8; 64][..]] {
            assert_eq!(rig.hub.take_in(SENDER, bytes), []);
        }
        assert_eq!(rig.relayed.try_recv(), Err(TryRecvError::Empty));
        assert_eq!((rig.transport.calls(), rig.playback.calls()), (vec![], vec![]));
    }

    #[test]
    fn each_connection_gets_its_own_number() {
        let rig = rig();
        assert_ne!(rig.hub.next_connection(), rig.hub.clone().next_connection());
    }
}
