//! A transport for tests that behaves like the engine's.
//!
//! The generated `transport::FakeTransport` answers what a test tells it
//! to. This one has behaviour: an action is checked with the contract's
//! rule and applied the moment it's accepted, and its clock moves only
//! when the test calls [`InstantTransport::advance`]. There's no audio
//! thread, so nothing waits.
//!
//! It runs the same promises as the engine (`transport-conformance`), so a
//! test that hands it to code holding a `TransportRef` is testing
//! something true.

use std::sync::{Mutex, PoisonError};

use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use transport::{Micros, Transport, TransportAction, TransportError, TransportState};

pub struct InstantTransport {
    /// The clock, in microseconds. Locked across a check and its change, so
    /// two actions can't both be checked against the same state.
    now: Mutex<Micros>,
    state: watch::Sender<TransportState>,
}

impl InstantTransport {
    /// A transport in `initial`, at time zero.
    pub fn new(initial: TransportState) -> Self {
        Self { now: Mutex::new(0), state: watch::Sender::new(initial) }
    }

    /// Move the clock forward. Playing into the end of the song stops the
    /// transport there, as the engine does.
    pub fn advance(&self, micros: Micros) {
        let mut now = self.clock();
        *now += micros;
        let state = self.state();
        if state.ended_at(*now) {
            self.publish(state.apply(TransportAction::Stop, *now).unwrap_or(state));
        }
    }

    /// The clock. Nothing that holds it can panic, so a poisoned lock still
    /// holds a good time.
    fn clock(&self) -> std::sync::MutexGuard<'_, Micros> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Set the state, and tell subscribers only if it changed.
    fn publish(&self, next: TransportState) {
        self.state.send_if_modified(|state| {
            let changed = *state != next;
            *state = next;
            changed
        });
    }
}

impl Transport for InstantTransport {
    fn execute(&self, action: TransportAction) -> Result<(), TransportError> {
        let now = self.clock();
        let next = self.state().apply(action, *now)?;
        self.publish(next);
        Ok(())
    }

    fn state(&self) -> TransportState {
        *self.state.borrow()
    }

    fn now(&self) -> Micros {
        *self.clock()
    }

    fn states(&self) -> architect::Subscription<TransportState> {
        Box::pin(WatchStream::new(self.state.subscribe()))
    }
}
