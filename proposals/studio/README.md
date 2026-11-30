# Studio, rebuilt on these patterns

A proposal for rewriting the Studio monorepo's crate graph so that a change recompiles what it touches and little else. Nothing here is built. It's a plan to argue with before any code moves.

- **The plan is data**: [`graph.txt`](graph.txt), one crate per line. Edit it and run `python3 build.py`.
- **The picture**: [`graph.html`](graph.html). Click a crate to see what it needs and what it recompiles.
- **The rules it follows** are this repository's style guide, as built and measured in `examples/daw-lite`.

## What's wrong today, measured

From the manifests of `FastTrackStudios/studio` at `6985ad98f`: 266 crates, 987 edges between them, 1.94 million lines. "Recompiles" counts other workspace crates, not the one edited.

| You edit | Recompiles | Why |
|---|---|---|
| `fts-model-reverb` (486 lines) | 54 | `signal-effects` uses it, and a UI kit, the engine core, the sampler and the guitar rig all use `signal-effects` |
| `dsp` (87,839 lines: every EQ, reverb, delay…) | 95 | one crate for every algorithm, with 30 direct users |
| `daw-standalone` (57,316 lines) | 90 | one implementation of tracks, items, takes, FX, the audio engine, recording and project files |
| `stretch-pv` (1,041 lines) | 91 | `daw-standalone` depends on it |
| `daw-proto` (18,234 lines) | 109 | one contract crate for 45 ideas, from tracks to toolbars, with 45 direct users |
| `daw` (349 lines) | 88 | a facade that re-exports the control API, the engine and Architect; 46 direct users |
| `dsp-core` | 109 | |
| `sampler` (77,520 lines) | 48 | |

Four causes, and every wide edit above is one of them:

1. **One crate per layer, not per idea.** `daw-proto` is every contract. `daw-standalone` is every implementation. `dsp` is every algorithm. Touching one idea is touching the crate that holds all of them.
2. **Things depend on implementations.** A UI kit depends on effect DSP. Ten engine crates depend on `daw-standalone`. So an implementation has dozens of users where it should have one.
3. **A facade in the middle.** `daw` re-exports its neighbours, so depending on "the DAW API" is depending on the engine.
4. **The layout check doesn't see any of this.** `boundaries.toml` separates core, connect and engine. It can't tell a contract from an implementation, so nothing stops cause 2.

## The shape

Six kinds of crate, and one table of which may depend on which. This is the whole design; everything else follows from it.

| Kind | What it is | May depend on | How many use it |
|---|---|---|---|
| **Contract** | values, actions, the rule for each action, errors, service traits. `no_std`, no I/O | contracts | anyone |
| **Library** | pure code: an algorithm, a file format, a parser | contracts, libraries | anyone |
| **Implementation** | does a contract's job: a document, a processor, a device, an adapter | contracts, libraries | **assemblies only** |
| **Screen** | UI for one idea | contracts, libraries, screens | assemblies |
| **Assembly** | names implementations and wires them. No logic | all of the above | apps |
| **App** | a binary | assemblies, screens | nobody |

The line that does the work is "an implementation is used by assemblies only". It's why editing one recompiles itself, an assembly and an app, and it's checked by `build.py` on the plan and would be checked by `cargo xtask layout` on the code.

The plan has 124 crates. What an edit recompiles:

| Kind | Crates | Fewest | Typical | Most |
|---|---|---|---|---|
| Contracts | 36 | 3 | 11 | 76 (`time`) |
| Libraries | 20 | 0 | 3 | 15 (`dsp-core`) |
| Implementations | 38 | 2 | 2 | 3 |
| Screens | 20 | 4 | 4 | 24 (`ui-kit`) |

## What you asked for, and where it lands

