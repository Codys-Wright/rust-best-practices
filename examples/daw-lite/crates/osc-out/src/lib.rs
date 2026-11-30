//! The transport over OSC. A subscriber: it sleeps until the state changes,
//! then sends one message.
//!
//! `/transport/state  playing:i  beats:d  bpm:d  at:h`
//!
//! `beats` is the position at engine time `at` (microseconds). A receiver
//! that knows the tempo can work out the position at any later moment, so
//! there's no stream of positions to keep up with.

use std::net::SocketAddr;

use rosc::{OscMessage, OscPacket, OscType};
use tokio::{net::UdpSocket, sync::watch};
use transport::TransportState;

pub const ADDRESS: &str = "/transport/state";

pub fn encode(state: &TransportState) -> Vec<u8> {
    let message = OscMessage {
        addr: ADDRESS.into(),
        args: vec![
            OscType::Int(state.playing.into()),
            OscType::Double(state.anchor_beats),
            OscType::Double(state.bpm),
            OscType::Long(state.anchor_micros as i64),
        ],
    };
    rosc::encoder::encode(&OscPacket::Message(message)).expect("a transport message always encodes")
}

/// Send the state to `target` now, and again every time it changes. Returns
/// when the transport goes away.
pub async fn run(mut state: watch::Receiver<TransportState>, target: SocketAddr) -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    loop {
        let now = *state.borrow_and_update();
        if let Err(error) = socket.send_to(&encode(&now), target).await {
            tracing::warn!(%error, %target, "OSC send failed");
        }
        if state.changed().await.is_err() {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use transport::TransportAction;

    async fn receive(socket: &UdpSocket) -> Vec<OscType> {
        let mut buf = [0; 512];
        let n = tokio::time::timeout(Duration::from_secs(2), socket.recv(&mut buf)).await.expect("an OSC packet").unwrap();
        match rosc::decoder::decode_udp(&buf[..n]).unwrap().1 {
            OscPacket::Message(m) if m.addr == ADDRESS => m.args,
            other => panic!("unexpected packet {other:?}"),
        }
    }

    #[tokio::test]
    async fn sends_the_state_now_and_on_every_change() {
        let receiver = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let stopped = TransportState::new(120.0, 16.0);
        let (changes, state) = watch::channel(stopped);
        tokio::spawn(run(state, receiver.local_addr().unwrap()));

        assert_eq!(receive(&receiver).await[0], OscType::Int(0));

        changes.send(stopped.apply(TransportAction::Play, 5_000).unwrap()).unwrap();
        assert_eq!(
            receive(&receiver).await,
            [OscType::Int(1), OscType::Double(0.0), OscType::Double(120.0), OscType::Long(5_000)]
        );
    }
}
