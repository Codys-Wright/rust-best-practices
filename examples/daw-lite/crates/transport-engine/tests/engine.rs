//! The pair driven by hand: no audio device, no sleeping, exact results.

use std::time::Duration;

use transport::{TransportAction::*, TransportError, TransportState};
use transport_engine::transport;

const RATE: u32 = 48_000;
const BLOCK: u32 = 480; // 10 ms

async fn next(state: &mut tokio::sync::watch::Receiver<TransportState>) -> TransportState {
    tokio::time::timeout(Duration::from_secs(2), state.changed()).await.expect("a state change").unwrap();
    *state.borrow_and_update()
}

#[tokio::test]
async fn an_action_takes_effect_on_the_next_block_and_reaches_subscribers() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 16.0), RATE);
    let mut state = controller.subscribe();

    controller.execute(Play).unwrap();
    assert!(!controller.state().playing, "nothing changes until the audio thread runs");

    let block = processor.process(BLOCK);
    assert!(block.playing);
    assert_eq!((block.start_beats, block.end_beats), (0.0, 0.02)); // 10 ms at 120 bpm
    assert!(next(&mut state).await.playing, "subscribers are woken, they don't poll");

    // The next block carries on exactly where this one ended.
    assert_eq!(processor.process(BLOCK).start_beats, 0.02);
}

#[tokio::test]
async fn the_end_of_the_song_stops_the_transport() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 1.0), RATE); // half a second long
    let mut state = controller.subscribe();
    controller.execute(Play).unwrap();
    processor.process(BLOCK);
    assert!(next(&mut state).await.playing);

    for _ in 0..50 {
        processor.process(BLOCK);
    }
    let stopped = next(&mut state).await;
    assert!(!stopped.playing);
    assert_eq!(stopped.position_at(controller.now()), 1.0);
}

#[test]
fn invalid_actions_are_refused_before_they_reach_the_audio_thread() {
    let (controller, _processor) = transport(TransportState::new(120.0, 16.0), RATE);
    assert_eq!(controller.execute(Stop), Err(TransportError::NotPlaying));
    assert_eq!(controller.execute(Seek { beats: 99.0 }), Err(TransportError::OutOfRange { beats: 99.0, length: 16.0 }));
}
