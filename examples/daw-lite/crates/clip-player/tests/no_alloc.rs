//! `process()` never allocates or frees, even while another thread keeps
//! publishing new schedules of different sizes. Counted on the thread that
//! runs it.

use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell, sync::atomic::{AtomicBool, Ordering}};

use clip_player::clip_player;
use midi::{MidiEvent, MidiOut};
use timeline::{Clip, ClipId, Timeline};
use transport::Block;

thread_local! { static ALLOCATOR_CALLS: Cell<usize> = const { Cell::new(0) }; }

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATOR_CALLS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let _ = ALLOCATOR_CALLS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

struct Count(u64);
impl MidiOut for Count {
    fn send(&mut self, _: MidiEvent) {
        self.0 += 1;
    }
}

#[test]
fn processing_never_touches_the_allocator() {
    let (controller, mut processor) = clip_player();
    static DONE: AtomicBool = AtomicBool::new(false);

    // The document changing, as fast as it can: timelines of 0 to 199 clips.
    let editor = std::thread::spawn(move || {
        let mut size = 0u64;
        while !DONE.load(Ordering::Relaxed) {
            size = (size + 37) % 200;
            let clips = (0..size).map(|n| Clip { id: ClipId(n), track: (n % 4) as u32, start_beats: (n % 60) as f64, length_beats: 2.0 });
            controller.follow(&Timeline::from_clips(clips));
        }
    });

    let mut out = Count(0);
    let block_beats = 256.0 / 48_000.0 * 2.0;
    let before = ALLOCATOR_CALLS.with(Cell::get);
    for n in 0..20_000u64 {
        let start = (n as f64 * block_beats) % 64.0;
        processor.process(&Block { frames: 256, playing: true, start_beats: start, end_beats: start + block_beats }, &mut out);
    }
    let calls = ALLOCATOR_CALLS.with(Cell::get) - before;

    DONE.store(true, Ordering::Relaxed);
    editor.join().unwrap();
    assert_eq!(calls, 0, "the audio thread allocated or freed");
    assert!(out.0 > 100, "and it really was playing: {} messages", out.0);
}
