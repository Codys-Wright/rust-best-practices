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

The plan has 121 crates so far. What an edit recompiles:

| Kind | Crates | Fewest | Typical | Most |
|---|---|---|---|---|
| Contracts | 36 | 3 | 9 | 73 (`time`) |
| Libraries | 20 | 0 | 3 | 15 (`dsp-core`) |
| Implementations | 37 | 2 | 2 | 3 |
| Screens | 19 | 3 | 3 | 23 (`ui-kit`) |

## Three repositories, not one

| Repository | Holds | Studio depends on it by |
|---|---|---|
| **studio** (this plan) | the engine, every feature, the screens, the apps | |
| **frame** | drawing, motion and themes: how anything looks | a pinned tag, from `ui-kit` only |
| **app-shell** | the window, the dock, accounts, organisations, setlists and each song's files | a pinned tag, from the `studio` app only |

Frame and the shell change for their own reasons and on their own schedule, and neither should be able to make the engine recompile. Each is depended on from one place, so a new Frame tag recompiles the screens and a new shell tag recompiles one app.

**How Frame and the timeline divide the work.** The goal is one behaviour and any look. So the two never mix:

- **Behaviour is Studio's, as pure functions.** What a press, a drag, a marquee or a razor cut *means* is `gesture::step` in `timeline-view`: plain values in, actions out, a test per gesture (built and measured in daw-lite). No theme can change it.
- **Look is Frame's.** A screen never names a colour or a size. It says what each thing *is* and what state it's in ("a clip, selected, being dragged"), and a Frame theme decides how that's drawn.

A theme that draws clips as tape reels and one that draws them as flat blocks get the same marquee, the same snapping and the same undo, because none of that is in a theme.

## Folders: `features/<area>/<feature>`

A feature's contract, its engine and its screen sit in one folder. Features are grouped by area, and the area is just the folder above:

```text
foundation/                      time, processor, audio, midi, dmx, video, param, presence
features/
  project/    transport/         transport        transport-engine      transport-bar
              mixer/             mixer            mixer-engine          mixer-view
              ...
  items/      shared/            item             take                  item-lane
              audio/             audio-item       audio-item-document   audio-item-player    audio-item-lane
              lighting-cues/     lighting-cue-item  …-document          lighting-cue-player  …-lane
              ...
  dsp/        shared/            dsp-core         resample
              reverb/            reverb-params    reverb                reverb-face
              ...
  lighting/   fixtures/  shows/  effects/  dmx-out/  daslight-import/
apps/                            engine, studio, studio-web, studio-mcp, stage-viz, the plug-in bundles
```

Three rules for names, so a folder says what it is without opening it:

- **A feature is named for what a person would call it**: `lighting-cues`, `chord-charts`, `mixer`, `reverb`. No abbreviations (`document`, not `doc`) and no word that needs the codebase to explain it.
- **What every feature in an area shares goes in `shared/`**: `dsp/shared`, `items/shared`. There's no `dsp` crate any more, only a `dsp` folder.
- **Inside a feature, crates are named by their job**: the bare name is the contract, then `-engine`, `-player` or `-document` for what does the work, and `-view`, `-face` or `-lane` for what's on screen.

A folder is also the unit you can move. `features/dsp/reverb` depends on `foundation` and `dsp/shared` and nothing else, so it can be copied into another project, or published as its own crates, without untangling anything. `build.py` checks that every crate's area matches the folder it's in.

What changes from the old `features/` is that a folder no longer says what a crate may depend on. Each crate declares its kind (`contract`, `implementation`, `screen`…) in its manifest and the check enforces the table above. That's the piece the old layout lacked: `features/` kept related code together, and nothing kept a screen from depending on DSP.

`foundation/` is separate on purpose. Those eight contracts belong to no feature and are the ones that must hardly ever change.

## The full feature list

Every feature Studio has today, as a folder under `features/`. The first column of each row is in `graph.txt` and the picture; "to add" follows the same shape and is listed so nothing is forgotten.

