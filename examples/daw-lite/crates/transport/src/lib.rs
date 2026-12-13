//! The transport contract. Everything here is a value or a pure function, so
//! the engine, the UI, every output and every test share one set of rules.
//!
//! - [`TransportState`]: where playback is, as a **function of time**.
//! - [`TransportAction`]: everything anyone can do to the transport.
//! - [`TransportState::apply`]: what each action does, and when it's refused.
//! - [`Transport`]: the service. What everything outside the engine holds.
#![no_std]
#![forbid(unsafe_code)]

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Microseconds on the engine's clock.
pub type Micros = u64;

/// The transport, as everything outside the engine sees it: the server, an
/// output, a test. Code that holds a [`TransportRef`] never rebuilds when the
/// engine changes, and a test hands it a `FakeTransport`.
// conformance:none. One implementation (the engine), whose own tests hold the
// transport's rules; the fake the macro makes has no behaviour to check.
#[architect::service(fake)]
pub trait Transport {
    /// Run an action. **Every** front end comes through here: the UI, the
    /// CLI, MCP, a control surface. `Ok` means it will be applied; `Err` is
    /// why it was refused.
    #[traced(name = "action", record(action))]
    fn execute(&self, action: TransportAction) -> Result<(), TransportError>;

    /// The latest state.
    #[traced(skip)]
    fn state(&self) -> TransportState;

    /// The engine's clock: the time of the block being processed.
    #[traced(skip)]
    fn now(&self) -> Micros;

    /// The state now, then again each time it changes. Nobody polls.
    fn states(&self) -> architect::Subscription<TransportState>;
}

pub const MIN_BPM: f64 = 20.0;
pub const MAX_BPM: f64 = 400.0;

/// The transport, as a model anyone can evaluate at any moment.
///
/// It changes only when something happens (play, stop, seek, a tempo
/// change). Between changes, [`position_at`](Self::position_at) gives the
/// exact position for any time, so nobody streams or polls the playhead.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TransportState {
    pub playing: bool,
    /// Where playback was, in beats…
    pub anchor_beats: f64,
    /// …at this moment on the engine's clock.
    pub anchor_micros: Micros,
    pub bpm: f64,
    pub length_beats: f64,
}

impl TransportState {
    /// Stopped at the start.
    pub const fn new(bpm: f64, length_beats: f64) -> Self {
        Self { playing: false, anchor_beats: 0.0, anchor_micros: 0, bpm, length_beats }
    }

    /// The position in beats at `now`. Stops at the end of the song.
    pub fn position_at(&self, now: Micros) -> f64 {
        if !self.playing {
            return self.anchor_beats;
        }
        let minutes = now.saturating_sub(self.anchor_micros) as f64 / 60_000_000.0;
        (self.anchor_beats + minutes * self.bpm).min(self.length_beats)
    }

    /// Whether playback has run into the end of the song by `now`.
    pub fn ended_at(&self, now: Micros) -> bool {
        self.playing && self.position_at(now) >= self.length_beats
    }

    /// The state after `action` at `now`, or why the action is refused.
    ///
    /// This is the one rule for every action. The engine calls it to apply
    /// an action, and the UI calls it to know whether a button is enabled.
    pub fn apply(&self, action: TransportAction, now: Micros) -> Result<Self, TransportError> {
        let here = self.position_at(now);
        let at = |playing, beats, bpm| Self { playing, anchor_beats: beats, anchor_micros: now, bpm, ..*self };
        match action {
            TransportAction::Play if self.playing => Err(TransportError::AlreadyPlaying),
            // Play at the end starts over.
            TransportAction::Play => Ok(at(true, if here >= self.length_beats { 0.0 } else { here }, self.bpm)),
            TransportAction::Stop if !self.playing => Err(TransportError::NotPlaying),
            TransportAction::Stop => Ok(at(false, here, self.bpm)),
            TransportAction::Seek { beats } if !(0.0..=self.length_beats).contains(&beats) => {
                Err(TransportError::OutOfRange { beats, length: self.length_beats })
            }
            TransportAction::Seek { beats } => Ok(at(self.playing, beats, self.bpm)),
            TransportAction::SetTempo { bpm } if !(MIN_BPM..=MAX_BPM).contains(&bpm) => {
                Err(TransportError::TempoOutOfRange { bpm })
            }
            TransportAction::SetTempo { bpm } => Ok(at(self.playing, here, bpm)),
        }
    }
}

