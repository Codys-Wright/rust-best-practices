+++
title = "Local-first Documents"
weight = 1
+++

A collaborative feature keeps its [Document state](/state/kinds/) in a CRDT document: a data structure every device holds a full copy of, that any device can edit at any time, and whose copies always merge to the same result. We use [Loro](https://loro.dev).

Three things follow from that:

- **Local first.** An edit applies to your own copy and is on screen in the same frame. Nothing waits for a server, and working offline is the same code path.
- **Sync is just delivery.** Devices exchange small binary changes. They can arrive late, out of order or twice, and every copy still ends up identical.
- **One source of truth.** The UI, this machine's engine and other people's devices all follow the document. We don't sync engines or controllers with each other.

## How one edit travels

1. The UI runs an [action](/actions/).
2. `execute` checks it against the **local** document and commits it there. The local UI updates at once.
3. Loro hands back the bytes of that change. They're sent to every connected peer.
4. Each peer imports the bytes. Its document changes, and its subscribers (UI, engine) are woken.

```rust
use std::sync::{Arc, Mutex};
use loro::{LoroDoc, LoroMap};
# use loro::ToJson;
# fn clip(doc: &LoroDoc, id: &str) -> LoroMap { doc.get_map("clips").get_or_create_container(id, LoroMap::new()).unwrap() }

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let (mine, theirs) = (LoroDoc::new(), LoroDoc::new());

// Step 3: every local commit produces bytes to send. Here the "network" is a list.
let network = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
let outbox = network.clone();
let _sending = mine.subscribe_local_update(Box::new(move |bytes| {
    outbox.lock().unwrap().push(bytes.to_vec());
    true
}));

// Steps 1 and 2: an action edits my copy and commits.
clip(&mine, "clip-1").insert("start", 8.0)?;
mine.commit();

// Step 4: the other device imports what arrived.
for bytes in network.lock().unwrap().drain(..) {
    theirs.import(&bytes)?;
}
assert_eq!(theirs.get_deep_value().to_json_value(), mine.get_deep_value().to_json_value());
# Ok(())
# }
```

On a machine that runs an engine, the engine is one more subscriber in step 4. It turns the change into commands for its [processor](/real-time/controller-processor/). The audio thread never touches the document.

## Offline, and catching up

Going offline is step 3 failing to deliver. Edits keep landing in the local document. When two devices meet again, each tells the other what it already has (a *version*), and they send only what's missing:

```rust
use loro::{ExportMode, LoroDoc, LoroMap};
# use loro::ToJson;
# use serde_json::json;
# fn clip(doc: &LoroDoc, id: &str) -> LoroMap { doc.get_map("clips").get_or_create_container(id, LoroMap::new()).unwrap() }

/// Bring two copies up to date with each other.
fn sync(a: &LoroDoc, b: &LoroDoc) {
    let for_b = a.export(ExportMode::updates(&b.oplog_vv())).unwrap(); // what b is missing
    let for_a = b.export(ExportMode::updates(&a.oplog_vv())).unwrap(); // what a is missing
    a.import(&for_a).unwrap();
    b.import(&for_b).unwrap();
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let (laptop, phone) = (LoroDoc::new(), LoroDoc::new());
clip(&laptop, "clip-1").insert("track", "drums")?;
clip(&laptop, "clip-1").insert("start", 0.0)?;
laptop.commit();
sync(&laptop, &phone);

// Both go offline and edit the same clip.
clip(&laptop, "clip-1").insert("start", 8.0)?; // moved later
laptop.commit();
clip(&phone, "clip-1").insert("track", "bass")?; // moved to another track
phone.commit();

// Back online: both edits survive, and both copies agree.
sync(&laptop, &phone);
let merged = json!({ "track": "bass", "start": 8.0 });
assert_eq!(laptop.get_deep_value().to_json_value()["clips"]["clip-1"], merged);
assert_eq!(phone.get_deep_value().to_json_value()["clips"]["clip-1"], merged);
# Ok(())
# }
```

A device that joins late does the same thing starting from nothing, or from a snapshot.

## Modelling a document so merges come out right

How you lay the data out decides what a merge does. For a timeline:

| Rule | Why |
|---|---|
| **Things have ids, and live in a map by id** (clips, tracks) | Two people editing the same clip edit the same entry. Lists of whole objects merge badly: a concurrent move becomes a delete and a duplicate |
| **One field per fact** (`track`, `start`, `length`) | Edits to different fields both survive, as above. Edits to the same field: one wins, the same one on every device |
| **Positions in musical time** (beats), never samples or list indexes | A position means the same thing on every device and at every sample rate |
| **Order is a movable list or a tree** (track order, folders) | Concurrent reorders merge without duplicating anything |
| **Big data stays out** (audio, images) | The document holds a content hash. Devices fetch the bytes when they need them |
| **Only Document state goes in** | No cursors, no playhead, no meters (see [Kinds of State](/state/kinds/)) |

## Rules a merge can break

A CRDT guarantees every copy ends up the same. It doesn't guarantee the result obeys your rules. I move a clip onto a track while, offline, you delete that track: after the merge, the clip points at a track that doesn't exist. No data structure prevents that.

So the contract crate has one pure function that turns *any* document into a valid thing to show and play, the same way on every device:

```rust
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub id: u64,
    pub track: u64,
    pub start_beats: f64,
}

/// What's in the document, as merged. It may break the rules.
pub struct Raw {
    pub tracks: BTreeSet<u64>,
    pub clips: Vec<Clip>,
}

/// What we show and play. Every clip is on a real track.
#[derive(Debug, PartialEq)]
pub struct Timeline {
    pub clips: Vec<Clip>,
    /// Clips whose track was deleted while they were being moved onto it.
    pub recovered: Vec<Clip>,
}

pub fn timeline(raw: &Raw) -> Timeline {
    let (clips, recovered) = raw.clips.iter().cloned().partition(|clip| raw.tracks.contains(&clip.track));
    Timeline { clips, recovered }
}

# fn main() {
// After the merge: clip 2 is on track 9, which someone deleted.
let raw = Raw {
    tracks: BTreeSet::from([1]),
    clips: vec![Clip { id: 1, track: 1, start_beats: 0.0 }, Clip { id: 2, track: 9, start_beats: 8.0 }],
};

let shown = timeline(&raw);
assert_eq!(shown.clips.len(), 1);
assert_eq!(shown.recovered, [Clip { id: 2, track: 9, start_beats: 8.0 }]); // shown on a "Recovered" track, not lost
# }
```

Two rules about that function:

- **It reads; it doesn't repair.** Nothing writes a fix back into the document automatically. If every device did, they'd each write the fix at once and fight. A person resolves it with a normal action (move the recovered clip somewhere).
- **Where you can, pick a structure in which the rule can't break.** A setlist that mustn't hold a song twice is a map keyed by song id, not a list you check for duplicates.

## A drag is presence, a drop is a commit

While someone drags a clip, its position changes sixty times a second. Those positions are [Presence](/state/kinds/): everyone sees the clip move, but nothing is saved. Dropping it is one change to the document, and one undo step.

```rust
use loro::awareness::EphemeralStore;
use loro::{LoroDoc, LoroMap, LoroValue};
# fn clip(doc: &LoroDoc, id: &str) -> LoroMap { doc.get_map("clips").get_or_create_container(id, LoroMap::new()).unwrap() }

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let document = LoroDoc::new();
// Presence: its own store, with entries that expire if a device goes quiet for 30 s.
let (mine, theirs) = (EphemeralStore::new(30_000), EphemeralStore::new(30_000));

// Dragging: every frame, into presence. Others see it move.
for beats in [1.0, 2.5, 4.0] {
    mine.set("cody/dragging/clip-1", beats);
    theirs.apply(&mine.encode_all()).unwrap(); // sent as an unreliable, latest-wins message
#     std::thread::sleep(std::time::Duration::from_millis(3)); // the next frame
}
assert_eq!(theirs.get("cody/dragging/clip-1"), Some(LoroValue::Double(4.0)));
# assert!(document.get_deep_value().into_map().unwrap().is_empty()); // the document hasn't changed yet

// Dropping: one change to the document, and the presence entry goes away.
clip(&document, "clip-1").insert("start", 4.0)?;
document.commit();
mine.delete("cody/dragging/clip-1");
# assert_eq!(mine.get("cody/dragging/clip-1"), None);
# Ok(())
# }
```

A fader ride is the same: live value in presence, one commit on release.

Presence is "latest wins" by clock time, in milliseconds. Two writes to one key within the same millisecond tie, and the first stays. At one write per frame that never happens, but don't write the same key twice in one frame.

## What this replaces

- **Optimistic updates with rollback.** When a server is the authority, a client has to guess, wait and maybe undo its guess (the `notes-state` pattern in `examples/fullstack`). With a local document there's no guess: the edit is real the moment it's made. Keep the rollback pattern for calls that really are requests to someone else (a payment, an invite).
- **Per-feature sync code.** Features don't have network code. They read and write the document, and one sync layer delivers changes for all of them.
- **Reconciling the engine with the document.** The engine never originates Document state. It follows.

## It's one more implementation

A feature's service trait doesn't mention any of this. `timeline-doc` implements the same trait over a Loro document that `timeline-store` implements over a file, passes the same conformance tests, and the assembly crate picks it (see [Crate Layout](/getting-started/crate-layout/)).

## Rules

- **A collaborative feature's Document state lives in a CRDT document**, and only there.
- **Actions edit the local document and commit.** Nothing waits for the network.
- **Things have ids and live in maps; one field per fact; positions in beats.**
- **A pure function in the contract makes any merged document valid to show.** It never writes repairs back.
- **Gestures go through presence and commit once.**
- **The engine and the UI subscribe to the document** and never write to it except through actions.
- **Loro is used directly**, in the implementation crate. There's no wrapper crate around it.