| Area | Features in the plan | To add |
|---|---|---|
| `project/` | transport, tempo, tracks, routing, mixer, fx-chain, automation, markers, recording, media, document, import, timeline | editing-tools (hit placement, drum editing, comping), stretch-markers, groups, render |
| `items/` (what goes on a track) | shared, audio, midi, chord-charts, lighting-cues, video | |
| `engine/` | graph, devices, plugin-hosting | |
| `dsp/` | shared, stretch, reverb, eq, dynamics, delay, analysis | saturation, modulation, pitch, vocal-leveling, mic-modeling, drum-trigger, alignment, multiband, transient, spectrum-analyzer |
| `instruments/` | shared, sampler, amp-sim, synth, keys | drums, fretted, sample-libraries (orchestra, horns), neural-amps, rig-browser |
| `music/` | chord-charts, keyflow, engraving, finale-import | lyrics, chart-analysis |
| `lighting/` | fixtures, shows, effects, dmx-out, daslight-import | fixture-profiles, patch |
| `session/` | sync, carriers, telemetry | rooms, transport-link (keeping another DAW in time) |
| `control/` | | actions (command line and MCP), control-surfaces, key-bindings, osc |
| `ui/` | kit | navigator |

That's 46 folders in the plan and about 30 to add. With every effect and instrument listed, expect roughly 200 crates.

The three names that were unclear, and what they are now:

| Was | Now | What it is |
|---|---|---|
| `cue-items` | `items/lighting-cues` | Lighting cues placed on a track, fired in time with the music |
| `chart-items` | `items/chord-charts` | A chord chart laid along a track (its sections, chords and lyrics, in time), and the click and spoken guide made from it |
| `video-items` | `items/video` | Video clips on a track |

**Not in this repository**: Frame, the app shell (dock, setlists, songs, accounts), and REAPER.

## Lighting: one engine, and the stage is its own program

- **Cue data lives in the project**, like clips do. A cue on the timeline is an item of the cue kind, in the same shared document, edited by the same actions, undone the same way.
- **Cue playback is a processor in the main engine.** `lighting-cue-player` and `light-show-player` run in the same graph as audio, on the same clock, so a cue lands on the same frame as the downbeat it's written on. A second lighting engine would have to be kept in time with the first, which is the problem this removes.
- **The 3D stage is a separate program.** `stage-viz` is 33,000 lines on a renderer of another 41,000. It needs two things: the DMX being sent, and the patch. So it *receives DMX the way a real fixture would* (Art-Net or sACN from `lighting/dmx-out`), and reads the patch from the session. It links no engine code, the engine links no renderer, it can run on another machine, and it can crash without stopping the show.

That also answers "one engine or one per area": one. What gets its own binary is whatever is heavy and only *watches*.

## REAPER

Not in the plan. Studio has its own engine now, and the extension existed to borrow REAPER's. What stays is reading REAPER projects (`rpp`, in project-import), so old sessions open.

If a REAPER bridge is ever wanted again, the layout makes it cheap: it's one implementation of the same contracts, in its own repository, and nothing here changes to allow it.

## What you asked for, and where it lands

| You want to | You edit | Recompiles (today → proposed) |
|---|---|---|
| Change a reverb algorithm | `reverb` | 54 → 3: the engine assembly, the engine binary, the plug-in bundle |
| Change how item play rate is implemented | `audio-item-player`, or `stretch-pv` behind the `stretch` contract | 90 → 2 |
| Put chart data on tracks | new: `chord-chart-item`, `chord-chart-item-document`, `guide-player`, `chord-chart-item-lane` | the two assemblies and the apps. No existing crate is edited |
| Put lighting cues on tracks | new: `lighting-cue-item`, `lighting-cue-item-document`, `lighting-cue-player`, `lighting-cue-item-lane` | the same |
| Add a DMX, video or any other processor | a crate implementing `processor` over the `dmx` or `video` contract | the engine assembly and binary |
| Work on the 3D stage | `stage-viz`, its own program | nothing else |
| Change what a track is | `track` | 109 → 42. A contract is wide by nature; see the open decisions |

## The four ideas underneath

**1. One contract per idea.** `daw-proto` becomes `track`, `item`, `take`, `routing`, `fx-chain`, `automation`, `marker`, `tempo-map`, `transport`, `mixer`, `media`, `recording` and `project`. Each holds its values, its actions, the pure rule for each action and its errors. Most depend on `time` and nothing else. `track` knows nothing about what's on it.

