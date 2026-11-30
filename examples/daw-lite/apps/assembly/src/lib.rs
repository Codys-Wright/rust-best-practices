//! The one place that names implementations. It builds the pairs
//! (transport, clip player), puts their processors on the audio thread in
//! order, times every block, and hands the apps **services**: handles that
//! say what can be done, not what does it.

use std::{
    net::SocketAddr,
    sync::{Arc, atomic::AtomicU64},
    thread,
    time::{Duration, Instant},
};

use architect::{Traced, rt::{self, Meter, Meters, Timed}};
use clip_player::{ClipPlayer, ClipPlayerProcessor};
use midi::MidiOut;
use midi_clock::MidiClock;
use playback::PlaybackRef;
use transport::{TransportRef, TransportState};
use transport_engine::{Transport, TransportProcessor};

/// The name of the meter that covers the whole audio thread.
pub const AUDIO_THREAD: &str = "audio thread";
/// The name of the meter for how late the audio thread was woken.
pub const WAKEUP_LATENESS: &str = "wake-up lateness";

pub struct Config {
    pub song: TransportState,
    pub sample_rate: u32,
    pub block_frames: u32,
    /// Where to send OSC, if anywhere.
    pub osc_target: Option<SocketAddr>,
}

/// What the rest of the app holds: services, and measurements.
pub struct Engine {
    pub transport: TransportRef,
    /// Plays the timeline. Tell it whenever the document changes.
    pub playback: PlaybackRef,
    /// Measurement: the audio thread as a whole ([`AUDIO_THREAD`]), then
    /// each processor in the order it runs, then how late the thread was
    /// woken ([`WAKEUP_LATENESS`]: later than a whole block is an underrun).
    /// Each has a name, the delay it declares, and its block times.
    pub meters: Vec<Meter>,
    /// MIDI messages written so far.
    pub midi_sent: Arc<AtomicU64>,
}

/// Everything the audio thread runs each block, in order. Generic over the
/// MIDI output, so the calls are static: no `dyn`, no allocation.
///
/// To add a processor: a field here, a line in `process`, and a line where
/// this struct is built. Its meter, name and delay follow from those.
struct AudioThread<M> {
    transport: TransportProcessor,
    clock: Timed<MidiClock>,
    clips: ClipPlayerProcessor,
    midi: M,
}

impl<M: MidiOut> AudioThread<M> {
    /// One block. Each processor is timed on its own, so a slow block names its cause.
    fn process(&mut self, frames: u32, budget_nanos: u64) {
        let midi = &mut self.midi;
        let block = self.transport.timed(budget_nanos, |transport| transport.process(frames));
        self.clock.timed(budget_nanos, |clock| clock.process(&block, midi));
        self.clips.timed(budget_nanos, |clips| clips.process(&block, midi));
    }
}

/// Start the engine. Call it inside a tokio runtime (the OSC output is a task).
pub fn start(config: Config) -> Engine {
    let (transport, transport_processor) = Transport::pair(config.song, config.sample_rate);
    let (clips, clip_processor) = ClipPlayer::pair();
    let (midi, midi_sent) = midi_port::open("daw-lite");

    // Every meter, in the order it's reported. A processor is added to the
    // list as it's put in the chain, so the two can't disagree.
    let (thread_meter, thread_recorder) = rt::block_meter(AUDIO_THREAD);
    let (late_meter, late_recorder) = rt::block_meter(WAKEUP_LATENESS);
    let mut meters = Meters::new();
    meters.push(thread_meter);
    let audio = AudioThread {
        transport: meters.add(transport_processor),
        clock: meters.add(rt::timed(MidiClock::default())),
        clips: meters.add(clip_processor),
        midi,
    };
    meters.push(late_meter);

    thread::Builder::new()
        .name("audio".into())
        .spawn(move || run_device(audio, thread_recorder, late_recorder, config.sample_rate, config.block_frames))
        .expect("the operating system can start one more thread");

    if let Some(target) = config.osc_target {
        tokio::spawn(osc_out::run(transport.subscribe(), target));
    }

    // The apps get services. `Traced` puts a span round each call, so no
    // implementation writes one.
    Engine { transport: Arc::new(Traced(transport)), playback: Arc::new(Traced(clips)), meters: meters.into_vec(), midi_sent }
}

/// Stands in for an audio device: calls `process` once per block, on time.
/// With a real device, its callback makes this call instead.
///
/// Every block is timed against its budget (the block's own length: 256
/// frames at 48 kHz must finish within 5.3 ms). Reading the clock isn't a
/// system call, and recording is a few atomic adds.
fn run_device<M: MidiOut>(mut audio: AudioThread<M>, thread: rt::BlockRecorder, late: rt::BlockRecorder, sample_rate: u32, frames: u32) {
    let budget_nanos = u64::from(frames) * 1_000_000_000 / u64::from(sample_rate);
    let started = Instant::now();
    let mut blocks = 0u64;
    let mut due = started;
    loop {
        let began = Instant::now();
        late.record(began.saturating_duration_since(due).as_nanos() as u64, budget_nanos);
        thread.time(budget_nanos, || audio.process(frames, budget_nanos));
        blocks += 1;
        due = started + Duration::from_micros(blocks * u64::from(frames) * 1_000_000 / u64::from(sample_rate));
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
}
