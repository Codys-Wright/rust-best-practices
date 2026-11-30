//! The one place that names implementations. It builds the pairs
//! (transport, clip player), puts their processors on the audio thread in
//! order, times every block, and starts the outputs that subscribe to the
//! controllers.

use std::{
    net::SocketAddr,
    sync::{Arc, atomic::AtomicU64},
    thread,
    time::{Duration, Instant},
};

use clip_player::ClipPlayerProcessor;
use midi::MidiOut;
use midi_clock::MidiClock;
use transport::TransportState;
use transport_engine::TransportProcessor;

/// The handles the apps hold.
pub use clip_player::ClipPlayerController;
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
    /// Plays the timeline. Tell it whenever the document changes.
    pub clips: ClipPlayerController,
    /// Measurement: how long the audio thread's blocks take.
    pub audio: rt_stats::Reader,
    /// MIDI messages written so far.
    pub midi_sent: Arc<AtomicU64>,
}

/// Everything the audio thread runs each block, in order. Generic over the
/// MIDI output, so the calls are static: no `dyn`, no allocation.
struct AudioThread<M> {
    transport: TransportProcessor,
    clock: MidiClock,
    clips: ClipPlayerProcessor,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    fn process(&mut self, frames: u32) {
        let block = self.transport.process(frames);
        self.clock.process(&block, &mut self.midi);
        self.clips.process(&block, &mut self.midi);
    }
}

/// Start the engine. Call it inside a tokio runtime (the OSC output is a task).
pub fn start(config: Config) -> Engine {
    let (transport, processor) = transport_engine::transport(config.song, config.sample_rate);
    let (midi, midi_sent) = midi_port::open("daw-lite");

    let (clips, clip_processor) = clip_player::clip_player();
    let (recorder, audio_stats) = rt_stats::block_stats();

    let audio = AudioThread { transport: processor, clock: MidiClock::default(), clips: clip_processor, midi };
    thread::Builder::new()
        .name("audio".into())
        .spawn(move || run_device(audio, recorder, config.sample_rate, config.block_frames))
        .expect("start the audio thread");

    if let Some(target) = config.osc_target {
        tokio::spawn(osc_out::run(transport.subscribe(), target));
    }
    Engine { transport, clips, audio: audio_stats, midi_sent }
}

/// Stands in for an audio device: calls `process` once per block, on time.
/// With a real device, its callback makes this call instead.
///
/// Every block is timed against its budget (the block's own length: 256
/// frames at 48 kHz must finish within 5.3 ms). Reading the clock isn't a
/// system call, and recording is a few atomic adds.
fn run_device<M: MidiOut>(mut audio: AudioThread<M>, stats: rt_stats::Recorder, sample_rate: u32, frames: u32) {
    let budget_nanos = u64::from(frames) * 1_000_000_000 / u64::from(sample_rate);
    let started = Instant::now();
    let mut blocks = 0u64;
    loop {
        let began = Instant::now();
        audio.process(frames);
        stats.record(began.elapsed().as_nanos() as u64, budget_nanos);
        blocks += 1;
        let due = started + Duration::from_micros(blocks * u64::from(frames) * 1_000_000 / u64::from(sample_rate));
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
}