/// Everything anyone can do to the transport: the UI, the CLI, an agent
/// over MCP, a control surface. As JSON an action is
/// `{"action": "seek", "beats": 8}`; the doc comments below are the
/// descriptions those front ends show.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum TransportAction {
    /// Start playback from the current position.
    Play,
    /// Stop playback and stay at the current position.
    Stop,
    /// Jump to a position, in beats from the start of the song.
    Seek { beats: f64 },
    /// Set the tempo, in beats per minute (20 to 400).
    SetTempo { bpm: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error, Serialize, Deserialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum TransportError {
    #[error("already playing")]
    AlreadyPlaying,
    #[error("not playing")]
    NotPlaying,
    #[error("beat {beats} is outside the song (0 to {length})")]
    OutOfRange { beats: f64, length: f64 },
    #[error("{bpm} bpm is outside {MIN_BPM} to {MAX_BPM} bpm")]
    TempoOutOfRange { bpm: f64 },
    #[error("the engine is busy, try again")]
    Busy,
}

/// What the transport did during one audio block. Processors that follow
/// the transport (a MIDI clock, a metronome) work from this.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub frames: u32,
    pub playing: bool,
    /// The position at the block's first frame…
    pub start_beats: f64,
    /// …and just after its last.
    pub end_beats: f64,
}

/// What a remote mirror needs: the model, and the engine's clock when it was
/// sent, to line the two clocks up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Update {
    pub state: TransportState,
    pub now: Micros,
}

/// The JSON Schema of [`TransportAction`]: every action, its fields and its
/// description. The CLI's listing and the MCP tool list are built from it,
/// so they can't fall out of step with the enum.
pub fn action_schema() -> schemars::Schema {
    schemars::schema_for!(TransportAction)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::ToString;

    const SONG: TransportState = TransportState::new(120.0, 16.0);
    const SECOND: Micros = 1_000_000;

    #[test]
    fn position_is_a_function_of_time() {
        let playing = SONG.apply(TransportAction::Play, 0).unwrap();
        assert_eq!(playing.position_at(0), 0.0);
        assert_eq!(playing.position_at(SECOND), 2.0); // 120 bpm
        assert_eq!(playing.position_at(SECOND / 2), 1.0);
        assert_eq!(playing.position_at(60 * SECOND), 16.0, "stops at the end");
        assert!(playing.ended_at(8 * SECOND) && !playing.ended_at(7 * SECOND));
    }

    #[test]
    fn a_tempo_change_keeps_the_position() {
        let playing = SONG.apply(TransportAction::Play, 0).unwrap();
        let faster = playing.apply(TransportAction::SetTempo { bpm: 240.0 }, SECOND).unwrap();
        assert_eq!(faster.position_at(SECOND), 2.0);
        assert_eq!(faster.position_at(2 * SECOND), 6.0);
    }

    #[test]
    fn stop_and_seek() {
        let playing = SONG.apply(TransportAction::Play, 0).unwrap();
        let stopped = playing.apply(TransportAction::Stop, SECOND).unwrap();
        assert_eq!(stopped.position_at(10 * SECOND), 2.0, "a stopped transport stays put");
        let moved = stopped.apply(TransportAction::Seek { beats: 8.0 }, 0).unwrap();
        assert_eq!(moved.position_at(0), 8.0);
    }

    #[test]
    fn actions_are_refused_with_a_reason() {
        let playing = SONG.apply(TransportAction::Play, 0).unwrap();
        assert_eq!(playing.apply(TransportAction::Play, 0), Err(TransportError::AlreadyPlaying));
        assert_eq!(SONG.apply(TransportAction::Stop, 0), Err(TransportError::NotPlaying));
        assert_eq!(
            SONG.apply(TransportAction::Seek { beats: 99.0 }, 0),
            Err(TransportError::OutOfRange { beats: 99.0, length: 16.0 })
        );
        assert!(SONG.apply(TransportAction::Seek { beats: f64::NAN }, 0).is_err());
        assert_eq!(SONG.apply(TransportAction::SetTempo { bpm: 5.0 }, 0), Err(TransportError::TempoOutOfRange { bpm: 5.0 }));
        assert_eq!(TransportError::NotPlaying.to_string(), "not playing");
    }

    #[test]
    fn play_at_the_end_starts_over() {
        let at_end = SONG.apply(TransportAction::Seek { beats: 16.0 }, 0).unwrap();
        assert_eq!(at_end.apply(TransportAction::Play, 0).unwrap().position_at(0), 0.0);
    }

    #[test]
    fn actions_are_plain_json() {
        let seek: TransportAction = serde_json::from_str(r#"{"action":"seek","beats":8}"#).unwrap();
        assert_eq!(seek, TransportAction::Seek { beats: 8.0 });
        assert_eq!(serde_json::to_string(&TransportAction::Play).unwrap(), r#"{"action":"play"}"#);
        assert!(serde_json::from_str::<TransportAction>(r#"{"action":"explode"}"#).is_err());
    }

    #[test]
    fn the_schema_lists_every_action_with_its_description() {
        let schema = serde_json::to_string(&action_schema()).unwrap();
        for (name, about) in [("play", "Start playback"), ("stop", "Stop playback"), ("seek", "Jump to a position"), ("set_tempo", "Set the tempo")] {
            assert!(schema.contains(name) && schema.contains(about), "{name} is missing from {schema}");
        }
    }
}
