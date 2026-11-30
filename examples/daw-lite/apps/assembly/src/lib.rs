//! The one place that names implementations. It builds the transport pair,
//! puts the processor on the audio thread with the MIDI clock behind it,
//! and starts the outputs that subscribe to the controller.

use std::{
    net::SocketAddr,
    sync::{Arc, atomic::AtomicU64},
    thread,
    time::{Duration, Instant},
};

use midi_clock::{MidiClock, MidiOut};
use transport::TransportState;
use transport_engine::TransportProcessor;

/// The handle the apps hold.
pub use transport_engine::TransportController;

pub struct Config {
    pub song: TransportState,
    pub sample_rate: u32,
    pub block_frames: u32,
    /// Where to send OSC, if anywhere.
    pub osc_target: Option<SocketAddr>,
}

/// What the rest of the app holds.
pub struct Engine {
    pub transport: TransportController,
    /// MIDI clock messages written so far.
    pub midi_sent: Arc<AtomicU64>,
}

/// Everything the audio thread runs each block, in order. Generic over the
/// MIDI output, so the calls are static: no `dyn`, no allocation.
struct AudioThread<M> {
    transport: TransportProcessor,
    clock: MidiClock,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    fn process(&mut self, frames: u32) {
        let block = self.transport.process(frames);
        self.clock.process(&block, &mut self.midi);
    }
}

/// Start the engine. Call it inside a tokio runtime (the OSC output is a task).
pub fn start(config: Config) -> Engine {
    let (transport, processor) = transport_engine::transport(config.song, config.sample_rate);
    let (midi, midi_sent) = midi_port::open("daw-lite");

    let audio = AudioThread { transport: processor, clock: MidiClock::default(), midi };
    thread::Builder::new()
        .name("audio".into())
        .spawn(move || run_device(audio, config.sample_rate, config.block_frames))
        .expect("start the audio thread");

    if let Some(target) = config.osc_target {
        tokio::spawn(osc_out::run(transport.subscribe(), target));
    }
    Engine { transport, midi_sent }
}

/// Stands in for an audio device: calls `process` once per block, on time.
/// With a real device, its callback makes this call instead.
fn run_device<M: MidiOut>(mut audio: AudioThread<M>, sample_rate: u32, frames: u32) {
    let started = Instant::now();
    let mut blocks = 0u64;
    loop {
        audio.process(frames);
        blocks += 1;
        let due = started + Duration::from_micros(blocks * u64::from(frames) * 1_000_000 / u64::from(sample_rate));
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
}
