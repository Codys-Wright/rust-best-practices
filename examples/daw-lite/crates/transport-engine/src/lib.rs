//! The transport as a Controller/Processor pair.
//!
//! - [`TransportProcessor`] is owned by the audio thread. Each block it
//!   applies the actions waiting for it and reports what the transport did.
//!   It never allocates, locks or blocks.
//! - [`TransportController`] is the handle everything else holds. It runs
//!   actions, and hands out the state as a `watch` channel: subscribers are
//!   woken when the state changes, and nobody polls. It implements the
//!   [`transport::Transport`] service.
//!
//! The struct below says how each thing crosses, and `#[architect::processor]`
//! writes the wiring:
//!
//! - **Actions are commands**: each must happen once, in order. A queue.
//! - **The state is a value**: only the latest matters. A slot that's
//!   overwritten, so a change can never be lost to a full queue, and one
//!   small thread that wakes subscribers.
//! - **The clock is a measurement**: one number, read by anyone.

use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use transport::{Block, Micros, TransportAction, TransportError, TransportState};

/// The transport: where playback is, and what moves it.
#[architect::processor(name = "transport")]
pub struct Transport {
    /// Everything anyone can do to the transport. Private, so `execute` is
    /// the one way in.
    #[command(capacity = 64)]
    actions: TransportAction,
    /// Where playback is, as a model anyone can evaluate at any moment.
    #[state]
    pub state: TransportState,
    /// The engine's clock: the time of the block being processed.
    #[measure]
    pub now: Micros,
    /// What the state will be once everything already sent has been
    /// applied. An action is checked against this, not against the state
    /// subscribers last saw: two Plays sent within one block must not both pass.
    #[control]
    #[init(state)]
    expected: TransportState,
    /// Frames processed so far.
    #[init(0)]
    frames: u64,
    sample_rate: u32,
}

/// Make the pair. The processor goes to the audio thread; clone the
/// controller wherever it's needed.
pub fn transport(initial: TransportState, sample_rate: u32) -> (TransportController, TransportProcessor) {
    Transport::pair(initial, sample_rate)
}

fn micros(frames: u64, sample_rate: u32) -> Micros {
    frames * 1_000_000 / u64::from(sample_rate)
}

// ── the real-time half ───────────────────────────────────────────────────

impl TransportProcessor {
    /// Advance by one block of `frames` frames. Real-time safe.
    pub fn process(&mut self, frames: u32) -> Block {
        let (start, end) = (micros(self.frames, self.sample_rate), micros(self.frames + u64::from(frames), self.sample_rate));
        let mut state = self.state.get();

        // Actions take effect on a block boundary.
        while let Some(action) = self.actions.pop() {
            if let Ok(next) = state.apply(action, start) {
                state = next;
            }
        }
        // Reaching the end of the song stops the transport.
        if state.ended_at(start) {
            state = state.apply(TransportAction::Stop, start).unwrap_or(state);
        }
        self.state.set(state); // tells subscribers, and only if it changed

        self.frames += u64::from(frames);
        self.now.set(end);
        Block { frames, playing: state.playing, start_beats: state.position_at(start), end_beats: state.position_at(end) }
    }

    /// The state as of the last block. The controller's `state()` reaches
    /// it once the state pump has run, so a test that drives the pair by
    /// hand can wait for exactly this.
    pub fn state(&self) -> TransportState {
        self.state.get()
    }
}

// ── the control half ─────────────────────────────────────────────────────

impl TransportController {
    /// Run an action. **Every** front end comes through here: the UI, the
    /// CLI, MCP, a control surface. The action is checked with the same
    /// rule the processor applies, then queued for the next block. `Ok`
    /// means the processor will apply it.
    ///
    /// The span round each action comes from `architect::Traced`, where the
    /// app is built.
    pub fn execute(&self, action: TransportAction) -> Result<(), TransportError> {
        let now = self.now();
        let mut expected = self.expected.lock(); // held across the check and the send
        // The same two steps the processor takes, with the same rules.
        let mut state = *expected;
        if state.ended_at(now) {
            state = state.apply(TransportAction::Stop, now).unwrap_or(state);
        }
        let next = state.apply(action, now)?;
        self.send_actions(action).map_err(|_full| TransportError::Busy)?;
        *expected = next;
        Ok(())
    }

    /// The state as a channel: `changed().await` wakes when it changes.
    pub fn subscribe(&self) -> watch::Receiver<TransportState> {
        self.subscribe_state()
    }
}

impl transport::Transport for TransportController {
    fn execute(&self, action: TransportAction) -> Result<(), TransportError> {
        TransportController::execute(self, action)
    }

    fn state(&self) -> TransportState {
        TransportController::state(self)
    }

    fn now(&self) -> Micros {
        TransportController::now(self)
    }

    fn states(&self) -> architect::Subscription<TransportState> {
        Box::pin(WatchStream::new(self.subscribe_state()))
    }
}
