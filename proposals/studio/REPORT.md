# Studio rewrite: the report

Kept current by the orchestrator. Last updated: 2026-12-01, 09:30 UTC: the new engine matches old Studio as it opens a session in 5 of 7 reference sessions once one old fault is accounted for; the app records; 64 of 640 action names are unserved, 42 of them a window's view state.

## Where things stand

`rewrite` (`d69c893d1`) is 367 crates. **The parity list has been walked (2026-12-01): 4 of 94 rows done, 81 partly, 1 rebuilt new and partly, 5 not started, 3 not carried** (`PARITY.md`, detail per row in `parity/walk.md`). Most rows are built and tested in the new place but their check names old test suites that have not been ported, or a reference against the old engine; closing a row is mostly porting named tests. The swap has not happened and its gate is not met.

| Measure | Now |
|---|---|
| Reference renders against the old engine (`just reference`, run by me on every engine merge) | the file alone: **7 of 7 null**; old Studio's template applied, guide muted: **4 of 7**; as old Studio opens a session, true distance: **0 of 7** (-21 to -30 dBFS: the guide sounds old Studio played one frame early); the same with that early placement reproduced: **5 of 7** |
| Old engine's actions and tools covered by a contract (`ACTION-COVERAGE.md`) | 342 of 375 covered, 5 missing (account organisation), 28 not carried |
| Action names served (`ACTION-SERVED.md`, generated from the dispatch) | of 640: 385 applied to the document (173 also heard or seen), 191 served by an engine part, **64 not served**: a window's view state 42, the editing planner's written part 8, media streaming 5, video capture 5, four singles |
| The full test suite (`TESTS.md`, generated; `just tests-md`) | at `84eb636`: 308 packages, 9,022 passed, 1 failed (the sampler's centre pan is not equal-power to 1e-6), 198 ignored, each with a reason; every package builds alone (`just each-alone`) |
| The app on a screen | Linux, in an isolated headless session: text, strips, two people on one project, the progress bar, screensets with no tab rows (screenshots in `apps/studio/docs/shots`). macOS: builds, its tests pass, it ran; nobody has looked at what it draws |
| Format and lints | `cargo fmt --check` fails in about 1,290 files; clippy `-D warnings` has findings in old and moved code. One tree-wide pass is owed, at a moment with no branches open |

**The two sessions that still differ from old Studio as it opens them**, with the early placement reproduced: drum-kit (-37 dBFS, the first kick's first milliseconds: the old kick Room was still ramping from its saved 50% mix to 100%, so the dry kick leaked through) and Waltz (-5 dBFS: the old render learned the pitch returns' latency a block late and shifted the rest of the song; and its Verb Long is 1.2 dB louder with a longer tail, cause in the old plug-in's layer, not found). Both are old-engine start-up faults that are written down, not copied. The one-frame-early guide sounds (old Studio's `floor` over float error at its 1,024-frame block starts) are reproduced only inside the comparison, never in a project.

**What a person can do today:** open a REAPER project or a session folder; prepare it with the golden template (bus layout, levels, processing, the guide; a chart beside the session laid over it); play with sends, effects, instruments, automation, hosted CLAP plug-ins; record audio and MIDI into takes and lanes; comp; edit with the general editing tools; render and measure; save a readable `.session`; keep history, checkpoints and backups; run a set from plain setlist files; light a show evaluated live; use a control surface and MIDI clock; work two people on one project.

**Merged since the last update** (each gated on `cargo check --workspace --all-targets`, `cargo xtask layout`, the tests of what the merge touched and `just reference`, on Linux): the full test pass; MIDI devices, a control-surface host, the transport link (fixed for ALSA on Linux after five virtual-port tests failed here); a real CLAP host with test plug-ins built in the tree; sends in the graph, latency that changes while playing, tempo reaching a block, no allocation on the audio thread under load, the gate's key input, FTS Unison; per-strip levels, sample-accurate automation, a device-input node, live taps; the recorder; the app's record and arm buttons, MIDI in, meters; the guide; the chart on prepare; the session host, rooms, the set player; presets, device settings, the jobs board, the performance meter, the chart reader; the view bench (a one-line edit in the arrangement view rebuilds it in 5.0 s, 2.9 s with `just bench`) and arrangement gestures.

**Running now (two, both on Macs):** media: compressed formats, streaming from disk, peaks and waveforms in the arrangement (airlock, `rw/media`); the chart as MIDI both ways, and the editing leftovers (voyager, `rw/chart-midi`). thebattleship is idle on purpose: it was overloaded (load average 50 to 60 on 32 cores; builds waiting minutes for a compile slot).

**The dev drive (2026-12-01).** It reached 99% and a worker's link failed. Freed, by explicit lists and with your word for each kind: build output of 44 finished rewrite worktrees, of 17 idle Drive worktrees (the checkouts kept: five hold unpushed commits), and the trash folder: from 34 GB free to 325 GB; 185 GB now. The build cache store is about 885 GB of the 1.86 TB drive (its limit is 930 GiB in `/etc/kache/config.toml`); I have not touched it; lowering that limit is the real lever and is yours. `fts-dev` holds no build output; its 129 GiB `media` may be the only copy of one project (Crescendum: its source folder is gone) and is kept.

**Waiting on you:**
- The telemetry port: 4318 is held by a game's `wineserver` on thebattleship, so nothing exported there reaches the collector. Which port, and whether I change only the rewrite's default or the host's collector too.
- A new architect `lean` tag for the state-read fix (the rewrite pins it by rev `d885d405`, branch `lean-transport-fix`).
- `auth-client` cannot build on Apple Silicon (its tree reaches a JIT crate that needs a nightly compiler); the cause is in the auth repository. Signing in through auth is unavailable on those Macs until then; the local account works.
- VST3 and AU hosting: which VST3 binding to use; whether the app is signed or sandboxed for AUv3.
- Someone to look at the app's window on a Mac.
- Real REAPER projects that use: pan modes, width, dual pan, group names, item lock and notes, take markers, pooled MIDI, several lanes playing, fade shapes: no file in the tree varies them, so they are unverified.

**Merged since (`rewrite` at `69cf0da48`, 360 crates):** media (compressed formats, streaming, waveforms), the chart as MIDI, video, the signal view, and item stretch: audio items at a rate other than 1, pitch-shifted, reversed, looped and stretch-marked now play (kept pitch and pitch shift through the phase vocoder, no latency to compensate); a fault in `stretch-dsp` fixed (its read position stayed put when the ratio changed). Four old-Studio faults here are written down, not copied (a stretch marker's slope ignored; reversed items played forwards; kept-pitch rate played as varispeed; pitch shift changing timing). Reference tables unchanged. **Still missing there:** item envelopes are not heard; a reversed take does not import from REAPER (its SECTION source is not read); reversed and looping items load whole instead of streaming; three allocation tests in `studio-engine` fail on macOS and pass on Linux. All four are the next round on voyager (`rw/item-envelopes`).

**Notation on MIDI notes: merged (`rewrite` at `37b664ee9`, 362 crates).** A note carries an optional spelling and notation events; notation can also sit at a place in the item; six actions, stored, undone, in the `.session` text and the action table. One `spelling` crate decides how a pitch is written everywhere (explicit, chord tone, the region's choice, the key signature; transposition respells by interval): the chart, the engraver, the key names and the MIDI import all use it. REAPER's notation events import onto the item's own notation, unknown words kept as custom events. The chart item is now this notated MIDI, and the engine's chart reads it (my integration). Proved on your charts with `just charts`: all 15 charts that exist round-trip (Merry and Bright has five songs with a chart; Feliz Navidad, Last Christmas and Rockin' Around have none). **Not there:** repeat signs, voltas and codas, more than one lyric lane in a section, figured bass (none of your charts use them); REAPER's displayed-spelling form is unconfirmed without a file REAPER saved; the served table calls the six notation actions "heard or seen" though no view draws notation yet. One thing in your chart M4: a `->86` alone on a line after the outro's last bar lands on no bar.

**Arrangement interactions (you, 2026-12-01, night):** every mouse and tool interaction gets its own small GIF: marquee selection of items; time selection; razor selection (ctrl-drag, shift+ctrl adds, drag moves, option while dragging copies); the rest listed from the view's gesture table. With the showcase worker.

**The showcase, round 1: merged (`rewrite` at `3225e2c9a`, 364 crates).** Scripts as data drive real windows headless on a stepped clock and write GIFs and PNGs (`just showcase`, `just shot`, `just gallery`, `just interactions`); the outputs are in `docs/showcase` and the README shows them. One view as one shot takes about 5 s after an edit (the worker's figure). Stills taken in three themes: TCP, Arrangement, Arrangement with comping lanes, Mixer, Transport and progress, Three people on one project; not yet: with automation, with tempo and time-signature changes (no fixtures), MIDI editor (no view). **Arrangement gestures: 8 of 25 done** (`docs/showcase/interactions/README.md` lists each with why not): done are time selection in the lanes, item move (also across tracks), item select, split, snap off while dragging, seek, zoom; not yet are marquee, ctrl+click add, time selection in the ruler, all four razor gestures, copy-drag, trims, fades, scroll, track reorder, envelope points, comp swipe. What I saw in the arrangement still: tracks, panel controls, regions and items draw; items are plain grey blocks with no waveforms and no track colours yet, and the three themes do not differ yet (theme packs are still on airlock). Round 2 is running on the same worker: your three selection kinds first, then item handles, lanes, waveforms and colours. The MIDI editor view is not started and will be its own task.

**Themes, round 1: merged (`rewrite` at `958c3ddaa`, 365 crates).** One typed look for the whole app, read from a theme pack (readable files) and switched while the app runs (`workspace.set_theme`); the FTS pack is in the tree (`features/ui/themes/fts`) and is the default; an audit checks a pack (contrast, colours told apart, meter zones). Hard-coded colours in the views in scope went from 167 to 57 (the worker's count); the plug-in control kits are untouched. **Not true yet:** the Ableton and Pro Tools packs are pinned by commit in `scripts/themes.sh`, but those commits were never pushed (the repositories were archived), so `just themes` fails. I un-archived `studio-ableton-theme` and `studio-protools-theme`; the worker pushed each pack to a `from-studio` branch. **Now true (`rewrite` at `55b5f86ca`):** the script had the organisation misspelt (`FastTrackStudio`); corrected, `just themes` fetches both packs at their pins from a fresh folder on thebattleship with no credentials, and all four themes (Ableton dark and light, Pro Tools dark and classic) pass the audit. The showcase's three themes still draw the same look; making them real is round 2 (airlock, `rw/themes-2`), with each theme repository's README gallery made by the showcase tool. The MIDI editor view, made new, is running on thebattleship (`rw/midi-editor`).

**Themes, round 2: merged (`rewrite` at `b428ffe3f`).** The showcase's themes are real packs: I took the arrangement shot in the Ableton theme and it draws Ableton's look. A pack's gallery and README are made by the showcase tool (`just theme-gallery <pack>`, `daw-theme readme`): hero image, then TCP, Arrangement, Mixer, MIDI editor, Transport, with "not yet" lines for the MIDI editor, automation and tempo changes. Both theme repositories carry this on `from-studio` (pins `31c9211af010` and `6b10bf8694b1`; fetched here from a fresh folder; tests pass with the packs present). Hard-coded colours in scope: 281 to 118 (the worker's count; most of the rest is the REAPER palette data). Five automation-mode tokens added to the theme spec. **Reported, not yet checked by me:** the gesture clips draw the window's body black in every frame; passed to the showcase worker to confirm, fix and test. The themes thread is settled.

**Merged since (`rewrite` at `98cb2de1e`, 367 crates):**
- **Item envelopes** (voyager): volume, pan, mute, pitch and take volume envelopes are heard; a reversed take imports from REAPER (SECTION source: start, length, reverse; the fixture is hand-written and unverified against a file REAPER saved); reversed and looping items stream; the three allocation tests that failed only on macOS are fixed at the cause (std's mutex on macOS allocates on its first lock: the engine's two locks are now warmed on the control side; tests unchanged). 430 tests passed on Linux; reference tables unchanged. The worker's own report for this round has not arrived (I merged from the branch); asked for.
- **The MIDI editor view, made new** (thebattleship): a piano roll with keys, ruler, grid, velocity lane and a controller lane; note names by the spelling rule (I looked at the shot: Bb, Ab, Eb in the key of Eb); a "MIDI" screenset in the app with the arrangement above the editor; its gallery shot in every theme; its gestures page says 34 of 34 done (`docs/showcase/interactions/midi-editor`), which I have not gone through clip by clip. 260 tests passed. Its report has not arrived either.
Running: showcase round 2 (thebattleship); `fx-chain` → `signal` on the engine side and the sampler's pan test (voyager, `rw/signal-engine`).

**The showcase, round 2: merged (`rewrite` at `3992c71bf`).** Arrangement gestures: **27 of 27 done** (was 8 of 25), each a clip and a test: marquee selection (shift adds), ctrl+click adds, time selection in the ruler and in the lanes, razor areas (ctrl+drag; shift+ctrl adds; dragging one moves what is in it, items split at its edges; alt while dragging copies), item copy, trims, fades and crossfades, wheel scroll, track reorder, take lanes and comp swipe, envelope points and lane resize; tempo and key bands under the markers. Bindings are data. Razor areas are each person's presence (not document state), shown to the others. The reported black clips were real (the clip's window had no size) and are fixed, with a test that a frame shows the item. The three-client clip now has the Ableton-theme client editing notes in the MIDI editor. Long renders use a faster build (the 15 s three-window clip in 6.5 s, was 33 s). 328 tests passed. **The two scripts still have failing steps, shown as failures in the clips: `everything` 15, `three-clients` 6**: items still read "Offline" (no generated-audio fixture), no track colours, no chord lane, no file drag-in, recording from the UI (the record key is bound to redo; arming in the panel does not arm the recorder), the drums template picker, loop record, hit-analysis and best-comp buttons, quantise, slip a take, track selection by clicking its panel. In the MIDI editor, Delete with a note selected deletes the whole item. All of that is round 3 (running, `rw/showcase-3`). The MIDI editor thread is settled.

**The engine plays `signal` (merged, `rewrite` at `d69c893d1`).** The engine and the project graph build a track's processing from the project's signal chains; `apps/studio-engine` no longer depends on `fx-chain`; an old description still plays through the mapping. 266 tests passed; all four reference tables unchanged. **`fx-chain` is not gone:** 19 crates on the project and view side still depend on it (the document, `.session` text, import, automation, snapshots, templates, the action table, the mixer, timeline and signal views): removing it there waits until the showcase worker is out of the view crates. The one failing test of the full pass is settled: the sampler's pan law is right (old Studio had replaced equal-power with a balance law, null-tested against Kontakt); the stale test now holds that law. **Now running on voyager: the parity walk** (`parity-walk` on the guide repository): every one of the 94 rows marked done, partly, not started or not carried, "done" only with a test or table someone can run.

**The parity walk's ten gaps for "open a real project, play it, two windows edit together"** (voyager's judgment; mine where noted): 1. the gate's app test is not one run (open, play through the null device, playhead and audio asserted, second window, edit seen): today separate tests; 2. the old transport tests are not ported (the 1-in-20 fault itself is fixed: my correction); 3. old `.session` formats do not open and there is no migration test; 4. opened projects do not sound as old Studio opens them (0 of 7; 5 of 7 with the early guide placement; 4 of 7 prepared); 5. about 90 old graph render, render-ahead and latency tests not ported; render-ahead and several threads not built; 6. two windows in two processes have no safe way into an engine (only the loopback relay: no token, socket or launcher); 7. sync is not held to its old tests (`live-doc` 0 of 15, `session-sync` 0 of 28); 8. 20 timeline actions (selection, razor, zoom, snap) not served, so windows cannot share them; 9. no RPP writer; other DAW formats convert only to RPP text; 10. VST3 not hosted, FTS CLAP extensions not served, no FTS effect ships as a plug-in. **Found while walking, not yet fixed:** three `rpp` tests read a personal file in `~/Downloads` and skip silently elsewhere; one Pro Tools round-trip test fails where the converter is installed; exact-hash tests in `reverb-dsp` (1) and `signal-dsp` (5) fail on macOS; the effects' parameter round-trip tests run only with a non-default feature, so no default run includes them; the mic and reverb IR checks pass without testing when their data is missing; the mixer strip's fine drag now moves a tenth as far (old Studio defined it and never used it).

**The showcase, round 3: merged (`rewrite` at `32c532ff3`).** Both scripts run with no failed step, every step through the UI (the worker's counts: `everything` 64 of 64, `three-clients` 29 of 29; I did not re-run the long renders). What I saw in the arrangement still: tracks coloured by the template's rules, items in their track's colour with waveforms, MIDI items showing notes, a template row (Drums, Bass, Guitars, Keys, Vocals), tempo, key and chord bands. Added: recording from the UI (`r` records, loop record over a time selection, an armed track with no input records the first input), a media browser to drag files from, a template browser, comping and take slip from the track panel, the Hits and Best comp buttons, quantise on the served action, clicking a panel selects the track, a renamed track takes its new name's colour (the engine; a hand-chosen colour is kept), the mixer's fader and pan as one edit on release. 482 tests passed; reference tables unchanged. **Known limits:** the chart's chords are timed by the chart's own tempo, not the tempo map; two chords in one measure share the bar evenly; another person's edit landing in the same frame counts as a change for this person's step. `docs/showcase` is 7.9 MB.
**The dev drive** reached 7.6 GB free again; I deleted the build output of six finished, merged worktrees (effects-realtime, signal-swap, midi-notation, device-hosts-linux, midi-editor, view-bench; each checked merged, clean, nothing running): 217 GB free. The cache store is still the real lever.
**Running now:** the chart view and chart editing, made new, with its showcase (thebattleship, `rw/showcase-4`); `fx-chain` out of the 19 project and view crates (airlock, `rw/fx-chain-out`); the old test suites and the walk's finds (voyager, `rw/old-tests`).

**Old Studio's test suites ported (merged, `rewrite` at `24bc291ea`).** 163 old tests brought across under their old names, none dropped: transport (29), the graph's render, latency, parallel, sleep and render-ahead suites (91), sync (43). Run by me on Linux across the 17 touched crates: **1,155 passed, 5 failed, 98 ignored** (ignored = a feature not built: render-ahead, rendering on several threads, plug-in sleep, the locate declick, varispeed, cancel a seek, large seeds in parts, the presence throttle, the lineage check). The five failures are left failing on purpose; each is a real fault the old tests found: **renders and listens play hosted plug-ins dry** (the mixdown's copy has no plug-in host); **one plug-in panic while building its node breaks every later edit**; **a shallow copy of a project cannot seed a newcomer** (two tests); a real-time render is not the offline render sample for sample. Smaller: the transport bar's Forward button does nothing; a key send is muted under solo; a render job reports 0 of 0; two people can get the same colour. The walk's finds are fixed (no test reads a personal file; skips are visible; the effects' parameter tests are in the default run; macOS hash differences compared against reference renders). No parity row moved to done yet: still 4 of 94. **Voyager is now fixing those faults** (`rw/engine-faults`).

**`fx-chain` is gone (merged, `rewrite` at `5d3f58d01`, 366 crates).** Signal chains are the document's one stored form; a project, a `.session` text or a saved history written with the old slot form still opens and replays through a tested mapping. Run by me on Linux: 821 passed across the 23 touched crates (the only failures the five known engine-fault tests), all four reference tables unchanged (the import and the golden template's output did not move), no picture retaken. I looked at the `fx-chain` crate (3 files, no dependents by `cargo tree`) and removed it with its workspace line; `effect-chains` stays. **Now on airlock:** opening old Studio's saved sessions as an import with a migration test (`rw/old-sessions`), the walk's gap 3.

**The chart and chart editing: merged (`rewrite` at `00f5aa48a`, 369 crates).** A `chart` contract (the chart page and nine edits, each with its rule), `chart-editing` (each edit made to the chart item's notated MIDI as one step), and a chart view made new: bars laid out for the screen (two a row on a phone, four on a tablet) rather than the engraver's page, showing rhythm, pushes, rests, key, tempo and meter changes, repeats and lyrics; it follows playback; pressing a bar seeks. The same edit results from the chart view, the arrangement's chord band and a named action (tested equal). "Charts" (chart over arrangement) and "Music Stand" (chart alone) screensets. Showcase: a made-up song, shots at tablet and phone sizes, a `chart` script (one person edits, another reads along on a phone-sized window), 10 of 10 chart gestures. I looked at "chart following playback": progress bar, transport, the playing bar lit, lyrics, the arrangement beneath. Chords are now timed by the tempo map and sit on their written beats; a count-in no longer shifts them. 596 tests passed; reference tables unchanged. **Limits:** a lyric line spanning several bars is edited bar by bar and removing a bar drops its words; a tempo change in the middle of a bar shifts that bar's chords slightly in the chord band; a written chart not laid out one bar per line refuses edits until its first edit turns it into MIDI. The first edit clears any written chart text: from then the MIDI is the chart.
**Running now:** Ignition (lighting on the timeline, a stage view fed by the live show engine, cue editing, its showcase) on thebattleship (`rw/showcase-5`); the engine faults on voyager; old sessions import on airlock.

**The arrangement view, themes and the showcase (you, 2026-12-01, evening).** One worker now owns the arrangement view, and its work is judged through a tool: scripted clients rendered offscreen by tests into GIFs and PNG stills. Wanted: three clients on one session opening the golden template, one on the Studio theme editing drums, one on the Ableton theme with the MIDI editor and the arrangement, one on the Pro Tools theme with arrangement and mixer, about 15 seconds, each seeing the others; and a script that walks every arrangement feature (three tracks created, named and coloured by the template's rules; mute, solo, volume and pan from the track panel; tempo points, time-signature changes, the key, a chord progression; an audio item dragged in and one recorded through a fake, fast recording service; the drums track template imported and four or five takes recorded; hit analysis, comping, take edits; volume and pan automation), also as one small GIF per step and stills of each main element (TCP, arrangement with automation, arrangement with comping, mixer, MIDI editor). A step the UI cannot do yet must fail loudly or be marked on screen as done by action: no faking. Running on `rw/showcase` (thebattleship).
**The showcase is the README's demo (you, same evening).** The tool is general: any view can be scripted. Order: the arrangement first; then the chart and chart editing; then Ignition (lighting); then the live Signal work. The repository's README shows the three-client collaboration clip at the top and a section per area, generated, never hand-made.
**Themes:** a theme covers the whole app (TCP, arrangement, mixer, MIDI editor); effect editors are not approached yet. The FTS theme lives in the monorepo; the Ableton and Pro Tools themes go back to their own repositories (`studio-ableton-theme`, `studio-protools-theme`: archived on 2026-11-26, to be un-archived, with the work on a `from-studio` branch, never `main`); each theme's README carries the full gallery, generated by the showcase tool. `studio-reaper-theme` and `studio-fts-theme`'s repository stay archived. Running on `rw/themes` (airlock).
**Notation on MIDI notes (you, same day):** a note can carry notation data and custom events, as REAPER's notation events do; spelling is kept (a Db stays a Db unless the theory there says C#); proved by round-tripping and engraving the whole Merry and Bright setlist and JT's Recital from the charts on this machine (read only, never committed). Running on `rw/midi-notation` (thebattleship).

**Lighting is evaluated in real time (you, 2026-12-02):** "I don't want to have to bake the entire lighting performance; it should be in real time." The show engine's first two rounds cooked the whole show ahead of time; that design is out. Each DMX frame is computed when due from the show as it is, allocating nothing; an edit is in the next frame. Part 2 (`rw/show-engine-2`) is therefore **not merged**: its "edit reaches the lights within a second" test also failed on the Linux machine (over 60 s, three times of three, under load). Being reworked on airlock. Settled by the worker meanwhile: the mini gobo head's blue on DMX byte 71 is right (the fixture document is from the manufacturer's manual and three other sources; the old table had guessed).

**The app's window (you, 2026-12-02):** the layout comes from app-shell's docking and screensets; no row of tabs above the panels. Running on `rw/window-layout`.

**What is not ported, and stays that way (you, 2026-12-02):** most of the screens and tools still in old Studio are not ported: a better version gets built instead. Named: the painted mixer is left for now (the console mixer is the mixer); the arrangement view's old support code is to be rewritten, not moved ("much of that is outdated and bad"); the MIDI editor is to be made new and better. **Wanted from the old code:** the progress bar component (song and section progress; running on `rw/progress-bar`), and **the full golden template** (the whole instrument vocabulary, bus layout, levels, routing and processing, applied on open as an explicit choice; running on `rw/golden-template`, measured against the old engine with prepare on). So "about half the lines are across" is no longer the measure of progress: the measure is the served table, the reference sets, and what the app does on a screen.

**Setlists, songs and accounts, decided by you (2026-12-01, late):** setlists and songs are plain files in folders. They do live in Drive, but only because the configured folders are put inside Drive's synced folder: Studio depends on no `drive-*` crate, works on any file system, and a library folder can be moved or opened anywhere. Accounts come from the auth repository, behind an `account` contract, with a local single-person implementation so Studio opens and plays with no account and no network. Running on `rw/setlists`.

**Since then, merged (`rewrite` at `2089649`, 278 crates: 84 contracts, 36 implementations):** every effect family the reverb way (parameter contract, `-engine`, view on the contract, a registry line), with the sampler, synth and amp models; the studio app seen on a screen in an isolated headless session (screenshots in `apps/studio/docs/shots`; I looked at two: text renders, four strips, two windows on one project, a mute shown in both, the other person's pointer labelled), the engine as a sync peer, a loopback carrier, the default key profile; `architect-input`, the last old-architect piece, is gone. Behaviour changes from the effects work: `fts:reverb` opens on a concert hall (was a plate); the delay's Tone maps 0-1 to 500 Hz-20 kHz (the old plug-in wrote it as hertz, a bug). Removed with `architect-input`: the vim-mode default keymap and mouse-wheel bindings (the key-bindings contract has no place for them yet).

**The lost transport action** (about 1 in 20 sent to a fresh offline engine never applied) was fixed in architect's `lean-transport-fix` branch, which the rewrite pins; the paragraph that said it was being hunted was stale and misled the parity walk's gap 2.

**Running now (six):** on thebattleship: the effects' real-time gaps: latency that changes while playing, tempo reaching a block, no allocation or free on the audio thread, the trigger's MIDI out, one numbering for EQ (`rw/effects-realtime`); closing the last missing coverage rows and generating the served-or-not table (`rw/contracts-close`); the lost transport action (`rw/transport-flake`). On airlock: the show engine: DMX encoding, a preallocated cue player as a processor, the lighting item player, the lighting kind registered (`rw/show-engine`). On voyager: the editing engine, serving the `edit.*` actions over the moved algorithms (`rw/editing-engine`).

**Waiting, in order:** finishing `fx-chain` → `signal` in the project (stored and written beside it today; the engine still reads `fx-chain`); then the other engines the served table names: recorder, render service, a real plug-in host (CLAP), video decoder and player, media streaming, the guide and template (which the as-opened reference set needs).

**Lesson from this round:** parallel workers adding to one contract collide even when each is told to be additive (two `RecorderAction`s in `recording`; types moved into contracts under another worker's feet). Each shared contract now has one owner at a time.

**Contracts first (you, 2026-12-01):** finish every contract so the rest is implementation. "Finished" is measured: `reference/6985ad98f/ACTION-COVERAGE.md` (being generated) has no old action marked missing, and the views' "unavailable" list is empty.

**Decided by you on 2026-12-01 about what the contracts are:**
- **Comping does not depend on items.** `comping` depends on `time` only: lanes, comps, areas, the actions, and "which lane is chosen where". The project holds one per owner (a track, or an item: an item's takes are the same system). Each kind of content says how it is cut by the chosen segments, so MIDI, automation and lighting can be comped later.
- **MIDI is an item kind. Chord charts, the guide and the click are not item kinds: they are MIDI**, with chart-specific information stored in the session as data. The chart is reflected from the music (write a part, get the chart). The key track belongs to the charting side.
- **Video is an item kind** (reversed by you the same day): record straight into the session, light edits (trim, split, fades, crop, fit), and hand off to an editor by an edit list. Not a video editor. Running on `rw/video-item`, with a `video-device` contract.
- **Lighting is an item kind**, in the manner of myDMX 5's timeline: a show is visibly composed on the timeline. Read as: a lighting item is a container with its own lanes (per fixture group) holding clips that reference cues, looks and effects, with fades, speed and blend. The lighting worker builds it from the Daslight model already in the tree.
- **Item timebase as REAPER has it:** any item can keep its own ruler and tempo (project, track and item timebase; a MIDI item's own tempo).
- **Wanted:** groups and VCAs, render, mix snapshots, track templates, the engine contracts, the lighting contracts.

**What the views will still lack from the contracts** (the contracts worker's list; the next contracts task): a `take` contract (takes, lanes, comping); MIDI content; per-track marks and section kinds, song key; tempo edits that move markers; mixer groups and VCAs, width, solo modes, track colour, mix snapshots; automation items and what touch/latch/write do while playing; razor areas, the grid, ripple/crossfade/grouping/lock toggles, presence between people; slip, lock, snap offset, stretch markers. Known loose ends: `libm` should join `contract-allow` (two contracts carry a copied `powf`); the `rpp` reader returns regions in a varying order (the importer sorts; the reader isn't fixed); several contracts share the error word `no_such_track`, so an error read back from JSON names the first contract that has it; `architect-input` from the old architect commit is still in the lock through `key-bindings`.

**The gate, on your word (2026-11-30, evening): `cargo check` now, full checks later.** From `6e559c2` on, a merge is gated on `cargo check --workspace --all-targets` and `cargo xtask layout` only. The last full run (fmt, clippy, every test) was at `ff03006`: 5,481 passed, 0 failed, 132 ignored. **Never run in the new place:** the tests of everything merged since (instruments, control and its libraries, the UI kit and views). `cargo fmt --check` fails in about 60 files. A full pass over the whole tree is owed before anything is called done.

**Comparison with the old engine (`just reference`, run by me on the merged tree):**
- *Plain set* (old engine with `FTS_SESSION_PREPARE=0`: no guide, no template): **6 of 7 null**, difference peaks -138 to -199 dBFS (arrangements, chart-repeats, drum-kit, multitrack-click, same-name, Waltz). drum-kit began to null once the parent send was carried, and left the expected-to-fail list. markers-only fails on length: the new song is 0 frames, the old is 12 s of silence to a marker (needs the song end from its markers).
- *As-opened set* (old engine's defaults): **0 of 7 null**, -4 to -8 dBFS (drum-kit +1.5), because the old engine adds its guide, its template's levels, buses and processing, and mutes the file's Click track. These wait on the guide, routing, effects and the template.
- The test now holds an explicit expected-to-fail list per set and fails if an unlisted session fails or a listed one passes; the worker saw it go red both ways.
- This is evidence for the item path of step 2 and PARITY rows 14 and G2; no row is marked done on it.

**Running now:** the project contracts the views need (thebattleship, `rw/project-contracts`); the UI kit part 2: plug-in shell, audio UI kit, Blitz patches (thebattleship, `rw/port-ui-kit-2`).

**Instruments, decided by you (2026-12-01).** Studio has no fixed instruments. It has a **sampler**, a **synth**, **processors**, and the **block engine** that composes them into a signal chain saved as block, module, layer and engine presets. So the keys, orchestra, fretted, drum-rig and guitar-rig code is **not carried** (PARITY rows 59, 60, 61 and the orchestra part of 62: about 26,000 lines by the inventory). Once the project contracts land, the sampler's hosting half moves across as it is, attached to the new graph engine and processor contract; the synth follows. **Row 56 settled (you, 2026-12-01):** the amp, cab and pedal models stay, as processors inside the generic system but kept apart from it: they are content, the system is the composer. Only the fixed guitar rig (its screen and fixed chain) is not carried. **One system for all processing:** the block system that builds instruments is the same one that processes audio on a track, so `fx-chain` stays a thin slot list for now and is folded into the block system's contract later. **Faces:** a few form factors are defined once; each processor defines its own face for the form factors it supports and lives beside its processor (`reverb-view`), so any chain can show any processor's face. The central guitar-rig faces crate and the one-crate `plugin-faces` are split up that way. **Rename (you, 2026-12-01):** "rig" becomes **signal**: it is Signal. The crates move to their own area `features/signal/` (`signal-model`, `signal-dsp`, `signal-grid`, `signal-support`, with macro-modulation and sound-tags), names only, saved formats untouched (running, `rw/signal-names`). `signal-model` takes the bare name `signal` when it is made a contract. Form factors are still to be listed by you. One merged crate belongs to the drum rig (`cradle-mix`, the Cradle mix reader); it stays until you say. The rig book needs the session store, which has no home yet. Also decided: the rewrite never depends on `architect-ui` or its relatives; what Studio used of it comes from the kit.

**The project on disk, decided by you (2026-11-30, evening).** A session is a folder. The CRDT history (`.session-history`: the Loro document, stored in Turso) is the source of truth, and every edit goes to it as it happens. Saving writes a readable, scriptable `.session` text file from it. A `.session` can be imported: its differences from the current state are applied to the history as changes. Not built yet; it starts once the project contracts land, so the format doesn't churn. Open points for the build: the text carries stable ids so an import is a diff and not delete-and-add; the export is complete and deterministic, so a `.session` alone can start a new history (losing only undo and branches); whether Turso is used embedded only (its cloud sync would be an outside service); the text syntax (Styx is the candidate).

**Running now:** the plain reference set and an honest reference test (thebattleship, `rw/reference-plain`); the project contracts the views need: tempo-map, marker, routing, mixer, fx-chain, automation, timeline (thebattleship, `rw/project-contracts`); control and the remaining libraries (thebattleship, `rw/port-control`); the UI kit and plug-in faces on Frame by rev (thebattleship, `rw/port-ui-kit`); instruments part 2 (airlock, `rw/port-instruments-2`).

**Step 2's worker decided, and you might not have:** an item's `offset` lives on `item`, not the audio kind; a kind's own fields are a field map on the item; positions are seconds until there is a tempo map; volume is linear gain and pan a balance law (not REAPER's pan law), folders don't sum yet; removing a track removes its items; a split inside a fade is refused; undo is per document copy, so every HTTP and MCP client counts as one person until sessions exist (step 3); the graph is rebuilt inside the assembly because `graph-engine` has no contract. Not built in step 2: loop, reverse, pitch, take envelopes, items at a play rate other than 1 (silent until `stretch`), compressed media, peaks, tempo, markers, routing, effects, automation.

**Decided by you on 2026-11-30 (afternoon):**
- Views sit with their feature (`features/project/mixer/mixer-view`), as the plan says; `features/ui/` holds only kit, navigator, performer. Views depend on contracts, never on an implementation, and port as they are apart from that redirection.
- A feature's bare name is its contract's (`reverb`); the rest are `reverb-dsp` (algorithms), `reverb-engine` (processor), `reverb-view` (screen). `-params` and `-face` are gone. The dsp libraries are being renamed.
- Frame leaves the tree: `FastTrackStudios/frame` is un-archived and has branch `from-studio` (`fbc6c20`, one commit past its `main`: the repository already matched Studio's copy apart from one manifest line). 59 tests pass there. `main` and the tags are untouched; merging and tagging are yours. The rewrite will pin `frame = { git = ..., rev = "fbc6c2031d9ac84c8f79fa793b603306d3afa1e6", features = ["host-scene", "live", "theme"] }`. Frame's repository pins an older architect than Studio; that only matters to a user of `frame-architect`.
- app-shell is already its own repository; the rewrite pins the commit old Studio uses (`46a0d04`) until there is a tag.

**Open from the merged work:**
- The file readers return RPP text through `rpp::ReaperProject`; mapping that onto the new `track`/`item` contracts is step 2's. Pro Tools sessions with Omnisphere-family plug-ins no longer get the converted instrument until `plugin_bridge` is ported (its `convert` is now a parameter).
- Reference: block-size renders, the Unbreakable session and the `template.rpp` round trip are not made. `arrangements.wav` and `multitrack-click.wav` have the same hash; not yet explained.

**The stop, 14:24 to 17:10 UTC.** The step 2, file readers and reference workers all failed at 14:24 to 14:44 on the account's rate limit (`429 ... reset after 33h`, then `503 auth_unavailable` from the gateway). Nothing was lost: each left its work uncommitted in its worktree. You fixed sign-in at about 17:08; I resumed the same three threads, told to commit and push at every green point. Nothing ran for those three hours.

## Where everything is

| Thing | Where |
|---|---|
| This report, the parity files, guide changes | `Codys-Wright/rust-best-practices`, branch **`studio-rewrite`** (not `main`: see decision 1). On thebattleship: `/run/media/Development/wt/rust-best-practices-studio-rewrite` |
| The rewrite | `FastTrackStudios/studio`, branch **`rewrite`** (orphan, starts at `fbf640a`). On thebattleship: `/run/media/Development/studio/rewrite`. Workers use `rw/<task>` branches in worktrees under `/run/media/Development/wt/studio-rw-*` |
| Architect | `FastTrackStudios/architect`, branch **`lean`** (`694f52c`), tags **`lean-0.1.0`**, **`lean-0.1.1`**. On thebattleship: `/run/media/Development/architect-lean` |
| Today's Studio | untouched. Local checkout at `6985ad98f`; GitHub `main` is at `1dcad37` (it has moved on since the plan was measured) |

## Steps

| Step | State | Evidence |
|---|---|---|
| Publish architect (`lean`, tagged) | **done, verified** | `cargo test --workspace --all-features` in the lean checkout: 68 passed, 0 failed, 5 ignored. `git ls-remote` shows `refs/heads/lean` and `refs/tags/lean-0.1.0`; `main` unchanged at `7e36656` |
| One way to count lines | **done** | `proposals/studio/count.py`. On old Studio at `6985ad98f`: 1,361,314 non-test code lines, 218,700 test lines, 6,725 tests, 2,069,989 physical lines |
| 0. Workspace, layout check, generator, telemetry | **done, verified, merged into `rewrite` (`4a4a2c4`)** | I ran `just ci` in the worker's tree (fmt, clippy `-D warnings` all targets, 24 tests, `cargo xtask layout`): exit 0. The worker pasted both deliberate layout failures (a bad edge; an implementation over the three-crate bound). CI file is present but not relied on: the self-hosted pool refuses pushes to non-main branches while the repo is public |
| Spike: the typed-port processor graph | **done, verified, merged into `rewrite` (`9c9d985`, under `spikes/processor-graph/`)** | I re-ran: 87 tests passed, clippy `-D warnings` clean, `cargo xtask layout` passes (16 crates). Verdict in its `DESIGN.md`: the plan's design holds with corrections (below) |
| 1. Foundation contracts, graph engine, transport, metronome, devices, the engine over HTTP, MCP and a command line | **done, verified, merged into `rewrite` (`d9014e4`)** | I ran `just ci` on the worker's branch (151 tests) and again on the merged tree (4,204 passed, 0 failed, 94 ignored; layout: 46 crates). By hand, offline device on a free port: `engine play`, `seek 2`, `render --seconds 2`: status moved to 4.000 s, beat 8; the rendered file has clicks at frames 0, 24000, 48000, 72000 (120 bpm at 48 kHz, exact); `engine stats` lists graph, transport, metronome and outlet, none over budget |
| 2. Tracks, items, the audio item and its player, media, the project document (and moving the pin to `lean-0.1.1`) | in progress (1 worker, thebattleship, high effort) | not verified |
| Port: the project file readers (`rpp`, Ableton, Pro Tools, Logic, AAF, DAWproject) into `features/project/import/` | in progress (1 worker, thebattleship) | not verified |
| The old engine's reference renders of the six fixture sessions, and its action and MCP lists (gate items G1, G2) | in progress (1 worker, thebattleship): builds the old tree in a separate checkout | not verified |
| Architect `lean-0.1.1` and the guide's copy | **done, verified, tagged** (`lean` at `694f52c`, tag `lean-0.1.1`; architect `main` unchanged). The guide's copy is synced and merged into `studio-rewrite` | I re-ran: lean workspace 86 tests passed, clippy `-D warnings` clean; daw-lite on the synced copy 80 passed, 0 failed, `cargo xtask layout`: "26 crates, every rule holds". Studio's `rewrite` still pins `lean-0.1.0`; the pin moves after step 1 merges |
| Conformance tests in daw-lite | **done, verified, merged into `studio-rewrite`** | I re-ran in the dev shell: daw-lite 87 tests passed, 0 failed; clippy all targets clean; `cargo xtask layout` passes (26 crates); the docs excerpt test passes (160) |
| Parity inventory | **all 5 slices in and merged** (`parity/project.md`, `dsp.md`, `instruments.md`, `music-lighting.md`, `screens.md`) | each slice's line total re-counted by me with `count.py` and equal; the five sum to 1,361,313 of old Studio's 1,361,314 |
| `PARITY.md`: the list the swap is gated on | **written and merged**: 94 gated rows, 31 not carried, 7 gate items, 12 that need you. **0 of 94 done**; 7 in progress (music) | its line arithmetic adds to 1,361,313 of 1,361,314; `python3 build.py` still passes on the corrected plan |
| Port: music into `features/music/` and `apps/kf`, `apps/keyflow-lsp` | **moved, verified, merged into `rewrite` (`3680305`)**. Not a parity row closed: see below | I ran `just ci` at the branch head: exit 0; 2,664 tests passed, 0 failed, 75 ignored (every one ignored in the old code too); layout passes after the merge |
| Port: dsp algorithms into `features/dsp/` (`dsp-core`, `effect-stack`, 14 families), as libraries | **moved, verified, merged into `rewrite` (`f07b4c9`)** | I ran `just ci` on the branch: exit 0. Tests in these crates went from 212 in the tree today to 1,404, by restoring what `b79cf3475` deleted. The golden tests pass on Linux within the harness's tolerance; the worker reports they are not all bit-exact on x86_64 (they are on the Mac that recorded them) |
| Port: lighting libraries into `features/lighting/` | in progress (1 worker, airlock) | not verified |
| Reference baseline: the deleted dsp golden tests restored and run against the old code | **done on airlock (macOS); reported, not re-run by me** | Worker's run: all 50 restored golden tests pass at `6985ad98f`, bit for bit; all 206 golden files are read; 240 dsp tests pass. Branch `ref/dsp-goldens` on Studio (old code plus the restored tests), write-up `parity/dsp-reference-baseline.md`. The dsp port on thebattleship runs the same goldens on Linux, which is the independent check |
| 3 to 10 | not started, except the moves listed above | |

## Parity

The list is `proposals/studio/PARITY.md`: 94 gated feature rows. **0 are done.** Seven (the music rows) are in progress: moved and green, with their remaining checks named in the row. The table below is the short view; `PARITY.md` is the truth.

| Feature | Old lines | New lines | Tests | State |
|---|---|---|---|---|
| music: chord charts, keyflow language, engraver, lyrics, lyric alignment, finale import, `kf`, `keyflow-lsp` | about 110,600 moved | 94,753 | 2,667 written, 2,664 passing, 75 ignored as before | **moved and green; parity not yet shown** |
| dsp: `dsp-core`, `effect-stack`, reverb, eq, dynamics, delay, saturation, modulation, pitch, mic modelling, vocal leveling, drum trigger, alignment, analysis, multiband, transient | 68,608 | 63,942 (unadjusted for formatting) | 1,404 | **algorithms moved and green; processors, parameters, plug-ins and faces not started** |
| transport, metronome, graph engine, devices, the engine app | (new) | 2,856 | 133 | **built and verified as step 1; the old transport's own tests are not ported yet** |

About the music row, so it isn't read as more than it is:
- **The line drop is mostly formatting.** The rewrite formats at width 140 and old Studio at 100; the worker diffed the engraver and found the same files about 5,000 lines shorter from that alone. The code was moved, not simplified. Old and new must be formatted the same way before any "fewer lines" number means anything; until `count.py` does that, treat the new-lines column as unadjusted.
- **Why it isn't a closed parity row**: the inventory says the engraver needs goldens made from the old engraver before layout parity is more than "the old tests pass" (it has 5 image goldens); `orchestra` and `keyflow-annotate` (3,338 lines, 17 tests) wait for the instruments port; 5 tests and `kf`'s `.rpp` export wait for the REAPER file reader.
- Removed as dead, with evidence: 893 never-compiled lines in `keyflow-proto`, the unused `rpc` traits, the re-export facade. `chord-chart` is a library, not a contract, until its model is split from its lexer.

Counted with `python3 proposals/studio/count.py <dir>` (the `code` column: non-blank, non-comment Rust lines outside tests).

### What the first inventory found (dsp, plug-ins, plug-in faces: 52 crates, 227,856 lines)

Full list: `proposals/studio/parity/dsp.md`. Three things you should know before anything else:

1. **Most of this slice's tests were deleted on 2026-10-24** by commit `b79cf3475` ("cut tests to core"): 2,316 tests then, 413 now. They are all in git history. The parity check for the effects is mostly "restore them and make them pass in the new place".
2. **206 golden reference renders are still in the tree and no test reads them.** A worker on airlock is restoring the tests that read them and running them against the old code, without changing a tolerance or a golden, so we know the "before".
3. **The "far fewer lines" claim is weak for this slice.** `plugin-faces` (84,541 lines) is not repeated code: measured, 0.5% of it is duplicated functions; it is hand-made vector art, and 62,014 of its lines are guitar-rig faces. The inventory's honest estimate for the slice is about 190,000 lines from 227,856 (17% smaller), from removing the four separate wrappers around the same 15 effects. The big savings, if they exist, are elsewhere.

Also found: the `fts-model-*` crates and the bundled plug-in shells claim the same CLAP and VST3 ids, so a saved project's plug-in id is ambiguous today; the mic-modelling reference test passes silently when its private capture files are missing.

### What the instruments inventory found (32 crates, 167,496 lines)

Full list: `proposals/studio/parity/instruments.md`.

1. **Estimate: about 91,000 lines from 167,496.** But 34,700 of that drop is code that is simply not carried (20,000 of a legacy signal stack no app reaches, 14,700 of unused generated code). On code that is really ported, the estimate is 132,800 to 91,000, about 31% smaller. Estimates, not measurements.
2. **"Port the tests first" mostly finds nothing to port.** Of 341 tests, 138 are not compiled; the guitar rig has 2 tests; keys, drums and synth have none; about 1,050 were deleted on 2026-10-24. The Kontakt comparisons are Python scripts with no pass threshold (strings measured at -38.7 dB against a -60 dB target).
3. **The Kontakt null rows cannot close tonight.** Making Kontakt references needs voyager's REAPER and Kontakt by hand. The libraries are on `/run/media/AudioHaven` (thebattleship only).
4. **The plan's `processor` has no lookahead**, and the orchestral legato needs it. Sent to the worker spiking the processor graph, with two more findings (a cue player needs an audio input; a rig is a graph inside a node).
5. **Rig songs and setlists collide with the decision that setlists live in the shell.** Each rig has its own profiles, songs, parts and setlists today.

### What the music and lighting inventory found (29 crates, 152,949 lines)

Full list: `proposals/studio/parity/music-lighting.md`.

1. **Keyflow is ported, not depended on by tag.** The separate keyflow repository is archived and older; Studio's copy is the truth.
2. **"The stage only watches" is not true of today's code.** The show is evaluated inside `ignition-viz`, and only viz sends DMX. Moving cue playback into the engine is new work, not a port. The stage also needs fixture profiles, venue geometry and screen video, not only DMX and the patch.
3. **The lighting spec is a ready-made parity list**: 491 numbered requirements, 461 with a test. The rewrite should keep the ids.
4. **The engraver's 940 tests protect less than the number suggests**: 5 image goldens and no layout snapshots. Goldens have to be made from the old engraver before it is ported, or parity is judgement.
5. `dmx-usb` has no old code (it is new and should not gate the swap); Daslight support is mostly export, not import; the click and spoken guide exists three times and the one that plays has one test.

### What the screens, control, adapters and Frame inventory found (95 crates, 550,323 lines)

Full list: `proposals/studio/parity/screens.md` (with every MCP tool, CLI command and key profile by name).

1. **191,000 of these lines don't come along**: Frame 90,693, shell code 18,059, REAPER 81,993, dead 386. Of the rest, 96,440 are ports, 31,684 a vendored renderer fork, and 212,896 are views marked "rewrite", estimated at 60,000 to 70,000 new lines, plus or minus 30%.
2. **Step 3 is blocked as planned: there is nothing to pin.** Frame's repository is archived and older than the copy in Studio's tree; Studio pins app-shell at an untagged commit; and "the shell" with setlists, songs and accounts doesn't exist as a repository (the window is app-shell's, setlists and songs are Drive's plus 26,000 lines in `apps/studio`, accounts are auth's). See "Blocked on you".
3. **"REAPER is out" would take three needed things with it**: the only code that converts Ableton, Pro Tools, AAF and DAWproject files into a project; the 64 key-profile files (537 bindings); and the arrangement's action-id table. They move to `project/import` and `control/key-bindings` before the REAPER crates are dropped.
4. **Import is bigger than the plan says**: Ableton, Pro Tools, Logic and AAF readers, about 17,000 lines with their fixtures.
5. **Nothing pins the program-facing surface**: 39 MCP tools and about 580 action names, with no golden list. The rewrite needs a dump from the old app checked in before screens are rebuilt.
6. The file-format test suites were also deleted on 2026-10-24, and the MIDI editor's 1,041 tests never came into the monorepo. iOS is a platform today and the plan has no iOS app. OSC doesn't exist today, so it is new, not parity.

### What the project, engine and session inventory found (262,689 lines, plus the repository's tools)

Full list: `proposals/studio/parity/project.md` (78 feature rows, and today's action ids for a golden list).

1. **The engine does know about setlists today.** Several songs play on one output and the next starts on its exact sample. So the default "the shell hands the engine a project" is not enough: the engine must at least accept a queued next project and hand over on the sample. Changed default, see decisions.
2. **26 behaviours have no folder in the plan**, among them: mix snapshots and blind A/B, agent listening and measurement, the render worker process, the phones bus, key and transposition, the vocal leveler's editing side, RPP export, VST3 hosting, engine extensions, per-project key/value state, checkpoints and autosave, and the engine running in the browser. `PARITY.md` gives each a row.
3. **Every project contract is wider than the plan says** (tracks carry lanes, comps, ten kinds of group, record arm, monitoring; automation has eleven envelope types; the MIDI item has 54 edit methods).
4. **There is no one-shot render command in the old engine.** A reference render means building the old tree in a separate checkout, starting it headless and calling `MIX_RENDER` over MCP. The recipe is written down; no reference render has been made yet.
5. Saved documents already have versions on users' disks (schema 4 engine documents, three older `.session` generations), so migration is needed for the first release, not the second. About 40 tests today pass by returning early when a file or plug-in is missing.

### Across all five slices

| Slice | Old code lines | Estimated after | Of which simply not carried |
|---|---|---|---|
| dsp, plug-ins, faces | 227,856 | about 190,000 | small |
| instruments | 167,496 | about 91,000 | 34,700 |
| music, lighting | 152,949 | about 146,000 (ported nearly as is) | about 6,300 |
| screens, control, adapters, frame | 550,323 | about 190,000 to 230,000 | about 191,000 (Frame, shell, REAPER) |
| project, engine, session, apps | 262,689 | see `parity/project.md` (per-feature estimates) | small |

So for 1.10 million of the 1.36 million lines, the estimate is roughly 620,000 to 660,000. About 230,000 of that drop is code that leaves (Frame, the shell, REAPER, dead code), not code made smaller. Since your message at 12:45 these are no longer targets.

## Recompile numbers

`cargo xtask layout --rebuilds` on `rewrite` at `4a4a2c4` (6 crates, 441 non-test lines):

```text
   3  contract  time
   2  impl      system-clock
   1  assembly  studio-engine
   1  library   telemetry
   0  app       engine
   0  tool      xtask
```

(That was step 0. `rewrite` now has 46 crates; the current table is `cargo xtask layout --rebuilds` there, and the widest are `time` and `processor` at 17 and 15 before the ports were merged.)

Measured by a real edit, not `touch` (under kache a touch is a restore): editing `system-clock` recompiled itself, `studio-engine` and `engine`, in 0.30 s.

### What the spike proved, and what it didn't

Measured on thebattleship with other builds running (`cd spikes/processor-graph && cargo bench -p graph-assembly`):

| | |
|---|---|
| The graph's own cost | about **110 ns per processor per block** at 64 frames, 240 ns at 512 (a hand-written fixed chain: 5 ns). 100 processors at 64 frames use 0.85% of the block; 1,000 use 8.8% |
| Typed ports | audio, MIDI, DMX and video in one graph on one clock; a wrong connection is refused as a value when the graph is built |
| Delay compensation | parallel paths align to the sample (impulse test); MIDI, DMX and video events are shifted too |
| No allocation | the whole graph under `assert_no_alloc` while another thread adds, removes and reconnects processors |
| Lookahead | it is declared latency: a voice that starts before its note lands on time (found by the inventory, built in the spike) |
| A rig | one processor that owns its chain (`rig-engine`), not a graph inside the graph |

Corrections to the plan: graph changes cross to the real-time thread as a boxed change in a queue with a queue back for freeing, not as a `#[value]`; "one virtual call per processor" is really one plus one per port and connection.

**Still unproven** (from its `DESIGN.md`): latency that changes while running, channel counts per port (mono, surround), running across several threads, in-place buffers, hosting real plug-ins, the video frame pool, a real device at real-time priority.

## Performance baselines

In `PERF.md` on `rewrite`, with commands. Step 0, machine busy (load 23 to 38): first build 3 m 18 s; empty `target/` restored from kache 0.83 s; warm check 0.06 s; every test, warm, 0.27 s.

Step 1, machine busy (load 9 to 57), `cargo bench -p studio-engine --bench overhead` and the engine's own meters:

| | |
|---|---|
| The graph's cost per processor per block | 99 to 104 ns at 64 frames, 172 to 210 ns at 512 |
| Engine start, `main` to listening | 0.74 to 0.85 ms |
| Offline render of the click graph (debug build) | 608 to 662 times real time |
| Load of the whole click graph | 0.016% of the block, peak 0.37%, no block over budget |

## From you, during the night

- **12:45 UTC: "I don't need you to rewrite handmade vector stuff… simplify code where it makes sense and keep it where it doesn't make sense to go smaller… be resource and token efficient to get the whole port and have it succeed."** So from here: working code (algorithms, faces, parsers, effects) is **moved with its tests, unchanged** apart from imports and the new crate edges. Lines come out only where they are wiring, facades, duplicate wrappers or dead code. The size estimates above stop being a target; a complete, passing port is the target. Ports run at medium effort with narrow briefs.
- **12:50 UTC: "let's not wait on CI, let's just get this all done locally."** So the gate for merging into `rewrite` is local: fmt, clippy with `-D warnings` on all targets, every test, and `cargo xtask layout`, run by the worker and run again by me before the merge. The CI workflow stays in the branch but nobody waits for it. **This changes item 3 of the swap gate** ("CI is green") to "the same checks pass locally on `rewrite`"; the other four items stand as written.

## Decisions made tonight that you might have made differently

All reversible.

1. **The report and tonight's guide changes are on a branch, `studio-rewrite`, not on `main` of rust-best-practices.** The brief says to commit and push the report after every integration, and also that nothing is pushed to any `main`. The rule wins. Merge the branch when you've read it.
2. **The `lean-0.1.0` tag was pushed** to architect, as the brief directs, although rule 1 also says "no version tags". I read rule 1 as about releases of the products; the brief names this tag explicitly. It is an annotated tag on the orphan branch and touches nothing else.
3. **The lean architect is one workspace**: `crates/architect`, `crates/architect-macros`, `tools/layout` (the layout crate lost its own `[workspace]` line to join it). Nothing else changed from this repository's copy at `a0a8e04`.
4. **The Studio rewrite checkout is its own clone**, not a worktree of the old checkout, so nothing ever writes to the old checkout's `.git`.
5. **Line counts use non-test code lines**, not physical lines. The plan's "1.94 million" is physical lines; by this counter old Studio is 1.36 million lines of non-test code. Both numbers are kept.
6. **The processor-graph spike lives in `spikes/processor-graph/` on its own branch**, as its own small workspace, so it can't collide with step 0. Step 1 copies what it proves into `foundation/`.
7. **Parity is inventoried at `6985ad98f`**, the commit the plan measured, not at GitHub's newer `main`. Whatever landed on `main` since then has to be looked at before any swap.
9. **Changed default: setlists.** The brief's default was "the engine doesn't know what a setlist is". The inventory shows today's engine plays a set on one output with sample-exact hand-over. New default: the engine knows nothing of setlists as data, but accepts a queued next project and hands over on the sample.
8. The other defaults from the brief are in force (track ids in `track`; sound split per family; processors static behind `dyn`; play rate on every item; the shell hands the engine a project).

## Blocked on you

- **Frame and the shell can't be pinned by tag, because the tags don't exist.** Un-archiving Frame, re-publishing Studio's newer copy and tagging it, and tagging app-shell, are releases I'm not allowed to make. **Default tonight (reversible): Frame's crates are carried inside the rewrite as they are, in one folder, and app-shell is pinned at the same commit today's Studio pins (`46a0d04`).** That keeps step 3 possible. Splitting Frame back out later is moving one folder.
- **Where the 26,000 lines of organisation, setlist and song screens in `apps/studio` go.** No shell repository holds them. Default tonight: they stay in the `studio` app, ported as they are.

- **Which plug-in id wins.** The `fts-model-*` crates and the bundled shells both claim e.g. `com.fasttrackstudio.comp`. The rewrite will keep the ids of the bundled shells (what `bundler.toml` ships) unless you say otherwise.
- **Rig songs and setlists**: rig data, or the shell's? Default tonight: undecided, nothing built on it.
- **Kontakt references**: the Kontakt null rows need you at voyager (REAPER and Kontakt), and a pass threshold. They can't close unattended.
- **Corpora outside git**: Finale and MusicXML inputs and the engraver's commercial corpus aren't in the repository, so those rows have no check until real files are committed.

## Added to the style guide tonight

- `proposals/studio/count.py`: one way to count lines.
- **Conformance, built**: each contract's promises are one suite that every implementation and fake runs (daw-lite: `timeline` against the document and the fake, `transport` against the controller and its fake). The Testing page, the fakes page and the skill describe what's built. Still to do: a `conformance` kind in the layout tool so the check that every implementation runs its suite is rule 7 (patch written and tested, `examples/daw-lite/tools-layout-conformance.patch`); it goes into architect's `lean` with the other layout changes as `lean-0.1.1`.
- Found by it: the timeline fake and the real document disagree on two points the contract doesn't state (merging two edits to one clip; bytes that aren't a change). Left out of the suite and listed, not papered over.
- **`lean-0.1.1`, in the layout tool**: rule 7 (every implementation of a contract with a conformance suite runs it; a `conformance` kind only tests may use), a cap on what an implementation may recompile, workspace crates told apart from crates.io crates of the same name, a crate's own module no longer mistaken for a re-export, errors returned as values, dev-dependency edges counted. **In architect**: `set_latency` public, a getter and a wait for every `#[state]` field of a processor, an instance label on a meter, and `rt::give_back` for freeing memory off the real-time thread.
- Still to write into the guide, from step 1: a no-allocation test with a driver thread needs a stop guard or a failing check hangs instead of failing; a script that breaks code to watch a test fail must rebuild after restoring, or later measurements use the broken binary; a race-free way for a test to know published state has reached subscribers.
- Asked for by step 0 (now done in `lean-0.1.1` except the guide wording): the layout tool should take a per-kind cap (`impl-limit = 3`) so Studio's own `xtask/src/bound.rs` can go, should tell workspace crates from crates.io crates of the same name (`time`), and should expose its errors as a value; the guide should say to measure an edit with a real change, not `touch`, and that an app's end-to-end test lives in `tests/`.

## The machines

| Host | What it is | Used for tonight |
|---|---|---|
| thebattleship | Linux, 32 threads, 186 GB, Rust 1.99.1, `gh` is fts-forge; 358 GB free on the dev drive; load about 13 from another workspace check when the night started | builds: step 0, the spike, conformance; one inventory |
| airlock | macOS 27.2, Apple M4, 16 GB, Rust 1.99.1, `gh` is fts-forge; 434 GB free on `/Volumes/build-disk`; idle. Its Studio checkout is at `1dcad37`, so inventories read a detached worktree at `6985ad98f` | two inventories; then the dsp reference baseline (one scoped build at a time) |
| voyager | macOS laptop, may sleep (details arrive with its first worker's report) | two inventories (reading only, pushed early and often) |

## What it cost

| Host | Threads started | Stopped by me | Running now |
|---|---|---|---|
| thebattleship | 13 | 0 | 3 |
| airlock | 4 | 0 | 1 |
| voyager | 2 | 0 | 0 |

All workers are `claude-opus-5-5`; effort `high` for step 0, the spike and conformance, `medium` for the inventories.
