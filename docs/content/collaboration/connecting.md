+++
title = "Connecting Peers"
weight = 2
+++

[Local-first Documents](/collaboration/documents/) says what devices exchange. This page is about how they reach each other: a desktop app, a phone and a browser tab, in one room or on different continents, always on the fastest path that exists.

> **Status.** This page is a design. The two code examples are tested. The browser facts come from recent project discussions and blog posts (listed at the end), not from our own measurements, and only two of the paths below are built in daw-lite: native apps over iroh (through `iroh-gossip`), and a browser's WebSocket to the engine that serves its page. See [One Session, Every Device](/collaboration/one-session-every-device/). Measure before relying on a number here.

## What "as fast as possible" means

- **Your own edits are instant**, wherever you are. They apply to your local document.
- **Other people see them one network trip later.** Roughly: under 5 ms in one room, 10 to 40 ms within a continent, 70 to 150 ms between continents. The last is the speed of light in fibre, and no design beats it.
- **What we control** is whether that trip is direct, and what happens when a packet is lost.

Direct between two devices is the best there is. A server in the middle is always a detour.

## Every path, best first

| Who | Path | Notes |
|---|---|---|
| Desktop and mobile apps | **iroh, direct** | Peer to peer over QUIC. Gets through most home and office routers on its own |
| Desktop and mobile apps | iroh, through a relay | When a direct path can't be made. Still encrypted end to end |
| A browser on a page the desktop app serves | **WebSocket to that app** | Same origin, direct, no prompts. The fastest a browser gets on a local network |
| A browser on a page served from elsewhere (a VPS) | **WebRTC data channel, direct** | Finds the local-network path or goes through routers. Works in every browser |
| A browser, as a fallback or to get started | iroh through a relay (its WebAssembly build) | iroh in a browser can't open direct connections: browsers don't allow it |

App code never knows which path it's on. Service clients, streams and document sync all run over one small connection interface, and each path is an implementation of it.

## A browser on a page from a VPS

The page loads from the VPS, but the connection shouldn't go through it. A public HTTPS page can't simply open a socket to a device on the local network, so it climbs a ladder:

1. **Connect through the iroh relay.** This always works and takes a moment. The app is usable from here.
2. **Set up a WebRTC data channel**, exchanging the setup messages over that relay connection. The desktop app signs the channel's fingerprint with its iroh key, so the direct path is tied to the same identity.
3. **Move the traffic** to the data channel once it answers pings. If it dies, fall back to the relay and try again.

The result: the UI comes from the VPS, the first few hundred milliseconds go through the relay, and after that the two devices talk directly.

WebTransport with a pinned certificate is a second direct option for browsers. It's closer to what iroh does natively, but as of late 2026 Chrome asks the user for local-network permission before allowing it, so it's a second choice.

## A browser on a page the desktop app serves

This is the simple, fastest case: the page opens a WebSocket back to where it came from.

One limit: a page loaded from `http://192.168.x.x` isn't a *secure context*, so the browser disables AudioWorklet, Web MIDI and WebCodecs. That's fine for a control surface. If the browser must also make sound, the desktop app needs real HTTPS on the local network: a DNS name per device that resolves to its local address, with a certificate for it.

## Two kinds of traffic

| Traffic | Channel | Why |
|---|---|---|
| Document changes, actions, Room state | reliable and ordered | every one must arrive |
| Presence, meters | unreliable, latest wins | an old cursor position is worthless. On Wi-Fi, a lost packet on a reliable channel stalls everything behind it; here it's simply skipped |

## More than two devices

