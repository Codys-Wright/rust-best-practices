//! A MIDI output the audio thread can use.
//!
//! [`QueuedMidiOut`] is the audio thread's side: `send` pushes onto a
//! lock-free queue and wakes the writer. The writer thread owns the OS MIDI
//! port (a virtual port other programs can connect to) and does the system
//! calls.
//!
//! Timing: this port writes each message as soon as the writer wakes, so on
//! the wire it's accurate to a block, not to a sample. A backend that takes
//! timestamps (PipeWire, JACK, CoreMIDI) is given `event.frame` and places
//! the message exactly; `MidiOut` is the same either way.

use std::{
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    thread::{self, Thread},
    time::Duration,
};

use midi::{MidiEvent, MidiOut};
use rtrb::{Producer, RingBuffer};

pub struct QueuedMidiOut {
    queue: Producer<MidiEvent>,
    writer: Thread,
}

impl MidiOut for QueuedMidiOut {
    fn send(&mut self, event: MidiEvent) {
        if self.queue.push(event).is_ok() {
            self.writer.unpark();
        }
    }
}

/// Open a virtual MIDI port called `name` and return the audio thread's
/// side, plus a count of messages written (for meters and tests). If the
/// port can't be opened, messages are counted and dropped.
pub fn open(name: &str) -> (QueuedMidiOut, Arc<AtomicU64>) {
    let (queue, mut events) = RingBuffer::<MidiEvent>::new(1024);
    let sent = Arc::new(AtomicU64::new(0));
    let (name, count) = (name.to_owned(), sent.clone());

    let writer = thread::Builder::new()
        .name("midi-writer".into())
        .spawn(move || {
            let mut port = connect(&name);
            while !events.is_abandoned() {
                while let Ok(event) = events.pop() {
                    if let Some(port) = &mut port {
                        // A message the OS won't take (the port's other end went
                        // away) is dropped: MIDI has no way to send it later.
                        let _ = port.send(event.bytes());
                    }
                    count.fetch_add(1, Ordering::Relaxed);
                }
                thread::park_timeout(Duration::from_millis(250));
            }
        })
        .expect("the operating system can start one more thread")
        .thread()
        .clone();

    (QueuedMidiOut { queue, writer }, sent)
}

#[cfg(unix)]
fn connect(name: &str) -> Option<midir::MidiOutputConnection> {
    use midir::os::unix::VirtualOutput;
    match midir::MidiOutput::new(name).map_err(|e| e.to_string()).and_then(|out| out.create_virtual("out").map_err(|e| e.to_string())) {
        Ok(port) => {
            tracing::info!(name, "MIDI port open");
            Some(port)
        }
        Err(error) => {
            tracing::warn!(%error, "no MIDI port; messages are counted only");
            None
        }
    }
}

#[cfg(not(unix))]
fn connect(_name: &str) -> Option<midir::MidiOutputConnection> {
    None
}