| You want to | You edit | Recompiles (today → proposed) |
|---|---|---|
| Change a reverb algorithm | `reverb` | 54 → 3: the engine assembly, the engine binary, the plug-in bundle |
| Change how item play rate is implemented | `audio-item-player`, or `stretch-pv` behind the `stretch` contract | 90 → 2 |
| Put chart data on tracks | new: `chart-item`, `chart-item-doc`, `guide-player`, `chart-lane` | the two assemblies and the apps. No existing crate is edited |
| Put lighting cues on tracks | new: `cue-item`, `cue-item-doc`, `cue-player`, `cue-lane` | the same |
| Add a DMX, video or any other processor | a crate implementing `processor` over the `dmx` or `video` contract | the engine assembly and binary |
| Change what a track is | `track` | 109 → 45. A contract is wide by nature; see the open decisions |

## The four ideas underneath

**1. One contract per idea.** `daw-proto` becomes `track`, `item`, `take`, `routing`, `fx-chain`, `automation`, `marker`, `tempo-map`, `transport`, `mix`, `media`, `recording` and `project`. Each holds its values, its actions, the pure rule for each action and its errors. Most depend on `time` and nothing else. `track` knows nothing about what's on it.

**2. Item kinds are open.** `item` describes anything on a track: where, how long, play rate, fades, and *which kind*. It doesn't list the kinds. A kind is four small crates that plug in:

| Crate | Kind | Its job |
|---|---|---|
| `cue-item` | contract | what a lighting cue on a track holds, and what can be done to it |
| `cue-item-doc` | implementation | cue items in the shared document |
| `cue-player` | implementation | a processor that turns cue items into DMX, on time |
| `cue-lane` | screen | how a cue item draws on the timeline |

The engine assembly registers the player and the document, the screens assembly registers the lane. Moving, splitting, trimming and stretching work on any kind, because they're actions on `item`. Audio, MIDI, chart, cue and video items are all built this way, with no special case for audio.

**3. Processors work on typed media.** `processor` is the real-time contract: a block of time, ports, declared latency. `audio`, `midi`, `dmx` and `video` are separate contracts for what flows through a port. A reverb is a processor over audio, the cue player is one that produces DMX, a video effect is one over frames. `graph-engine` runs them in order and times every one (the meters built in daw-lite); `fx-host` finds a track's processors by kind in a registry the assembly fills. One virtual call per processor per block.

**4. Parameters are a contract, the sound isn't.** Each effect is three crates: `reverb-params` (a contract: ranges, units, presets), `reverb` (the algorithms and their processor) and `reverb-face` (its panel). The panel and the mixer depend on the parameters. Nothing but an assembly depends on the sound. That's the edge that's missing today, where a UI kit depends on the DSP.

And one that isn't about crates: **two binaries.** The engine and the screens are separate processes already. Keep it that way, so a DSP edit relinks the engine and a UI edit relinks the app, never both.

## What keeps it this way

The graph today didn't get wide on purpose. It got wide one reasonable-looking dependency at a time, so the rules have to be checked by a machine:

- **`cargo xtask layout`** fails the build on an edge the table doesn't allow, and on an implementation with a user that isn't an assembly. (Built for daw-lite; this plan's `build.py` runs the same rules on the plan.)
- **A budget test**: no implementation may recompile more than three crates, and a contract's count can only go up in a PR that says why.
- **No re-exports of another workspace crate.** That's what a facade is made of.
- **No process-wide instance** (`daw::get()`). A crate is handed what it needs (`#[derive(Deps)]`), so its manifest shows what it uses.
- **`cargo xtask new <kind> <name>`**, so the right kind of crate is the easy one to make.

## Where today's code goes

| Today | Becomes |
|---|---|
| `daw-proto` | the thirteen project contracts. Its REAPER-window parts (dock, toolbar, screensets) move to `reaper-bridge` |
| `daw-standalone` | `graph-engine`, `transport-engine`, `mixer-engine`, `fx-host`, `automation-engine`, `recorder`, `audio-item-player`, `midi-item-player`, `media-store`, `peak-cache`, `project-doc`, `project-import` |
| `daw`, `daw-control` | deleted. Service traits live in the contracts, and callers are handed them |
| `dsp`, `fts-model-*`, `signal-effects` | one crate per family (`reverb`, `eq`, `comp`, `delay`, …) plus its `-params` contract. `dsp-core` stays |
| `plugin-faces`, `plugin-ui` | one `-face` per effect, on `ui-kit` |
| `fx/*-plugin`, `family-clap`, `plugin-core` | `plugin-shell` and the `fx-plugins` assembly |
| `sampler`, `signal-*`, the rigs | `sampler-library` (a library describes its own articulations), `sampler-core`, `sampler`, `amp-sim`, `synth`, `keys`, `rig` |
| `ignition-*` | `fixture`, `show`, `colour`, `beams`, `light-effects`, `show-player`, `dmx-artnet`, `dmx-usb`, and the cue item kind |
| `keyflow-*`, `engraver` | `chart`, `keyflow-lang`, `engraver`, `musx`, and the chart item kind |
| `engine-core`, `-domain`, `-edit`, `-mix`, `-listen`, `-project`, `-collab`, `-runtime` | actions and rules move into the contracts; wiring into the `studio-engine` assembly; the live session into `session` |
| `session-sync`, `live-doc`, `room` | `session`, `doc-kit`, `project-doc`, and the carriers |
| `daw-view-kit`, `daw-ui`, the views | `ui-kit`, `lane`, `timeline-view`, `mixer-view`, `fx-view`, `midi-editor` |
| `dawfile-reaper`, `session-format` | `rpp`, `dawproject`, `project-import` |
| `daw-reaper`, `reaper-input`, `daw-bridge` | `reaper-bridge`: the same contracts, implemented by REAPER |

Not placed yet: `frame` (89,429 lines), the analysis crates beyond `hits` and `pitch-detect`, and the app shell with setlists and songs.

## A way to do it

Not a big bang. Each step leaves something that runs.

1. **Foundation and one vertical slice**: `time`, `processor`, `audio`, `track`, `item`, `audio-item` and its player, `transport`, `graph-engine`, the engine assembly and binary. It plays a file. The layout check and the budget test are in CI from the first commit.
2. **The document and one screen**: `project-doc`, `session`, `timeline-view`, `audio-lane`. Two windows edit one project.
3. **One effect, all the way**: `reverb-params`, `reverb`, `reverb-face`, `fx-chain`, `fx-host`, and the same crate as a plug-in. This is the pattern every other effect copies.
4. **A second item kind**: MIDI, to prove a kind is added without editing step 1.
5. **Everything else, one area at a time**, in whatever order the work needs: the rest of the effects, the sampler, lighting with the cue kind, charts with the chart kind, video, project import, REAPER.

Porting is mostly moving code into the crate the table above names. The algorithms, the sampler, the lighting engine and the file formats are libraries and implementations already in spirit; what changes is what they're allowed to depend on.

## To decide together

1. **Where track ids live.** `item` depends on `track` for the id, which makes `track` recompile 45 crates. A tiny `ids` contract would cut that to about 20 and make `ids` the crate nobody may touch. Which is worse?
2. **One engine assembly, or one per area?** One is simple. A separate lighting assembly and binary would let a lighting edit skip the audio engine's link.
3. **How finely to split sound.** One crate per family (`reverb`), or per algorithm (`reverb-plate`, `reverb-hall`)? Per family is 16 crates; per algorithm is nearer 60.
4. **Loading processors at run time.** If each effect also builds as a plug-in the engine loads, editing a reverb recompiles the reverb and nothing else, with no relink. Worth it for the edit loop, or more machinery than it saves?
5. **Where `frame` and the app shell belong**, and whether they stay in this repository.
6. **Play rate.** The plan puts the rate on `item` (any kind can be stretched in time) and the audio work behind the `stretch` contract. Is rate a property of every item, or only of audio and video?

## What this doesn't fix

- **Link time.** Each binary still links everything it uses. Two binaries and a fast linker are the answer, not the graph.
- **Contracts are still wide.** `time` recompiles 76 crates and `track` 45. That's what being depended on means. The defence is that they're small and rarely change.
- **A macro crate is the widest of all.** Editing `architect-macros` recompiles every crate that uses a macro (measured in daw-lite: 13 of 20).
- **More crates is more manifests.** 124 here, and probably 200 once every effect and instrument is listed. The generator and the layout check are what make that bearable.