- **A handful:** everyone connects to everyone.
- **More:** changes go through an always-on peer, or a gossip layer, so each device doesn't hold a connection to every other.
- **An always-on peer** (a small server, or someone's desktop left running) keeps a copy of the document, so there's always someone to sync from: for a device that was offline, or someone joining later. It's a peer, not an authority. Any two devices still sync without it.

Joining is: get a compact snapshot from the nearest peer that has one, then receive live changes.

## Who's allowed in

- **A share link carries a permission**: which document, and whether the holder may edit.
- **Devices are identified by their keys.** A peer accepts changes only from devices allowed to edit. A read-only guest receives changes and can't send any.
- **Everything is encrypted end to end.** A relay passes bytes it can't read.

## Clocks

Devices' clocks disagree. Anything timed across devices (a shared playhead, a scheduled start) needs each device to know how far a peer's clock is from its own. One ping measures it:

```rust
/// One ping. We send at `sent` and get the reply at `received` (our clock).
/// They stamp when it arrived and when they replied (their clock).
/// Returns how far their clock is ahead of ours, and the round trip.
pub fn clock_offset(sent: i64, arrived: i64, replied: i64, received: i64) -> (i64, i64) {
    let offset = ((arrived - sent) + (replied - received)) / 2;
    let round_trip = (received - sent) - (replied - arrived);
    (offset, round_trip)
}

# fn main() {
// Their clock is 1,000 ms ahead of ours, and the network takes 40 ms each way.
// We send at 0. It arrives at 1040 (theirs). They reply at 1045. We get it at 85.
assert_eq!(clock_offset(0, 1_040, 1_045, 85), (1_000, 80));
# }
```

Take several pings and keep the one with the shortest round trip: it was delayed least, so its estimate is the best.

## Shared playback, at any distance

"Press play and everyone hears it at once" can't mean *send play and hope*: the message arrives late, by a different amount for everyone. Because the transport is published as a [model](/real-time/state-everywhere/), it can instead mean *agree on a moment*: the leader publishes "playing from beat 0, starting at my time T", with T slightly in the future. Every device converts T to its own clock and starts exactly then, playing its own audio.

```rust
use transport::{TransportAction, TransportState};

# fn main() {
const MS: u64 = 1_000;

// The leader's clock reads 5,000 ms. It schedules the start 300 ms ahead.
let shared = TransportState::new(120.0, 64.0).apply(TransportAction::Play, 5_300 * MS).unwrap();

// A guest's clock reads something else entirely; it measured the leader's as 4,000 ms behind its own.
let leader_time = |guest_clock: u64| guest_clock - 4_000 * MS;

// Before the start, both are waiting on beat 0.
assert_eq!(shared.position_at(5_200 * MS), 0.0);
assert_eq!(shared.position_at(leader_time(9_200 * MS)), 0.0);

// One second after the start, both are on beat 2, with no message in between.
assert_eq!(shared.position_at(6_300 * MS), 2.0);
assert_eq!(shared.position_at(leader_time(10_300 * MS)), 2.0);
# }
```

This is [Room state](/state/kinds/): live, shared, never saved. What stays impossible is hearing *each other* play live in time across a long distance. That's audio, with its own system and its own limits.

## What we already have

Drive is most of this layer: an always-on peer that keeps documents and relays live edits and presence (`drive-node`), document sync that answers a join by version (`drive-sync`), a client apps embed (`drive-client`), and documents as Dioxus signals (`drive-dioxus`). Studio's song document is already a Drive document. An app should use that before building its own sync.

## Rules

- **App code is written against a connection, never a transport.** Which path it's on is decided underneath, and can change while it runs.
- **Start on the path that always works, then upgrade** to the most direct one that answers.
- **Document changes and actions go on a reliable channel; presence and meters go as latest-wins datagrams.**
- **An always-on peer is for availability, not authority.**
- **Anything timed across devices is a model with a time on a measured clock**, never a message that means "now".
- **Use iroh, WebRTC and Drive directly.** The guide describes the pattern; it doesn't wrap them.

## Sources

- [Iroh on the web (n0-computer/iroh #2671)](https://github.com/n0-computer/iroh/issues/2671), and the [iroh docs](https://docs.iroh.computer/llms-full.txt): browser builds are relay-only; WebRTC is suggested for direct browser connections.
- [New permission prompt for Local Network Access (Chrome for Developers)](https://developer.chrome.com/blog/local-network-access), and [GoogleChrome/modern-web-guidance-src #1127](https://github.com/GoogleChrome/modern-web-guidance-src/issues/1127): Chrome's prompt, and WebSocket and WebTransport coming under it in Chrome 147.
- [teleport #14](https://github.com/ejb1123/teleport/pull/14), [h3 #1](https://github.com/spotdemo4/h3/pull/1) and [quasar #1024](https://github.com/accreleus/quasar/issues/1024): WebTransport with pinned certificates across browsers, and its limits.
- [polymorph-iroh](https://github.com/polymorph-components/polymorph-iroh): iroh carried over a WebRTC data channel. Not evaluated by us.
