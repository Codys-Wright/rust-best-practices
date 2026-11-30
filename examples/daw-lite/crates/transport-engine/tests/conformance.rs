//! The transport contract's promises, kept by the real-time pair.
//!
//! The pair applies an action on the audio thread at the next block, and a
//! thread of its own tells subscribers. The rig hides both: it runs blocks
//! by hand until enough time has passed, then waits on the channel
//! subscribers use until it carries the state the processor set. Nothing
//! sleeps; the wait ends the moment the state is published.

use std::time::Duration;

use tokio::runtime::Runtime;
use transport::{Micros, TransportState};
use transport_engine::{TransportController, TransportProcessor, transport};

const RATE: u32 = 48_000;
const BLOCK: u32 = 480; // 10 ms

struct Engine {
    controller: TransportController,
    processor: TransportProcessor,
    /// Only to wait on the state channel.
    runtime: Runtime,
}

impl Engine {
    fn new(initial: TransportState) -> Self {
        let (controller, processor) = transport(initial, RATE);
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().expect("a runtime on this thread");
        Self { controller, processor, runtime }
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
        let (set, mut published) = (self.processor.state(), self.controller.subscribe());
        self.runtime.block_on(async {
            while *published.borrow_and_update() != set {
                let changed = tokio::time::timeout(Duration::from_secs(2), published.changed()).await;
                changed.expect("the state pump publishes within two seconds").expect("the state pump is running");
            }
        });
    }
}

transport_conformance::suite!(Engine::new);
