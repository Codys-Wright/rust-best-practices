//! The transport as a Controller/Processor pair.
//!
//! - [`TransportProcessor`] is owned by the audio thread. Each block it
//!   applies the actions waiting for it and reports what the transport did.
//!   It never allocates, locks or blocks.
//! - [`TransportController`] is the handle everything else holds. It runs
//!   actions, and hands out the state as a `watch` channel: subscribers are
//!   woken when the state changes, and nobody polls.
//!
//! Between them, each thing crosses the way its kind needs:
//!
//! - **Actions are commands**: each must happen once, in order. They go in
//!   through a lock-free queue.
//! - **The state is a value**: only the latest matters. It comes out through
//!   a triple buffer, so a change can never be lost to a full queue.
//!
//! One small thread (the pump) moves the latest state into the `watch`
//! channel. It sleeps until the processor wakes it.

use std::{
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
    thread::{self, Thread},
    time::Duration,
};

use rtrb::{Consumer, Producer, RingBuffer};
use tokio::sync::watch;
use triple_buffer::{Input, triple_buffer};
use transport::{Block, Micros, TransportAction, TransportError, TransportState};

/// Make the pair. The processor goes to the audio thread; clone the
/// controller wherever it's needed.
pub fn transport(initial: TransportState, sample_rate: u32) -> (TransportController, TransportProcessor) {
    let (actions_in, actions) = RingBuffer::new(64);
    let (latest, mut latest_out) = triple_buffer(&initial);
    let (state_in, state) = watch::channel(initial);
    let frames = Arc::new(AtomicU64::new(0));

    let pump = thread::Builder::new()
        .name("transport-pump".into())
        .spawn(move || {
            // Until nobody holds a controller or a subscription any more.
            while !state_in.is_closed() {
                if latest_out.updated() {
                    state_in.send_replace(*latest_out.read());
                }
                // Sleeps until the processor unparks it (the timeout only
                // notices that everyone has gone away).
                thread::park_timeout(Duration::from_millis(250));
            }
        })
        .expect("start the transport pump")
        .thread()
        .clone();

    let sending = Sending { actions: actions_in, expected: initial };
    let controller = TransportController { sending: Arc::new(Mutex::new(sending)), state, frames: frames.clone(), sample_rate };
    let processor = TransportProcessor { state: initial, actions, latest, pump, frames, sample_rate };
    (controller, processor)
}

fn micros(frames: u64, sample_rate: u32) -> Micros {
    frames * 1_000_000 / u64::from(sample_rate)
}

// ── the real-time half ───────────────────────────────────────────────────

pub struct TransportProcessor {
    state: TransportState,
    actions: Consumer<TransportAction>,
    latest: Input<TransportState>,
    pump: Thread,
    frames: Arc<AtomicU64>,
    sample_rate: u32,
}

impl TransportProcessor {
    /// Advance by one block of `frames` frames. Real-time safe.
    pub fn process(&mut self, frames: u32) -> Block {
        let done = self.frames.load(Ordering::Relaxed);
        let (start, end) = (micros(done, self.sample_rate), micros(done + u64::from(frames), self.sample_rate));
        let before = self.state;

        // Actions take effect on a block boundary.
        while let Ok(action) = self.actions.pop() {
            if let Ok(next) = self.state.apply(action, start) {
                self.state = next;
            }
        }
        // Reaching the end of the song stops the transport.
        if self.state.ended_at(start) {
            self.state = self.state.apply(TransportAction::Stop, start).unwrap_or(self.state);
        }
        if self.state != before {
            self.latest.write(self.state); // a swap: it can't be full, and it can't block
            self.pump.unpark(); // one wake-up, only when something changed
        }

        self.frames.store(done + u64::from(frames), Ordering::Relaxed);
        Block { frames, playing: self.state.playing, start_beats: self.state.position_at(start), end_beats: self.state.position_at(end) }
    }
}

// ── the control half ─────────────────────────────────────────────────────

/// The way in, and what the state will be once everything already sent has
/// been applied. An action is checked against that, not against the state
/// subscribers last saw: two Plays sent within one block must not both pass.
struct Sending {
    actions: Producer<TransportAction>,
    expected: TransportState,
}

#[derive(Clone)]
pub struct TransportController {
    sending: Arc<Mutex<Sending>>,
    state: watch::Receiver<TransportState>,
    frames: Arc<AtomicU64>,
    sample_rate: u32,
}

impl TransportController {
    /// Run an action. **Every** front end comes through here: the UI, the
    /// CLI, MCP, a control surface. The action is checked with the same
    /// rule the processor applies, traced, then queued for the next block.
    /// `Ok` means the processor will apply it.
    #[tracing::instrument(name = "action", skip(self), err)]
    pub fn execute(&self, action: TransportAction) -> Result<(), TransportError> {
        let now = self.now();
        let mut sending = self.sending.lock().expect("sending lock");
        // The same two steps the processor takes, with the same rules.
        let mut expected = sending.expected;
        if expected.ended_at(now) {
            expected = expected.apply(TransportAction::Stop, now).unwrap_or(expected);
        }
        let next = expected.apply(action, now)?;
        sending.actions.push(action).map_err(|_| TransportError::Busy)?;
        sending.expected = next;
        Ok(())
    }

    /// The latest state.
    pub fn state(&self) -> TransportState {
        *self.state.borrow()
    }

    /// The state as a channel: `changed().await` wakes when it changes.
    pub fn subscribe(&self) -> watch::Receiver<TransportState> {
        self.state.clone()
    }

    /// The engine's clock: the time of the block being processed.
    pub fn now(&self) -> Micros {
        micros(self.frames.load(Ordering::Relaxed), self.sample_rate)
    }
}
