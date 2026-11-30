//! `process()` never allocates: counted on the thread that runs it.

use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};

use transport::{TransportAction::*, TransportState};
use transport_engine::transport;

thread_local! { static ALLOCATIONS: Cell<usize> = const { Cell::new(0) }; }

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn processing_allocates_nothing() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 4.0), 48_000);
    controller.execute(Play).unwrap();
    controller.execute(SetTempo { bpm: 90.0 }).unwrap();

    let before = ALLOCATIONS.with(Cell::get);
    let mut beats = 0.0;
    for n in 0..2_000 {
        if n == 500 {
            // Not counted against the audio thread in real use, but it
            // doesn't allocate either.
            controller.execute(Seek { beats: 1.0 }).unwrap();
        }
        beats = processor.process(256).end_beats;
    }
    assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
    assert_eq!(beats, 4.0, "it played to the end and stopped");
}
