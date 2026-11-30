//! The transport contract's promises, as tests any [`Transport`] can run.
//!
//! A transport is checked through a [`Rig`]: the transport, and a way to
//! let its time pass. That's where an implementation hides how it works. A
//! fake moves its clock. The real-time pair runs audio blocks by hand, then
//! waits until the state the audio thread set has reached subscribers. The
//! promises never sleep, and never know which they were given.
//!
//! An implementation runs them all with one line in a test file:
//!
//! ```ignore
//! transport_conformance::suite!(Engine::new); // Engine: a `Rig` made from a `TransportState`
//! ```
//!
//! That becomes one `#[test]` per promise, named after it.

use futures_util::{FutureExt, Stream, StreamExt};
use transport::{Micros, Transport, TransportAction::*, TransportError, TransportState};

/// One transport under test, and a way to let time pass.
pub trait Rig {
    type Transport: Transport;

    /// The transport under test.
    fn transport(&self) -> &Self::Transport;

    /// Let at least `micros` of the transport's clock pass, and return once
    /// everything it has accepted has taken effect and `state()` says so.
    /// `advance(0)` only does the second part. It must not sleep: a rig
    /// moves a clock, or runs the real-time side by hand.
    fn advance(&mut self, micros: Micros);
}

const SONG: TransportState = TransportState::new(120.0, 16.0);
const SECOND: Micros = 1_000_000;

/// The next state a subscription has ready, without waiting for one.
fn next_ready(states: &mut (impl Stream<Item = TransportState> + Unpin)) -> Option<TransportState> {
    states.next().now_or_never().map(|state| state.expect("a subscription lasts as long as the transport"))
}

/// The last of the states a subscription has ready.
fn latest_ready(states: &mut (impl Stream<Item = TransportState> + Unpin)) -> Option<TransportState> {
    std::iter::from_fn(|| next_ready(states)).last()
}

/// Every action does what [`TransportState::apply`] says at the
/// transport's clock, and is refused when it says.
pub fn every_action_does_what_the_rule_says<R: Rig>(new: impl Fn(TransportState) -> R) {
    let mut rig = new(SONG);
    let script = [Play, Play, SetTempo { bpm: 240.0 }, Seek { beats: 8.0 }, Seek { beats: 99.0 }, SetTempo { bpm: 5.0 }, Stop, Stop, Seek { beats: 4.0 }, Play];
    for action in script {
        let transport = rig.transport();
        let expected = transport.state().apply(action, transport.now());
        assert_eq!(transport.execute(action), expected.map(|_| ()), "{action:?}");
        rig.advance(0);
        if let Ok(after) = expected {
            assert_eq!(rig.transport().state(), after, "the state after {action:?}");
        }
    }
}

/// Each action is checked against the ones accepted before it, even
/// before any time has passed: two Plays in a row can't both be accepted.
pub fn each_action_is_checked_against_the_ones_before<R: Rig>(new: impl Fn(TransportState) -> R) {
    let mut rig = new(SONG);
    let transport = rig.transport();
    assert_eq!(transport.execute(Play), Ok(()));
    assert_eq!(transport.execute(Play), Err(TransportError::AlreadyPlaying));
    assert_eq!(transport.execute(Stop), Ok(()), "a Stop right behind a Play");

    rig.advance(0);
    assert!(!rig.transport().state().playing, "play, then stop: both happened");
}

/// Time moves the position, not the state: the state changes only when
/// something happens, and the clock only goes forward.
pub fn time_moves_the_position_not_the_state<R: Rig>(new: impl Fn(TransportState) -> R) {
    let mut rig = new(SONG);
    rig.transport().execute(Play).expect("a stopped transport plays");
    rig.advance(0);
    let (state, then) = (rig.transport().state(), rig.transport().now());

    rig.advance(SECOND);

    let now = rig.transport().now();
    assert!(now >= then + SECOND, "the clock moved at least a second: from {then} to {now}");
    assert_eq!(rig.transport().state(), state, "time alone doesn't change the state");
    assert!(state.position_at(now) > state.position_at(then), "the position moved");
}

/// Playing into the end of the song stops it there, and Play then starts
/// over.
pub fn the_end_of_the_song_stops_it<R: Rig>(new: impl Fn(TransportState) -> R) {
    let mut rig = new(TransportState::new(120.0, 1.0)); // half a second long
    rig.transport().execute(Play).expect("a stopped transport plays");

    rig.advance(SECOND);

    let (state, now) = (rig.transport().state(), rig.transport().now());
    assert!(!state.playing, "stopped by the end of the song");
    assert_eq!(state.position_at(now), 1.0, "at the end");
    rig.transport().execute(Play).expect("a transport stopped at the end plays");
    rig.advance(0);
    assert_eq!(rig.transport().state().anchor_beats, 0.0, "from the start");
}

/// A subscriber gets the state at once, then the changes, and always ends
/// on the latest. Nothing arrives while nothing changes.
pub fn subscribers_hear_every_change<R: Rig>(new: impl Fn(TransportState) -> R) {
    let mut rig = new(SONG);
    let mut states = rig.transport().states();
    assert_eq!(next_ready(&mut states), Some(SONG), "the state at once, on subscribing");
    assert_eq!(next_ready(&mut states), None, "then nothing until something changes");

    rig.transport().execute(Play).expect("a stopped transport plays");
    rig.advance(0);
    assert_eq!(latest_ready(&mut states), Some(rig.transport().state()), "the change arrived");
    rig.advance(SECOND);
    assert_eq!(next_ready(&mut states), None, "time passing isn't a change");

    rig.transport().execute(Seek { beats: 8.0 }).expect("a seek inside the song");
    rig.transport().execute(Stop).expect("a playing transport stops");
    rig.advance(0);
    let latest = latest_ready(&mut states).expect("the changes arrived");
    assert_eq!(latest, rig.transport().state(), "subscribers end on the latest");
    assert!(!latest.playing && latest.anchor_beats == 8.0, "stopped where it was sought to: {latest:?}");
}

/// Every promise above as a `#[test]` of its own, in a module called
/// `conformance`. Give it a way to make a rig:
/// `Fn(TransportState) -> impl Rig`. One call per test file.
#[macro_export]
macro_rules! suite {
    ($new:expr) => {
        /// The transport contract's promises (`transport-conformance`), one test each.
        #[allow(unused_imports)]
        mod conformance {
            use super::*;

            #[test]
            fn every_action_does_what_the_rule_says() {
                $crate::every_action_does_what_the_rule_says($new);
            }

            #[test]
            fn each_action_is_checked_against_the_ones_before() {
                $crate::each_action_is_checked_against_the_ones_before($new);
            }

            #[test]
            fn time_moves_the_position_not_the_state() {
                $crate::time_moves_the_position_not_the_state($new);
            }

            #[test]
            fn the_end_of_the_song_stops_it() {
                $crate::the_end_of_the_song_stops_it($new);
            }

            #[test]
            fn subscribers_hear_every_change() {
                $crate::subscribers_hear_every_change($new);
            }
        }
    };
}
