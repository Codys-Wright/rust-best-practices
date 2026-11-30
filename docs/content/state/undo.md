+++
title = "Undo"
weight = 2
+++

**Undo belongs to the state, not to the actions.** You never write "how to undo this" for an action. State that can be undone keeps its own history, so every action that changes it is undoable for free, and a new action can't forget to be.

Only one [kind of state](/state/kinds/) is undone: the **Document**. Undo never touches presence, the room, device settings or the engine. It changes the document, and the engine and the UI follow, the same as for any other change.

## Two ways, depending on where the state lives

### State that's a value: keep the old values

When a feature's state is a plain value and actions are pure functions of it (see [Actions](/actions/)), undo is a stack of earlier values. This is enough for anything that isn't collaborative.

```rust
/// A value, and the values it had before.
pub struct History<S> {
    past: Vec<S>,
    now: S,
    future: Vec<S>,
}

impl<S: Clone> History<S> {
    pub fn new(state: S) -> Self {
        Self { past: Vec::new(), now: state, future: Vec::new() }
    }

    pub fn now(&self) -> &S {
        &self.now
    }

    /// Record a change. A new change clears what could be redone.
    pub fn commit(&mut self, next: S) {
        self.past.push(std::mem::replace(&mut self.now, next));
        self.future.clear();
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(&mut self.now, previous));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(&mut self.now, next));
        true
    }
}

# fn main() {
// A setlist, as a value. An action is a pure function from one to the next.
let add = |set: &Vec<&'static str>, song| [set.as_slice(), &[song]].concat();

let mut setlist = History::new(vec!["Silent Night"]);
setlist.commit(add(setlist.now(), "Feliz Navidad"));
setlist.commit(add(setlist.now(), "This Christmas"));

assert!(setlist.undo());
assert_eq!(setlist.now(), &["Silent Night", "Feliz Navidad"]);
assert!(setlist.redo());
assert_eq!(setlist.now().len(), 3);

assert!(setlist.undo() && setlist.undo() && !setlist.undo()); // nothing left to undo
# }
```

Nothing here knows what "add a song" means. Any action that produces a new value is undoable.

### State in a shared document: each person undoes their own changes

In a collaborative document, "go back to the previous value" is wrong: it would also throw away what other people did in the meantime. Undo has to mean **take back my last change, and leave everyone else's alone.** Loro's `UndoManager` does exactly that.

```rust
use loro::{ExportMode, LoroDoc, LoroMap, UndoManager};
# use loro::ToJson;
# use serde_json::json;
# fn clip(doc: &LoroDoc) -> LoroMap { doc.get_map("clips").get_or_create_container("clip-1", LoroMap::new()).unwrap() }
# fn sync(a: &LoroDoc, b: &LoroDoc) {
#     let (to_b, to_a) = (a.export(ExportMode::updates(&b.oplog_vv())).unwrap(), b.export(ExportMode::updates(&a.oplog_vv())).unwrap());
#     a.import(&to_a).unwrap();
#     b.import(&to_b).unwrap();
# }
# fn value(doc: &LoroDoc) -> serde_json::Value { doc.get_deep_value().to_json_value()["clips"]["clip-1"].clone() }

# fn main() -> Result<(), Box<dyn std::error::Error>> {
// Two people share one document: a clip on the drums track, at beat 0.
let (cody, carter) = (LoroDoc::new(), LoroDoc::new());
clip(&cody).insert("track", "drums")?;
clip(&cody).insert("start", 0.0)?;
cody.commit();
sync(&cody, &carter);

let mut codys_undo = UndoManager::new(&cody);

// Cody moves the clip. Carter moves it to another track.
clip(&cody).insert("start", 8.0)?;
cody.commit();
clip(&carter).insert("track", "bass")?;
carter.commit();
sync(&cody, &carter);
assert_eq!(value(&cody), json!({ "track": "bass", "start": 8.0 }));

// Cody undoes. His move is taken back; Carter's change stays.
codys_undo.undo()?;
sync(&cody, &carter);
assert_eq!(value(&cody), json!({ "track": "bass", "start": 0.0 }));
assert_eq!(value(&carter), value(&cody)); // and the undo reached Carter like any other edit
# Ok(())
# }
```

