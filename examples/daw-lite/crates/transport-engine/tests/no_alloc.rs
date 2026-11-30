//! `process()` never allocates: counted on the thread that runs it.

use transport::{TransportAction::*, TransportState};
use transport_engine::transport;

architect::rt::count_allocations!();

#[test]
fn processing_allocates_nothing() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 4.0), 48_000);
    controller.execute(Play).unwrap();
    controller.execute(SetTempo { bpm: 90.0 }).unwrap();

    let beats = architect::rt::assert_no_alloc(|| {
        let mut beats = 0.0;
        for n in 0..2_000 {
            if n == 500 {
                // Not counted against the audio thread in real use, but it
                // doesn't allocate either.
                controller.execute(Seek { beats: 1.0 }).unwrap();
            }
            beats = processor.process(256).end_beats;
        }
        beats
    });
    assert_eq!(beats, 4.0, "it played to the end and stopped");
}