**2. Item kinds are open.** `item` describes anything on a track: where, how long, play rate, fades, and *which kind*. It doesn't list the kinds. A kind is four small crates that plug in:

| Crate | Kind | Its job |
|---|---|---|
| `lighting-cue-item` | contract | what a lighting cue on a track holds, and what can be done to it |
| `lighting-cue-item-document` | implementation | cue items in the shared document |
| `lighting-cue-player` | implementation | a processor that turns cue items into DMX, on time |
| `lighting-cue-item-lane` | screen | how a cue item draws on the timeline |

The engine assembly registers the player and the document, the screens assembly registers the lane. Moving, splitting, trimming and stretching work on any kind, because they're actions on `item`. Audio, MIDI, chart, cue and video items are all built this way, with no special case for audio.

**3. Processors work on typed media.** `processor` is the real-time contract: a block of time, ports, declared latency. `audio`, `midi`, `dmx` and `video` are separate contracts for what flows through a port. A reverb is a processor over audio, the cue player is one that produces DMX, a video effect is one over frames. `graph-engine` runs them in order and times every one (the meters built in daw-lite); `fx-host` finds a track's processors by kind in a registry the assembly fills. One virtual call per processor per block.

**4. Parameters are a contract, the sound isn't.** Each effect is three crates: `reverb-params` (a contract: ranges, units, presets), `reverb` (the algorithms and their processor) and `reverb-face` (its panel). The panel and the mixer depend on the parameters. Nothing but an assembly depends on the sound. That's the edge that's missing today, where a UI kit depends on the DSP.

And one that isn't about crates: **two binaries.** The engine and the screens are separate processes already. Keep it that way, so a DSP edit relinks the engine and a UI edit relinks the app, never both.

## What keeps it this way

The graph today didn't get wide on purpose. It got wide one reasonable-looking dependency at a time, so the rules have to be checked by a machine:

All of these are one tool, `tools/layout` in this repository, which any workspace's xtask calls. It's built, tested, and running on daw-lite:

- **Edges.** `cargo xtask layout` fails on an edge the table doesn't allow, and on an implementation with a user that isn't an assembly. (`build.py` runs the same table on the plan.)
- **The budget.** How many crates each crate recompiles is recorded in `layout-budget.txt`. A number that goes up fails the check until someone records it on purpose, so a contract can't get wider without the change showing in a diff.
- **No re-exports of another workspace crate.** That's what a facade is made of.
- **No process-wide instance** (`daw::get()`). A crate is handed what it needs (`#[derive(Deps)]`), so its manifest shows what it uses.
- **Folders.** With `folders = "features"`, a crate must be in `foundation/<crate>`, `features/<area>/<feature>/<crate>` or `apps/<crate>`, by its kind.
- **`cargo xtask new <kind> <name>`**, so the right kind of crate is the easy one to make.

## Where today's code goes

| Today | Becomes |
|---|---|
| `daw-proto` | the thirteen project contracts. Its REAPER-window parts (dock, toolbar, screensets) move to `reaper-bridge` |
| `daw-standalone` | `graph-engine`, `transport-engine`, `mixer-engine`, `fx-host`, `automation-engine`, `recorder`, `audio-item-player`, `midi-item-player`, `media-store`, `peak-cache`, `project-document`, `project-import` |
| `daw`, `daw-control` | deleted. Service traits live in the contracts, and callers are handed them |
| `dsp`, `fts-model-*`, `signal-effects` | one crate per family (`reverb`, `eq`, `dynamics`, `delay`, …) plus its `-params` contract. `dsp-core` stays |
| `plugin-faces`, `plugin-ui` | one `-face` per effect, on `ui-kit` |
| `fx/*-plugin`, `family-clap`, `plugin-core` | `plugin-shell` and the `fx-plugins` assembly |
| `sampler`, `signal-*`, the rigs | `sampler-library` (a library describes its own articulations), `sampler-core`, `sampler`, `amp-sim`, `synth`, `keys`, `rig` |
| `ignition-*` | `light-fixture`, `light-show`, `light-colour`, `light-beams`, `light-effects`, `light-show-player`, `dmx-artnet`, `dmx-usb`, and the cue item kind |
| `keyflow-*`, `engraver` | `chord-chart`, `keyflow-lang`, `engraver`, `finale-import`, and the chart item kind |
| `engine-core`, `-domain`, `-edit`, `-mix`, `-listen`, `-project`, `-collab`, `-runtime` | actions and rules move into the contracts; wiring into the `studio-engine` assembly; the live session into `session` |
| `session-sync`, `live-doc`, `room` | `session`, `document-kit`, `project-document`, and the carriers |
| `daw-view-kit`, `daw-ui`, the views | `ui-kit`, `item-lane`, `timeline-view`, `mixer-view`, `fx-view`, `midi-editor` |
| `dawfile-reaper`, `session-format` | `rpp`, `dawproject`, `project-import` |
| `daw-reaper`, `reaper-input`, `daw-bridge`, the REAPER extension | not ported. `rpp` keeps REAPER projects opening |
| `ignition-viz` | `stage-viz`, its own program |
| `frame`, the dock, setlists, songs, accounts | their own repositories |


