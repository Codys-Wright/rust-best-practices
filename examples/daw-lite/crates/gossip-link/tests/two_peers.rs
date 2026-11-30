//! Two peers on this machine, with no outside server involved.

use std::time::Duration;

use futures_util::StreamExt;
use gossip_link::{Reach, join};

#[tokio::test(flavor = "multi_thread")]
async fn a_message_reaches_the_other_peer_even_when_it_repeats() {
    let mut first = join("test-session", &[], Reach::Local).await.expect("first joins");
    let mut second = join("test-session", &[first.invite.clone()], Reach::Local).await.expect("second joins");

    // The same bytes twice: both must arrive.
    for _ in 0..2 {
        second.send.unbounded_send(b"same".to_vec()).unwrap();
    }
    first.send.unbounded_send(b"back".to_vec()).unwrap();

    let within = |seconds| Duration::from_secs(seconds);
    for _ in 0..2 {
        let got = tokio::time::timeout(within(10), first.incoming.next()).await.expect("in time");
        assert_eq!(got.as_deref(), Some(&b"same"[..]));
    }
    let got = tokio::time::timeout(within(10), second.incoming.next()).await.expect("in time");
    assert_eq!(got.as_deref(), Some(&b"back"[..]));
}

#[tokio::test]
async fn a_bad_invite_is_refused() {
    let refused = join("test-session", &["not an invite".to_string()], Reach::Local).await;
    assert!(matches!(refused, Err(gossip_link::JoinError::BadInvite(_))));
}
