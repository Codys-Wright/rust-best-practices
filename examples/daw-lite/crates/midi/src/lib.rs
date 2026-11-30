//! The MIDI output contract: a message placed on a frame of the block, and
//! the trait the audio thread sends it through.
#![no_std]
#![forbid(unsafe_code)]

/// One MIDI message (up to three bytes), and the frame of the block it
/// belongs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidiEvent {
    pub frame: u32,
    bytes: [u8; 3],
    len: u8,
}

impl MidiEvent {
    /// A one-byte real-time message: clock tick, start, continue, stop.
    pub const fn realtime(frame: u32, status: u8) -> Self {
        Self { frame, bytes: [status, 0, 0], len: 1 }
    }

    /// Note on, channel 1.
    pub const fn note_on(frame: u32, note: u8, velocity: u8) -> Self {
        Self { frame, bytes: [0x90, note & 0x7F, velocity & 0x7F], len: 3 }
    }

    /// Note off, channel 1.
    pub const fn note_off(frame: u32, note: u8) -> Self {
        Self { frame, bytes: [0x80, note & 0x7F, 0], len: 3 }
    }

    /// The bytes to put on the wire.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }

    pub const fn status(&self) -> u8 {
        self.bytes[0]
    }
}

/// Where a processor sends MIDI. Called on the audio thread, so an
/// implementation must not allocate, lock or block.
// conformance:none. A sink: nothing comes back through the trait to check.
// Its one promise (no allocation, lock or wait) is each implementation's to
// prove, with `architect::rt::assert_no_alloc`.
pub trait MidiOut {
    fn send(&mut self, event: MidiEvent);
}

/// Any closure is a MIDI output, which keeps tests short:
/// `clock.process(&block, &mut |event| sent.push(event))`.
impl<F: FnMut(MidiEvent)> MidiOut for F {
    fn send(&mut self, event: MidiEvent) {
        self(event);
    }
}
