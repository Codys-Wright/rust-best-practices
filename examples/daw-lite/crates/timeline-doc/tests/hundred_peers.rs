//! A hundred people editing one timeline, over a lossy gossip network.
//!
//! This simulates the **sync logic**, in one process: 100 copies of the
//! document, each with a handful of neighbours, passing changes on. One in
//! five messages is lost. It checks that every copy ends up identical, and
//! counts the messages. It says nothing about real network speed.
//!
//! Two mechanisms, as in a real gossip network:
//!
//! - **Gossip**: a peer that gets a change it hasn't seen applies it and
//!   passes it to its neighbours. Fast, but best-effort.
//! - **Repair**: now and then a peer compares versions with one neighbour
//!   and they send each other what's missing. Slow, but it always finishes
//!   the job, including for a peer that was offline.
//!
//! Time moves in rounds. Each round some people edit, and every peer takes
//! in what arrived as **one batch**, as an app does once per frame.

use std::collections::HashSet;

use timeline::{Clip, ClipId, TimelineAction};
use timeline_doc::TimelineDoc;

const NEIGHBOURS: usize = 5;
const EDITS_PER_ROUND: usize = 20;
const LOSS_PERCENT: u64 = 20;

/// A small deterministic random number generator, so the test is repeatable.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn lost(&mut self) -> bool {
        self.next() % 100 < LOSS_PERCENT
    }
}

struct Peer {
    doc: TimelineDoc,
    neighbours: Vec<usize>,
    /// Changes already taken in, by fingerprint, so each is passed on once.
    seen: HashSet<u64>,
    /// What has arrived since this peer last looked.
    inbox: Vec<Vec<u8>>,
}

impl Peer {
    /// Take in what arrived, as one batch. Returns the changes that were new.
    fn take_in(&mut self) -> Vec<Vec<u8>> {
        let arrived = std::mem::take(&mut self.inbox);
        let new: Vec<Vec<u8>> = arrived.into_iter().filter(|change| self.seen.insert(fingerprint(change))).collect();
        if !new.is_empty() {
            self.doc.import_all(&new);
        }
        new
    }
}

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

#[test]
fn a_hundred_peers_converge_over_a_lossy_network() {
    simulate(100, 600);
}

fn simulate(count: usize, edits: usize) {
    let mut random = Random(0x5EED);
    let threads = std::thread::available_parallelism().map_or(4, usize::from);

    // Everyone knows the next peer round the ring (so the network is
    // connected), plus a few at random.
    let mut peers: Vec<Peer> = (0..count)
        .map(|n| {
            let mut neighbours = vec![(n + 1) % count];
            while neighbours.len() < NEIGHBOURS {
                let other = random.below(count);
                if other != n && !neighbours.contains(&other) {
                    neighbours.push(other);
                }
            }
            Peer { doc: TimelineDoc::new(n as u64 + 1), neighbours, seen: HashSet::new(), inbox: Vec::new() }
        })
        .collect();

    let (mut sent, mut lost, mut next_clip, mut edits_left) = (0u64, 0u64, 0u64, edits);
    // Send `change` from `from` to each of its neighbours. Some don't arrive.
    let mut send = |peers: &mut Vec<Peer>, random: &mut Random, from: usize, change: &Vec<u8>| {
        for to in peers[from].neighbours.clone() {
            sent += 1;
            if random.lost() {
                lost += 1;
            } else {
                peers[to].inbox.push(change.clone());
            }
        }
    };

    // ── gossip ──
    while edits_left > 0 || peers.iter().any(|peer| !peer.inbox.is_empty()) {
        // Some people edit. Each edit applies to its author's copy at once.
        for _ in 0..EDITS_PER_ROUND.min(edits_left) {
            edits_left -= 1;
            let who = random.below(count);
            let clips = peers[who].doc.view().clips().to_vec();
            let action = match (random.below(10), clips.is_empty()) {
                (0..=3, _) | (_, true) => {
                    next_clip += 1;
                    TimelineAction::AddClip { clip: Clip { id: ClipId(next_clip), track: random.below(4) as u32, start_beats: random.below(64) as f64, length_beats: 4.0 } }
                }
                (4..=8, _) => TimelineAction::MoveClip { id: clips[random.below(clips.len())].id, track: random.below(4) as u32, start_beats: random.below(64) as f64 },
                _ => TimelineAction::RemoveClip { id: clips[random.below(clips.len())].id },
            };
            if let Ok(change) = peers[who].doc.execute(action) {
                peers[who].seen.insert(fingerprint(&change));
                send(&mut peers, &mut random, who, &change);
            }
        }
        // Every peer takes in what arrived, as one batch. The peers are
        // independent here, so they run on separate threads, as they would
        // on separate machines.
        let news: Vec<Vec<Vec<u8>>> = std::thread::scope(|scope| {
            let workers: Vec<_> = peers
                .chunks_mut(count.div_ceil(threads))
                .map(|chunk| scope.spawn(move || chunk.iter_mut().map(Peer::take_in).collect::<Vec<_>>()))
                .collect();
            workers.into_iter().flat_map(|worker| worker.join().expect("a peer panicked")).collect()
        });
        // Then each passes on what was new to it.
        for (n, new) in news.iter().enumerate() {
            for change in new {
                send(&mut peers, &mut random, n, change);
            }
        }
    }
    let agree = |peers: &[Peer]| peers.iter().filter(|p| p.doc.view() == peers[0].doc.view()).count();
    let after_gossip = agree(&peers);

    // ── repair: each round, every peer compares versions with one neighbour ──
    let mut rounds = 0;
    while agree(&peers) < count {
        rounds += 1;
        assert!(rounds <= 30, "still not converged after {rounds} repair rounds");
        for a in 0..count {
            let b = peers[a].neighbours[random.below(NEIGHBOURS)];
            let for_b = peers[a].doc.changes_since(&peers[b].doc.version());
            let for_a = peers[b].doc.changes_since(&peers[a].doc.version());
            peers[a].doc.import(&for_a);
            peers[b].doc.import(&for_b);
        }
    }

    let clips = peers[0].doc.view().clips().len();
    println!(
        "{count} peers, {NEIGHBOURS} neighbours each, {edits} edits, {LOSS_PERCENT}% loss: \
         {sent} messages ({lost} lost), {} per edit; {after_gossip} of {count} agreed after gossip alone; \
         all agreed after {rounds} repair round(s); {clips} clips",
        sent / edits as u64
    );
    assert!(clips > 0);
    assert_eq!(agree(&peers), count);
}