The undo isn't special on the wire. It's one more change to the document, so it syncs, merges and reaches every engine the same way an edit does.

## One action is one undo step

- **A step is a commit.** `execute` runs an action as one change to the document and commits it, so one action is one press of Undo.
- **A gesture is one step.** While a clip is being dragged, its position is [presence](/state/kinds/), not document. Dropping it is the one change. The same goes for riding a fader: live value in presence, one commit on release.
- **A batch is one step.** When a script or an agent runs twenty actions as one job, they're committed together, so one Undo takes the whole job back.

## Undo and Redo are actions

They're variants of the app's action enum like everything else, so the menu, the keyboard shortcut, the command line and an agent all undo the same way, and "can undo" greys the menu item by the same rule that would refuse the action.

## Every action says how it relates to undo

Some actions change the document, some change nothing that's saved, and some do things that can't be taken back. Each action declares which, in a `match` the compiler keeps complete:

```rust
pub enum Action {
    MoveClip { clip: u64, to_beats: f64 },
    DeleteTrack { track: u64 },
    Play,
    ExportMix { path: String },
}

pub enum Undo {
    /// Changes the document: one undo step, with this name in the Edit menu.
    Step(&'static str),
    /// Changes nothing that's saved, so there's nothing to undo.
    Nothing,
    /// Has an effect outside the app that can't be taken back.
    Irreversible,
}

impl Action {
    pub fn undo(&self) -> Undo {
        match self {
            Action::MoveClip { .. } => Undo::Step("Move clip"),
            Action::DeleteTrack { .. } => Undo::Step("Delete track"),
            Action::Play => Undo::Nothing,
            Action::ExportMix { .. } => Undo::Irreversible,
        }
    }
}

# fn main() {
assert!(matches!(Action::MoveClip { clip: 1, to_beats: 8.0 }.undo(), Undo::Step("Move clip")));
assert!(matches!(Action::Play.undo(), Undo::Nothing));
# assert!(matches!(Action::DeleteTrack { track: 1 }.undo(), Undo::Step(_)));
# assert!(matches!(Action::ExportMix { path: "mix.wav".into() }.undo(), Undo::Irreversible));
# }
```

A new action doesn't compile until it has an answer. `execute` uses the answer: it names the step, skips recording for `Nothing`, and for `Irreversible` the front end asks before running it.

## What can't be undone

Undo reaches the document and nothing else. An action with an effect outside it (writing an exported file, deleting something from disk, sending a message, moving a motorised fader) can't be taken back by undo. Two ways to handle that, in order of preference:

1. **Make it reversible by design.** "Delete" moves to a trash that's part of the document. An export writes a new file and never overwrites.
2. **Mark it `Irreversible`** and confirm first.

## Undo is not version history

| | Undo | Versions |
|---|---|---|
| Whose | yours | the document's |
| Reach | your recent steps, this session | any point in the document's history |
| For | "oops" | "what did this sound like on Tuesday", "go back to the arrangement before the rewrite" |

A CRDT document keeps its history, so a named version is a point in it, and restoring one is itself a change that others receive (and you can undo).

## Not built in daw-lite yet

daw-lite has no document and so no undo. The Loro example above is tested on this page; wiring it into `execute` arrives with the clip timeline.

## Rules

- **Never write an inverse for an action.** State that can be undone keeps history.
- **Only the Document is undone.** Presence, room, device and view state are not.
- **In a shared document, undo takes back your own changes only.**
- **One action, one gesture or one batch is one step.**
- **Undo and Redo are actions**, run through the same `execute`.
- **Every action declares** `Step`, `Nothing` or `Irreversible`, in an exhaustive `match`.
- **Undo never talks to the engine.** It changes the document; the engine follows.
