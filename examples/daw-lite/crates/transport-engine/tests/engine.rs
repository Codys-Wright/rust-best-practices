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

#[tokio::test]
async fn the_latest_state_arrives_however_fast_it_changes() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 64.0), RATE);
    let mut state = controller.subscribe();

    // A thousand state changes, far faster than anything reads them. The
    // processor applies what's queued itself, so the controller's check
    // (against the state as subscribers last saw it) isn't in the way.
    let mut expected = 0.0;
    for n in 1..=1_000 {
        expected = f64::from(n % 60);
        while controller.execute(Seek { beats: expected }).is_err() {
            processor.process(BLOCK);
        }
        processor.process(BLOCK);
    }

    // Subscribers may skip states in between. They always end on the last.
    while state.borrow_and_update().anchor_beats != expected {
        tokio::time::timeout(Duration::from_secs(2), state.changed()).await.expect("the last state arrives").unwrap();
    }
}

#[tokio::test]
async fn an_action_is_checked_against_what_was_already_sent() {
    let (controller, mut processor) = transport(TransportState::new(120.0, 16.0), RATE);

    // Two Plays before the audio thread has run once. The state everyone
    // sees still says "stopped", but the second must be refused.
    assert_eq!(controller.execute(Play), Ok(()));
    assert_eq!(controller.execute(Play), Err(TransportError::AlreadyPlaying));
    // And a Stop right behind the Play is accepted.
    assert_eq!(controller.execute(Stop), Ok(()));

    assert!(!processor.process(BLOCK).playing, "play then stop, both applied");
}
