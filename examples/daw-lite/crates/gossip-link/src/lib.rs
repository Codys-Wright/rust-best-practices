//! Carries bytes between native peers (desktop apps, the engine) over
//! [iroh-gossip]: each peer keeps a few neighbours and messages spread from
//! neighbour to neighbour, so a session can grow without anyone holding a
//! connection to everyone.
//!
//! It knows nothing about what the bytes mean. The session's frames go
//! through here exactly as they go through a WebSocket.
//!
//! ```no_run
//! # async fn example() -> Result<(), gossip_link::JoinError> {
//! use gossip_link::{Reach, join};
//!
//! // The first peer starts the session and shares its invite.
//! let first = join("my-session", &[], Reach::Internet).await?;
//! // Everyone else joins with an invite from anyone already in.
//! let second = join("my-session", &[first.invite.clone()], Reach::Internet).await?;
//!
//! second.send.unbounded_send(b"hello".to_vec()).ok();
//! # Ok(())
//! # }
//! ```
//!
//! Gossip is best-effort: a message can go missing. Whoever uses this also
//! repairs (the session's `Version` frame does that).
//!
//! [iroh-gossip]: https://docs.rs/iroh-gossip

use std::time::Duration;

use bytes::Bytes;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures_util::StreamExt;
use iroh::{Endpoint, EndpointAddr, RelayMode, address_lookup::memory::MemoryLookup, endpoint::presets, protocol::Router};
use iroh_gossip::{Event, Gossip, TopicId};

/// The largest message we carry. A whole timeline fits in one message.
const MAX_MESSAGE_BYTES: usize = 1 << 20;
/// How long to wait for our own addresses, and for the first neighbour.
const ONLINE_WAIT: Duration = Duration::from_secs(3);
const JOIN_WAIT: Duration = Duration::from_secs(20);

/// How far the link may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Anywhere. Uses iroh's public relay and lookup servers to find peers
    /// and to carry traffic when a direct connection can't be made.
    Internet,
    /// Only addresses in the invite (this machine, the local network, a
    /// VPN). Contacts no outside server.
    Local,
}

/// From configuration: "internet" or "local".
impl std::str::FromStr for Reach {
    type Err = UnknownReach;
    fn from_str(name: &str) -> Result<Self, UnknownReach> {
        match name {
            "internet" => Ok(Reach::Internet),
            "local" => Ok(Reach::Local),
            other => Err(UnknownReach(other.to_owned())),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("\"{0}\" isn't a reach: use \"internet\" or \"local\"")]
pub struct UnknownReach(String);

/// Why joining failed.
#[derive(Debug, thiserror::Error)]
pub enum JoinError {
    #[error("couldn't open a network endpoint: {0}")]
    Bind(String),
    #[error("that isn't an invite: {0}")]
    BadInvite(String),
    #[error("nobody from the invite answered within {} seconds", JOIN_WAIT.as_secs())]
    NobodyAnswered,
    #[error("the gossip network closed: {0}")]
    Closed(String),
}

/// A joined session. Dropping `send` leaves it.
pub struct Link {
    /// Give this to someone else so they can join through us. It holds our
    /// id and the addresses we can be reached at.
    pub invite: String,
    /// Bytes out, to everyone in the session.
    pub send: UnboundedSender<Vec<u8>>,
    /// Bytes in, from everyone else.
    pub incoming: UnboundedReceiver<Vec<u8>>,
}

/// Join the session called `session`, through the peers in `invites`. With
/// no invites this starts the session and returns at once; with invites it
/// returns once the first of them has answered.
#[tracing::instrument(name = "gossip_join", skip(invites), fields(invites = invites.len()), err)]
pub async fn join(session: &str, invites: &[String], reach: Reach) -> Result<Link, JoinError> {
    let known = MemoryLookup::new();
    let mut through = Vec::new();
    for invite in invites {
        let address: EndpointAddr = serde_json::from_str(invite).map_err(|e| JoinError::BadInvite(e.to_string()))?;
        through.push(address.id);
        known.add_endpoint_info(address);
    }

    let builder = match reach {
        Reach::Internet => Endpoint::builder(presets::N0),
        Reach::Local => Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled),
    };
    let endpoint = builder.address_lookup(known).bind().await.map_err(|e| JoinError::Bind(e.to_string()))?;
    if reach == Reach::Internet {
        // Wait for a relay, so the invite works from other networks. Without
        // one (offline), the invite still holds our local addresses.
        let _ = tokio::time::timeout(ONLINE_WAIT, endpoint.online()).await;
    }

    let gossip = Gossip::builder().max_message_size(MAX_MESSAGE_BYTES).spawn(endpoint.clone());
    let router = Router::builder(endpoint.clone()).accept(iroh_gossip::ALPN, gossip.clone()).spawn();

    let topic = TopicId::from_bytes(*blake3::hash(session.as_bytes()).as_bytes());
    let closed = |e: iroh_gossip::Error| JoinError::Closed(e.to_string());
    let joined = if through.is_empty() {
        gossip.subscribe(topic, through).await.map_err(closed)?
    } else {
        tokio::time::timeout(JOIN_WAIT, gossip.subscribe_and_join(topic, through)).await.map_err(|_| JoinError::NobodyAnswered)?.map_err(closed)?
    };
    let (sender, mut receiver) = joined.split();

    let invite = serde_json::to_string(&endpoint.addr()).unwrap_or_default();
    let (send, mut outgoing) = unbounded::<Vec<u8>>();
    let (arrived, incoming) = unbounded::<Vec<u8>>();

    // Gossip drops a message whose bytes it has seen in the last minute or
    // so. Ours often repeat ("here is what I have", twice), so each one is
    // stamped: who sent it and a count. The stamp comes off on arrival.
    let id = endpoint.id();
    let who = u64::from_le_bytes(id.as_bytes()[..8].try_into().unwrap_or_default());
    tokio::spawn(async move {
        let mut count = 0u64;
        loop {
            tokio::select! {
                out = outgoing.next() => {
                    let Some(bytes) = out else { break }; // the app dropped `send`: leave
                    count += 1;
                    let stamped = [&who.to_le_bytes()[..], &count.to_le_bytes()[..], &bytes[..]].concat();
                    if let Err(error) = sender.broadcast(Bytes::from(stamped)).await {
                        tracing::warn!(%error, "gossip send failed");
                    }
                }
                event = receiver.next() => match event {
                    Some(Ok(Event::Received(message))) => {
                        if let Some(bytes) = message.content.get(16..) {
                            let _ = arrived.unbounded_send(bytes.to_vec());
                        }
                    }
                    Some(Ok(Event::NeighborUp(peer))) => tracing::info!(peer = %peer.fmt_short(), "gossip neighbour joined"),
                    Some(Ok(Event::NeighborDown(peer))) => tracing::info!(peer = %peer.fmt_short(), "gossip neighbour left"),
                    // We fell behind and missed some. The session's repair finds them.
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => break,
                },
            }
        }
        let _ = router.shutdown().await;
    });

    Ok(Link { invite, send, incoming })
}
