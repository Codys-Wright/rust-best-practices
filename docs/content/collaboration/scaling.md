+++
title = "A Hundred People in One Session"
weight = 3
+++

Two people can simply connect to each other. A hundred can't: that's 4,950 connections, and every edit sent 99 times by its author. This page is what changes between a handful of people and a hundred, and what stays the same.

> **Status.** The sync logic here is built and tested in daw-lite as an in-process simulation: 100 copies of a document passing changes to each other, with messages lost on purpose. It isn't connected to a real network yet, so the numbers below count messages; they say nothing about speed.

## What stays the same

Everything on [Local-first Documents](/collaboration/documents/). An edit applies to your own copy at once, whoever else is in the session. The document and its merge rules don't know how many people there are.

## Gossip: a few neighbours each

Each device keeps connections to a few others (its *neighbours*), not to everyone. When it gets a change it hasn't seen, it applies it and passes it on. With 5 neighbours each, a change reaches 100 people in about 3 hops.

Changes to a CRDT document suit this exactly, because gossip delivers messages late, more than once and in any order, and none of that matters to a merge.

We don't write this layer. `iroh-gossip` does it, on the same iroh connections as everything else.

## Gossip is best-effort, so there's a second mechanism

Gossip is fast, but a device can miss a change: a neighbour left, a connection dropped, it was asleep. So every device also **repairs**: now and then it compares versions with one neighbour, and the two send each other what's missing. Repair is slow and it always finishes the job. It's also how a device that was offline for a week catches up.

```rust,ignore
// examples/daw-lite/crates/timeline-doc/tests/hundred_peers.rs
// Gossip: a change we haven't seen is applied and passed on.
if peers[to].seen.insert(fingerprint(&change)) {
    peers[to].doc.import(&change);
    for &onward in &peers[to].neighbours.clone() {
        in_flight.push_back((onward, change.clone()));
    }
}

// Repair: compare versions with one neighbour, send each other what's missing.
let for_b = peers[a].doc.changes_since(&peers[b].doc.version());
let for_a = peers[b].doc.changes_since(&peers[a].doc.version());
peers[a].doc.import(&for_a);
peers[b].doc.import(&for_b);
```

## What the simulation showed

Everyone edits the same timeline at random (add, move and remove clips), each device has 5 neighbours, and **one message in five is lost**:

| | 30 people, 200 edits | 100 people, 600 edits |
|---|---|---|
| Copies complete after gossip alone | 21 of 30 | **1 of 100** |
| Repair rounds until every copy is identical | 1 | 2 |
| Messages per edit, forwarding to every neighbour | 149 | 495 |

Three things to take from it:

- **Every copy ended up identical**, with 100 people editing at once over a network losing a fifth of its messages.
- **Repair isn't optional.** With losses, gossip alone left 99 of 100 copies missing something. Two rounds of repair fixed all of them.
- **Forwarding to every neighbour is wasteful**: about people × neighbours messages per edit. A real gossip protocol sends each change along a tree, about one message per person, and only a short "I have this" note on the other links. That's another reason to use `iroh-gossip` and not write our own.

Run it yourself:

```sh
cd examples/daw-lite
cargo test -p timeline-doc -- --nocapture                # 30 people, about a second
cargo test -p timeline-doc -- --ignored --nocapture      # 100 people, about a minute
```

## Presence needs a budget

Document changes are rare: a person makes a few a minute. [Presence](/state/kinds/) is not. A hundred cursors at 60 updates a second is 6,000 messages a second arriving at every device. So presence is rationed:

| Rule | Effect |
|---|---|
| Send at most 10 to 15 times a second, and only when something changed | 100 people become about 1,000 small messages a second at worst, usually far fewer |
| Smooth what you receive | A cursor updated 10 times a second still moves smoothly on screen |
| Send only what others can see | A cursor matters to people looking at the same part of the timeline |
| Drop what's stale | Presence goes as latest-wins messages. A late one is thrown away, never queued |

A drag still ends in one document change, however many people are watching.

## Joining a full session

A newcomer gets a compact snapshot of the document from whichever neighbour answers first, then joins the gossip. It doesn't replay history, and nobody waits for it.

## Browsers

A browser tab can't be a full gossip member today, because it can't accept connections. It joins as a *leaf*: it connects to one device that is a member (over the paths on [Connecting Peers](/collaboration/connecting/)), which passes changes both ways. `polymorph-iroh` may make browsers closer to full members; we haven't evaluated it.

## Not yet answered

- **Real network behaviour.** The simulation doesn't measure delay. Three hops across continents could be a few hundred milliseconds for the furthest people.
- **Document growth.** A hundred people editing for hours makes a long history. Loro can produce snapshots that leave old history out; we haven't tested how well that works at this size.
- **A member who misbehaves.** Permissions are on [Connecting Peers](/collaboration/connecting/); a gossip network also has to stop one device flooding the rest.

## Rules

- **Past a handful of people, changes travel by gossip**, a few neighbours each, using `iroh-gossip`.
- **Every device also repairs**, by comparing versions with a neighbour. Gossip alone doesn't guarantee anyone is complete.
- **Presence is rationed**: a few updates a second, only what changed, only what's visible, latest wins.
- **Nothing about a feature changes with the size of the session.** Features read and write the document.
- **Test convergence with losses**, at the size you intend to support.
