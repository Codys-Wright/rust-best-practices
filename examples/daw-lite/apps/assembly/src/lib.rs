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
use rt_stats::{Timed, timed};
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
    /// Measurement: how long the audio thread's blocks take, all processors together.
    pub audio: rt_stats::Reader,
    /// Measurement: each processor on its own, in the order they run.
    pub processors: Vec<Meter>,
    /// Measurement: how late the audio thread was woken for each block.
    /// Later than a whole block is an underrun: the device ran out of audio.
    pub wakeup: rt_stats::Reader,
    /// MIDI messages written so far.
    pub midi_sent: Arc<AtomicU64>,
}

/// One processor's measurements, for whoever reports them.
pub struct Meter {
    pub name: &'static str,
    /// How many frames the processor delays its output by. A look-ahead
    /// limiter says its look-ahead; ours are all 0. The engine adds these
    /// up, and that total is what delay compensation shifts everything else by.
    pub latency_frames: u32,
    pub stats: rt_stats::Reader,
}

/// Everything the audio thread runs each block, in order. Generic over the
/// MIDI output, so the calls are static: no `dyn`, no allocation. Each
/// processor is timed on its own, so a slow block names its cause.
struct AudioThread<M> {
    transport: Timed<TransportProcessor>,
    clock: Timed<MidiClock>,
    clips: Timed<ClipPlayerProcessor>,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    fn process(&mut self, frames: u32, budget_nanos: u64) {
        let midi = &mut self.midi;
        let block = self.transport.run(budget_nanos, |transport| transport.process(frames));
        self.clock.run(budget_nanos, |clock| clock.process(&block, midi));
        self.clips.run(budget_nanos, |clips| clips.process(&block, midi));
    }
}

/// Start the engine. Call it inside a tokio runtime (the OSC output is a task).
pub fn start(config: Config) -> Engine {
    let (transport, processor) = transport_engine::transport(config.song, config.sample_rate);
    let (midi, midi_sent) = midi_port::open("daw-lite");

    let (clips, clip_processor) = clip_player::clip_player();
    let (recorder, audio_stats) = rt_stats::block_stats();
    let (late, wakeup) = rt_stats::block_stats();

    // The chain, in the order it runs. Each processor gets a stopwatch.
    let (transport_timed, transport_stats) = timed(processor);
    let (clock_timed, clock_stats) = timed(MidiClock::default());
    let (clips_timed, clips_stats) = timed(clip_processor);
    let processors = vec![
        Meter { name: "transport", latency_frames: 0, stats: transport_stats },
        Meter { name: "midi clock", latency_frames: 0, stats: clock_stats },
        Meter { name: "clip player", latency_frames: 0, stats: clips_stats },
    ];

    let audio = AudioThread { transport: transport_timed, clock: clock_timed, clips: clips_timed, midi };
    thread::Builder::new()
        .name("audio".into())
        .spawn(move || run_device(audio, recorder, late, config.sample_rate, config.block_frames))
        .expect("start the audio thread");

    if let Some(target) = config.osc_target {
        tokio::spawn(osc_out::run(transport.subscribe(), target));
    }
    Engine { transport, clips, audio: audio_stats, processors, wakeup, midi_sent }
}

/// Stands in for an audio device: calls `process` once per block, on time.
/// With a real device, its callback makes this call instead.
///
/// Every block is timed against its budget (the block's own length: 256
/// frames at 48 kHz must finish within 5.3 ms). Reading the clock isn't a
/// system call, and recording is a few atomic adds.
fn run_device<M: MidiOut>(mut audio: AudioThread<M>, stats: rt_stats::Recorder, late: rt_stats::Recorder, sample_rate: u32, frames: u32) {
    let budget_nanos = u64::from(frames) * 1_000_000_000 / u64::from(sample_rate);
    let started = Instant::now();
    let mut blocks = 0u64;
    let mut due = started;
    loop {
        let began = Instant::now();
        late.record(began.saturating_duration_since(due).as_nanos() as u64, budget_nanos);
        audio.process(frames, budget_nanos);
        stats.record(began.elapsed().as_nanos() as u64, budget_nanos);
        blocks += 1;
        due = started + Duration::from_micros(blocks * u64::from(frames) * 1_000_000 / u64::from(sample_rate));
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
}