## Port or rewrite?

Both, and the line between them is clear: **write the skeleton, port the organs.**

| | Do | Why |
|---|---|---|
| **The skeleton**: foundation contracts, the project contracts, the processor graph, the document, the assemblies, the checks | **write new** | This is where today's shape is wrong: a process-wide instance, a facade, one crate per layer. Porting it would port the problem. It's also small: a few thousand lines |
| **The organs**: every DSP algorithm, the stretchers, the sampler's voices, the lighting effects, colour and beams, the chart language, the engraver, the file formats | **port** | About a million lines of code that's correct because it's been measured against references. Rewriting it buys nothing. Porting is moving it into a crate that's allowed fewer dependencies and giving it the `processor` edge |
| **The middle**: `engine-*`, the orchestration in `daw-standalone`, the view kits | **rewrite, with the old code open** | The logic is right and the wiring is the problem. Rules move into contracts as pure functions; the wiring isn't needed any more |

Two things make the ports safe:

- **Port the tests first.** The sampler has null tests against Kontakt, and the effects have reference renders. A ported crate isn't done when it compiles, it's done when its old tests pass in the new place.
- **A reference render.** Keep the old Studio building. For any project, render it in both and compare. That's the test for the whole engine, and it exists from the day the new one makes sound.

## Step by step

Each step ends with something that runs and a number to check. The old Studio keeps working throughout.

| Step | Build | Mostly | It's done when |
|---|---|---|---|
| 0 | The workspace, `cargo xtask layout`, the recompile budget test, `cargo xtask new`, telemetry, CI | new | CI fails on a disallowed edge and on an implementation that recompiles more than three crates |
| 1 | `time`, `processor`, `audio`; `transport` and its engine; `engine-graph` with a sound card; the engine binary; actions over HTTP and MCP | new | It plays a click, `play` and `seek` work from the command line, and every processor reports its load |
| 2 | `tracks`, `items`, `items/audio` and their player; `media`; `project` (the document); `project-import` | new, plus ports: `rpp`, sample reading, peaks | A real REAPER project plays, and nulls against the old engine's render |
| 3 | `session`; `ui-kit` on Frame; `timeline` with the lane trait; `audio-item-lane`; the transport bar; the `studio` app | new, on daw-lite's session and gestures | Two windows edit one project, and moving the pointer re-renders nothing but the pointer |
| 4 | `mixer`, `routing`, `fx-chain`, `automation`, plug-in hosting; **one effect all the way** (reverb: parameters, sound, panel, and as a plug-in) | new, plus port: the reverb algorithms | Editing the reverb recompiles three crates, and its old reference renders pass |
| 5 | The other effects | ports | One folder each, in parallel: every one is the reverb's three crates again |
| 6 | `items/midi`, MIDI devices, the MIDI editor; the sampler with self-describing libraries; the rigs | new edges, ported voices and models | The Kontakt null tests pass in the new place |
| 7 | `recording`, takes and comping, `stretch` and play rate, the editing tools | ports of the algorithms | A take recorded in one window appears in the other |
| 8 | `music/chord-charts` and `items/chord-charts` with the guide | ports: the chart language, the engraver, Finale import | A chart follows the playhead and the guide speaks on time |
| 9 | `lighting`, `items/lighting-cues`, `lighting/dmx-out`; `stage-viz` as its own program | ports: effects, colour, beams, Daslight import | A cue fires on the frame of its downbeat, and the stage shows it from another machine |
| 10 | `items/video` | new | Video stays in sync through a seek |

