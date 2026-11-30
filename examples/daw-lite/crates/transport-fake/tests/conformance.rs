//! The transport contract's promises, kept by a transport with no audio
//! thread: an action applies at once, so letting time pass is only moving
//! the clock.

use transport::{Micros, TransportState};
use transport_fake::InstantTransport;

struct Fake(InstantTransport);

impl transport_conformance::Rig for Fake {
    type Transport = InstantTransport;

    fn transport(&self) -> &InstantTransport {
        &self.0
    }

    fn advance(&mut self, micros: Micros) {
        self.0.advance(micros);
    }
}

transport_conformance::suite!(|initial: TransportState| Fake(InstantTransport::new(initial)));
