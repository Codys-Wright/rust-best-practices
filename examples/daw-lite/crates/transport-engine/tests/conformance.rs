//! The transport contract's promises, kept by the real-time pair.
//!
//! The pair applies an action on the audio thread at the next block, and a
//! thread of its own tells subscribers. The rig hides both: it runs blocks
//! by hand until enough time has passed, then waits until subscribers have
//! the state the processor set (`wait_for_state`, generated with the pair).
//! Nothing sleeps; the wait ends the moment the state is published.

use std::time::Duration;

use transport::{Micros, TransportState};
use transport_engine::{TransportController, TransportProcessor, transport};

const RATE: u32 = 48_000;
const BLOCK: u32 = 480; // 10 ms

struct Engine {
    controller: TransportController,
    processor: TransportProcessor,
}

impl Engine {
    fn new(initial: TransportState) -> Self {
        let (controller, processor) = transport(initial, RATE);
        Self { controller, processor }
    }
}

impl transport_conformance::Rig for Engine {
    type Transport = TransportController;

    fn transport(&self) -> &TransportController {
        &self.controller
    }

    fn advance(&mut self, micros: Micros) {
        // The audio thread's part: at least one block, so what's queued is applied.
        let until = self.controller.now() + micros;
        loop {
            self.processor.process(BLOCK);
            if self.controller.now() >= until {
                break;
            }
        }
        // The state pump's part: wait until subscribers have what the processor set.
        let published = self.controller.wait_for_state(self.processor.state(), Duration::from_secs(2));
        assert!(published, "the state pump publishes within two seconds");
    }
}

transport_conformance::suite!(Engine::new);