Steps 0 to 4 are the skeleton and should be done in order, by few hands. After step 4 the pattern for everything else exists, and steps 5 to 10 can run side by side: they touch different folders and none of them edits the skeleton.

Studio is usable as a DAW after step 7.

## Where this layout is weak

Being straight about it, so none of these is a surprise later:

1. **The contracts are the price.** `time` recompiles 73 crates, `track` 42, `item` 31, `processor` 27. Implementations are cheap to change and contracts are not, and that's the trade this whole design makes. It bites hardest at the start, while the contracts are still being worked out. So steps 0 to 4 are done with few crates and few hands, and the fan-out comes after the contracts have stopped moving.
2. **The typed-port processor graph is unproven.** daw-lite has a fixed chain with one kind of output (MIDI). Audio, MIDI, DMX and video flowing through one graph of `dyn` processors, with delay compensation, is the biggest piece here that nobody has built yet. It should be the first spike, before anything is built on it.
3. **Open item kinds trade a compile error for a run-time one.** Because `item` doesn't list its kinds, forgetting to register a kind's player or lane compiles fine and fails when a project uses it. A test in each assembly has to check that every kind has all its parts.
4. **The assemblies are where everyone meets.** `studio-engine` names 40 implementations. Every new feature edits it, and it recompiles on every implementation edit by design. If it holds generic code, all the code generation lands there and it gets slow. Keep it to construction and registration, behind `dyn`, and split it by area when it's unpleasant.
5. **Linking is the floor.** An edit that recompiles three crates still relinks a binary with everything in it. Two binaries, a fast linker and split debug info are the answer, and loading processors at run time is the escape hatch if that's not enough.
6. **About 200 crates.** Each one costs a manifest, a little fixed compile time, and attention. The generator and the check make that bearable, not free.
7. **`architect` is depended on by every contract.** A change to it, or to its macros, recompiles everything. It has to be pinned by tag and treated like `foundation`.
8. **Documents change shape.** Every kind stores itself in the shared document, and nothing here says how an old project opens after a kind's stored shape changes. That needs a rule (versioned kinds, migrate on open) before the second release, not the first.

What stays cheap whatever happens: moving a feature folder, renaming one, splitting an implementation in two, swapping one implementation for another, adding a kind of item or processor, adding a screen. None of those touches a contract, so none of them recompiles more than the assemblies and apps. What stays expensive is changing a foundation contract or `item`, which is why those get decided slowly and everything else doesn't have to be.

## To decide together

Decided: Frame and the app shell are their own repositories; folders are by feature; one engine, with the stage as its own program; REAPER is out.

Still open:

1. **Where track ids live.** `item` depends on `track` for the id, which makes `track` recompile 42 crates. A tiny `ids` contract would cut that roughly in half and make `ids` the crate nobody may touch. Which is worse?
2. **How finely to split sound.** One crate per family (`reverb`), or per algorithm (`reverb-plate`, `reverb-hall`)? Per family is 16 folders; per algorithm is nearer 60.
3. **Loading processors at run time.** If each effect also builds as a plug-in the engine loads, editing a reverb recompiles the reverb and nothing else, with no relink. Worth it for the edit loop, or more machinery than it saves?
4. **Play rate.** The plan puts the rate on `item` (any kind can be stretched in time) and the audio work behind the `stretch` contract. Is rate a property of every item, or only of audio and video?
5. **Setlists and songs** are in the shell's repository in this plan. The engine still has to open "the next song". Is that the shell handing the engine a project, or does the engine know what a setlist is?

## What this doesn't fix

- **Link time.** Each binary still links everything it uses. Two binaries and a fast linker are the answer, not the graph.
- **Contracts are still wide.** `time` recompiles 76 crates and `track` 45. That's what being depended on means. The defence is that they're small and rarely change.
- **A macro crate is the widest of all.** Editing `architect-macros` recompiles every crate that uses a macro (measured in daw-lite: 13 of 20).
- **More crates is more manifests.** 121 here, and about 200 once every effect and instrument is listed. The generator and the layout check are what make that bearable.
