# Studio parity: the list the swap is gated on

The swap of Studio's `main` is allowed only when every row of table 1 is **done**: the feature is built, and the check written for it here passes in the new place. No row is "mostly". Tables 3 and 4 hold the rest of the gate and what only the owner can unblock.

## The walk: where the rows stand (2026-12-01, `rewrite` at `d69c893d1`)

Every row walked once, on voyager, strictly: **done** only with a test someone
can run (crate and test name, run on voyager for the walk, or a generated
table line); where unsure, **partly**, with what's missing listed. Each row's
detail is in [`parity/walk.md`](parity/walk.md) (anchor `#row-N`).

| State | Rows | Which |
|---|---|---|
| done | 4 | 46 `dsp/alignment`, 48 `dsp/transient`, 75 `lighting/dmx-out`, 76 `lighting/daslight` |
| partly | 81 | every other row not listed here (31's editor and 56's fixed guitar rig by the owner's word inside a partly row) |
| rebuilt new: partly | 1 | 19 `project/timeline` |
| not started | 5 | 53 `apps/fx-plugins`, 62 `instruments/sample-libraries` (its orchestra part not carried), 77 `apps/stage-viz`, 89 `ui/performer`, 92 `apps/studio-web` |
| not carried | 3 | 59 `instruments/keys`, 60 `instruments/drums`, 61 `instruments/fretted` |
| **all** | **94** | |

Gate items walked: G1 partly, G4 partly again (the one run exists but is flaky: 1 failure in 36 runs on Linux at `f007f7432`, the worker saw about 1 in 3 under load), G6 done (GitHub `main` still at
`1dcad370e`, checked 2026-12-01; redo at the swap). G0: 4 of 94.

**Why so few are done.** Most rows are built and tested in the new place, but
their check names old tests that must pass (ported from `6985ad98f` or
`b79cf3475^`), or a reference against the old engine, and those aren't there
yet. The walk lists each missing suite by name, so closing a row is mostly
porting named tests, not building features.

**Found while walking**, and since fixed on `rw/old-tests` (each row's walk
section says how, with what ran):
- ~~3 `rpp` tests read a personal `.RPL` in `~/Downloads`~~: they run on the
  tree's setlist fixture; the real-list runs are ignored with their reason
  (and the fixture found an old fault, the setlist gap's meter, fixed). The
  Pro Tools converter test states its precondition and tests one thing; its
  10-for-5 count stays open (rows 14, 16).
- ~~`reverb-dsp` (1) and `signal-dsp` (5) exact hashes fail on macOS~~: the
  cause is libm, not a fault; hashes checked on x86_64 Linux, golden
  references within tolerance everywhere (rows 39, 54).
- ~~The `-view` parameter tests need a non-default feature~~: `just
  test-gated`, in `just ci` and TESTS.md (rows 36-45).
- ~~Checks pass by returning early without data~~: ignored with their reason,
  failing when asked without it; both data sets named in `assets.txt`; the
  mic goldens pass on voyager where the models are (rows 39, 44).

Still open:
- A behaviour change recorded nowhere: the mixer strip's fine drag moves a
  tenth as far (`mixer-view-model: a_fine_drag_moves_a_tenth_as_far`); old
  Studio defined `gesture::FINE` and never used it (row 5).

### The ten gaps that matter most for "open a real project, play it, two windows edit together"

1. **G4 is one run and passes on Linux and macOS** (`rw/two-processes`, merged at `076c82465`): two real
   `studio` processes on the R1 fixture. The host plays through the null
   device (the playhead advances, sound leaves the device); a second
   started on the same folder joins it through the launcher; a fader and an
   item move, each seen in the other; both exit cleanly and the folder holds
   the edits. Passes on macOS; done when it passes on Linux at the merge
   ([G4](parity/walk.md#g4)).
2. **The transport is held to its old tests**: `transport_engine` (21) 18
   pass, 3 ignored as not built (varispeed ×2, the soft clock); the
   cursor's 17 were already in `timeline-state` (the walk missed them); a
   locate while playing is declicked and a seek can be taken back; the
   bar's presses are a tested value and Forward works (`rw/engine-faults`).
   Still not built: varispeed, the soft clock ([row 1](parity/walk.md#row-1)).
3. **Existing songs don't open**: nothing reads any old on-disk format
   (one-file `.session`, the `.session` + `.fts-session` pair, ARCHDOC, the
   Styx folder), and there is no migration test ([row 13](parity/walk.md#row-13)).
4. **A real project doesn't yet sound as old Studio opens it**: as-opened 0 of
   7 (5 of 7 with old Studio's early guide placement), prepared 4 of 7; the
   golden template's golden files (`template.rpp`, 36 `.rows`) aren't
   regenerated, and `session.prepare` isn't an action
   ([rows 18](parity/walk.md#row-18), [33](parity/walk.md#row-33)).
5. **The graph's old tests pass, but for what isn't built**: 99 (with
   `locate_pdc`), 66 pass, 12 moved to the crate that does the work and
   pass there, 0 fail, 21 ignored as not built: render-ahead in the engine
   (its parts are built: plan, player, feed, live set, thread), what a song
   the size of Unbreakable needs to play in real time. Plug-ins sleep, and
   the graph renders on several threads, bit for bit one thread's, its
   workers real-time (`rw/render-ahead`, `rw/render-ahead-2`). Both faults the port found are fixed
   (renders host their own plug-in instances; a plug-in's panic leaves it
   unavailable, the engine carrying on) ([row 25](parity/walk.md#row-25)).
6. **Two windows in two processes have a safe way in, on one machine**
   (`rw/two-processes`): a Unix socket (`0600`, in the user's `0700` runtime
   folder) behind a per-session pass handed over in a ticket file picked up
   once; each refusal typed (no pass, wrong pass, another user, a folder
   others can read); and a launcher per session folder (a second Studio on a
   hosted folder joins it, a dead host's lock is taken over, closing the host
   closes the session). Since (`rw/joiner`): a joined window finds the
   session's media in the host's folder (the same waveforms, asserted in
   G4), and two Studios started on one folder at once open it once (the
   lock is taken before the folder opens). Still missing: the websocket and iroh carriers, the
   old gate's 4 tests (they test those), `--stop`/`--status`/`--reopen` and
   the engine registry ([rows 81](parity/walk.md#row-81),
   [90](parity/walk.md#row-90)).
7. **Sync's old tests pass, but for what isn't built**: `live-doc` (15)
   and `session-sync` (28): 25 pass, 0 fail, 18 ignored as not built: a
   seed over 8 MiB in parts (today it never arrives), the presence
   throttle, the lineage check, crop. The shallow-copy fault is fixed
   ([row 78](parity/walk.md#row-78)).
8. **What one window shows the other: decided and served** (`rw/joiner`):
   of the 20 `timeline.*` and `arrangement.*` actions, 9 are a person's
   presence (edit cursor, time selection, loop range, selection, razor):
   windows send them to the others, and the engine now serves them too for
   a front end with no window, as that person's presence; 11 are a
   window's own (zoom, scroll, folds, heights, lanes shown, snap, follow,
   the item style and page) and never leave it: the engine says so, typed
   (`windows_own`), and ACTION-SERVED.md says "a window's own". Tested: a
   second window sees all of the other's presence and nothing of their
   view ([row 19](parity/walk.md#row-19)).
9. **Saving back and other DAWs' projects**: a first RPP writer
   (`rw/joiner`, `project-to-rpp`: tempo, marks, tracks in folders, strips,
   audio items; the rest listed) and MIX_EXPORT served; the six session
   fixtures round-trip. Not yet: effects, envelopes, sends, MIDI, takes,
   lanes in the text, and `template.rpp` and Unbreakable byte-identical saves;
   Ableton, Pro Tools, AAF and DAWproject convert only to RPP text and no app
   uses `project-conversion` ([rows 14](parity/walk.md#row-14),
   [17](parity/walk.md#row-17)).
10. **Plug-ins in real projects**: VST3 isn't hosted (table 4's binding
    choice), the FTS CLAP extensions aren't served by the host, and no FTS
    effect ships as a plug-in (no `bundler.toml`, no shells)
    ([rows 27](parity/walk.md#row-27), [53](parity/walk.md#row-53)).

Made from the five inventories in [`parity/`](parity/), read at old Studio `6985ad98f`. Each row's check is a summary; the link after it is the full check, and the full check wins.

**How to keep it current.** Change a row's `State` to `done` only with the command that passed and the `rewrite` commit, in the same edit. Fill `New lines` (`python3 count.py <folder>`, code column) and `Tests` (test functions) when the row is built. Allowed states: `not started`, `partly` (what's missing listed in [the walk](parity/walk.md)), `blocked (table 4 #n)`, `done`, and `not carried` / `rebuilt new` only by the owner's word in REPORT.md. A row whose check can't run where the gate runs is not done.

## Totals

| | Rows | Done | Old code lines |
|---|---|---|---|
| Table 1: gated features | 94 | 4 | 1,064,750 |
| Table 2: not carried | 31 | (not gated) | 296,563 |
| Table 3: whole-engine gate | 7 | 1 (G6) | |
| Table 4: needs the owner | 12 | 0 | |
| **Rows + not carried** | | | **1,361,313** |

Against old Studio's `python3 count.py --total` at `6985ad98f`: **1,361,314**. The difference is 1 line, found nowhere in the five slices' directories and not located.

How the five slices add up, so nothing is counted twice:

```text
dsp.md                              227,856
instruments.md                      167,496
music-lighting.md                   152,949   (includes xtask/kf 5,199 + xtask/chart-import 398)
screens.md                          550,323   (includes xtask/{frame-cli, frame-mcp, workflows, devtools,
                                               clap-host, session-reaper, kit-sheet, plugins} = 13,722)
project.md                          282,008   (counts all of xtask/: 19,319)
                                  ---------
sum                               1,380,632
less xtask counted twice            -19,319   (5,597 in music-lighting + 13,722 in screens)
                                  ---------
                                  1,361,313   = table 1 + table 2 = 1,064,750 + 296,563
```

So project.md is used here at **262,689** (282,008 − 19,319): its Appendix A buckets "frame repo" 10,163, "music" 5,597, "step 0 CI" 2,943, "tools (clap-host)" 365, "apps (fx-plugins tooling)" 3, and 248 of its REAPER bucket (xtask devtools 169 + session-reaper 79) are taken from screens.md and music-lighting.md instead. Every row's lines come from the inventories' own `count.py` figures; where an inventory split a crate by module with "≈", the remainder of that crate goes to the row named in [Where the lines come from](#where-the-lines-come-from), so each slice still sums exactly. The script that checks those sums is not committed; the sources table at the end is enough to redo it.

State at the time of writing (REPORT.md, 13:10 UTC): no feature verified. The music port and the dsp reference baseline are in progress, unverified; the baseline worker reports all 50 restored golden tests pass bit-exact against the old code (branch `parity/dsp-reference-baseline`, not merged), which is the "before" for rows 36–40.

## Table 1: features (gated)

One row per feature folder, except `project/import`, which has four because its parts land in different steps. `*` marks a folder that is in neither the plan's list nor its "to add" column; it comes from an inventory's "what the plan misses". **Mode** follows the owner's instruction of 12:45 UTC: algorithms, faces, parsers, effects and vendored code are **moved as is with their tests**; only wiring, facades, duplicate wrappers and dead code change. "new" means the plan's skeleton writes it new with the old code open, and the old tests still pass. Screens are "rewrite wiring": the view code moves, the extension-process hosting around it is replaced, and gestures become pure functions where a listed test needs one.

Check shorthand: "(a)–(e)" are the five checks every effect family owes, defined once in [dsp §3](parity/dsp.md#3-feature-table) (b79^ golden, processor by hand with the allocator counting and latency by impulse, params round trip with today's ids, plug-in nulls against the processor, face checks). "b79^" means restored from `git show b79cf3475^:<path>`. "old-vs-new" means a render by the old build and the new one of the same input.

| # | Feature | Step | Old code lines | Mode | The check | Needs | State | New lines | Tests |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `project/transport` | 1 (bar: 3) | 2,482 | new (maths moved) | transport_engine 13, cursor 17, locate_pdc 8 pass; per-action/refusal tests; transport processor by hand, loop 1.0–2.0 s exact to the sample; bar: tap-to-seek [p](parity/project.md#projecttransport) [s §2.1](parity/screens.md#21-screens) |  | **partly** ([walk](parity/walk.md#row-1)) | | |
| 2 | `project/tempo` (+ tempo-detect) | 2 (detect: 7) | 8,182 | new; tempo-detect moved as is | tempo_map 8+2, session time 10 pass; time→musical→time ≤1e-9 s over 120→90 ramp + 7/8; RPP and doc give identical points; tempo-detect 49 tests [p](parity/project.md#projecttempo) [d §3](parity/dsp.md#3-feature-table) | private song set for `reference_set` (skip must fail) | **partly** ([walk](parity/walk.md#row-2)) | | |
| 3 | `project/tracks` | 2 | 3,779 | new | daw-proto track 23 pass; per-method/refusal tests; folder-depth property test [p](parity/project.md#projecttracks) |  | **partly** ([walk](parity/walk.md#row-3)) | | |
| 4 | `project/routing` (+ phones/IEM bus) | 4 | 1,503 | new | routing 4, graph 7 pass; −6 dB pre-fader send exact to 1e-6; channel map 3/4→1/2; phones bus routed [p](parity/project.md#projectrouting) |  | **partly** ([walk](parity/walk.md#row-4)) | | |
| 5 | `project/mixer` (+ fx-view) | 4 | 25,479 | new; view rewire | metering, mix_state, snapshot, variants pass; pan-law test (law read from `render/node.rs` and pinned); mixer-view 55 + studio-mixer 6 pass; gesture tests per App. B §1 [p](parity/project.md#projectmixer) [s §2.1](parity/screens.md#21-screens) |  | **partly** ([walk](parity/walk.md#row-5)) | | |
| 6 | `project/mix-snapshots` * | later | 2,742 | rewrite wiring | snapshot 6 + variants 12 pass; blind A/B and loudness-matched trim tests [p §4 #2](parity/project.md#behaviours-with-no-folder-in-the-plan) |  | **partly** ([walk](parity/walk.md#row-6)) | | |
| 7 | `project/fx-chain` (+ fx-host registry) | 4 | 14,822 | rewrite wiring | fx 2, plugin 5, rpp_state 5, fx/tree 14, clap_tests 4 (in-test CLAPs, none skip); serial −12 dB / parallel sum to 1e-6; plugin-processors 27; every `factory.rs`/`BuiltinClap` id resolves [p](parity/project.md#projectfx-chain) [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-7)) | | |
| 8 | `project/automation` | 4 | 3,226 | new (maths moved) | envelope 8, automation_tests 6, play.rs 6 pass; 0.05 dB every frame; 0 allocations [p](parity/project.md#projectautomation) |  | **partly** ([walk](parity/walk.md#row-8)) | | |
| 9 | `project/markers` (+ POIs, per-track marks) | 2 | 1,961 | new | new: per-action/refusal tests; per-track marks and POIs survive save/reopen [p](parity/project.md#projectmarkers) |  | **partly** ([walk](parity/walk.md#row-9)) | | |
| 10 | `project/recording` | 7 | 1,566 | rewrite wiring | recording 9 pass; 2 s of 1 kHz on 2 armed tracks → 2 files of 96,000 frames that null [p](parity/project.md#projectrecording) |  | **partly** ([walk](parity/walk.md#row-10)) | | |
| 11 | `project/media` (+ sample-stream) | 2 | 5,637 | move as is (fts-sample), rewire | fts-sample 7, source_cache 6, streamed 5… pass; BWF/float WAV/FLAC decode identical (≤1/2^23); peaks equal old `.sessionpeaks` [p](parity/project.md#projectmedia) | old engine writes a `.sessionpeaks` reference once | **partly** ([walk](parity/walk.md#row-11)) | | |
| 12 | `project/media-streaming` * | later | 3,208 | rewrite wiring | streamed/proxy tests pass; SETLIST_DOWNLOAD{keep}, sparse reads, Reference-capped listening tested [p §4 #11](parity/project.md#behaviours-with-no-folder-in-the-plan) |  | **partly** ([walk](parity/walk.md#row-12)) | | |
| 13 | `project/document` (+ ext state, checkpoints, old .session reads) | 2 | 22,591 | new; formats moved as is | format tests (store, parts, ARCHDOC, sniff) unchanged; migration test: old one-file songs open with equal counts and digest; convergence 100 copies/600 edits/20 % loss [p](parity/project.md#projectdocument) | Unbreakable (thebattleship, read-only) | **partly** ([walk](parity/walk.md#row-13)) | | |
| 14 | `project/import` (rpp; + RPP export) | 2 | 26,001 | move as is | rpp_roundtrip 15, session_roundtrip 15, fixed_lanes 5, project_loader 6… pass; `template.rpp` and `unbreakable.comped.RPP` save byte-identical; MIX_EXPORT writes RPP [p](parity/project.md#projectimport) [s §2.3](parity/screens.md#23-project-files) | deleted suites from `b79cf3475^` | **partly** ([walk](parity/walk.md#row-14)) | | |
| 15 | `project/import` (dawproject, aaf) | later | 5,266 | move as is | 16 tests pass; every DAWproject fixture round-trips; every AAF fixture parses with its declared track/clip counts [s §2.3](parity/screens.md#23-project-files) |  | **partly** ([walk](parity/walk.md#row-15)) | | |
| 16 | `project/import` (ableton, protools, logic; + show split) | later | 17,036 | move as is | ableton 12 + als_rpp_roundtrip 3 + convert 2 pass; the `b79cf3475^` protools/logic suites restored and pass; `.als` show split [s §2.3](parity/screens.md#23-project-files) | deleted suites from `b79cf3475^` | **partly** ([walk](parity/walk.md#row-16)) | | |
| 17 | `project/import` (conversion to a project, out of daw-reaper) | later | 0 (in table 2) | move as is | ALS, PT, AAF, DAWproject → project: the restored convert tests pass through the new path, not daw-reaper [s §6.3](parity/screens.md#6-what-the-plan-gets-wrong-or-misses-this-slice) |  | **partly** ([walk](parity/walk.md#row-17)) | | |
| 18 | `project/track-templates` * | 3 | 23,725 | move as is | every golden file (`template.rpp`, `vocal-fx.rpp`, 36 `.rows`) regenerated byte-equal; PNGs within tolerance; `multitrack_examples` restored; monarchy/catalog/palette tests [s §2.3](parity/screens.md#23-project-files) [m](parity/music-lighting.md#homeless-today-the-plan-has-no-folder-listed-so-nothing-is-dropped) |  | **partly** ([walk](parity/walk.md#row-18)) | | |
| 19 | `project/timeline` | 3 | 35,484 | rewrite wiring | a pure test per gesture in App. A §1 (41-row mouse map, 40 gestures); draw-description tests; daw-timeline select 3, clipboard 2 [s §2.1](parity/screens.md#21-screens) [App. A §1.2](parity/screens.md#12-arrangement-gestures-where-each-is-implemented) |  | **rebuilt new: partly** (owner, 2026-12-02: the arrangement's old support code "is to be rewritten, not moved") ([walk](parity/walk.md#row-19)) | | |
| 20 | `project/editing-tools` | 7 | 22,595 | move as is (algorithms), rewire | drum_apply 19, trigger_from_mics 7, edit_reads 6… + rhythm-editing 38 + editing 67 (b79^) pass; 250 ms wall-clock test becomes a bound [p](parity/project.md#editing-tools-to-add) [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-20)) | | |
| 21 | `project/stretch-markers` | 7 | 234 | new | stretch_marker 1 passes; split/stretch tests per action [p](parity/project.md#itemsshared) |  | **partly** ([walk](parity/walk.md#row-21)) | | |
| 22 | `project/groups` | 4 | 66 | new | one test per group family and modifier (10 families) [p §4](parity/project.md#contracts-that-will-be-wider-than-planned) |  | **partly** ([walk](parity/walk.md#row-22)) | | |
| 23 | `project/render` (+ listen, measure, render worker) | 2 | 7,274 | rewrite wiring | mix_measure 12, render_worker 10, listen/render 9, measure 5 pass; worker render = in-process bit for bit [p](parity/project.md#render-to-add) |  | **partly** ([walk](parity/walk.md#row-23)) | | |
| 24 | `project/key` * | later | 568 | rewrite wiring | SONG_KEY: takes pitch-shifted, KEY track and chart written; test per action [p §4 #7](parity/project.md#behaviours-with-no-folder-in-the-plan) |  | **partly** ([walk](parity/walk.md#row-24)) | | |
| 25 | `engine/graph` | 1 | 7,366 | new (spike); old tests moved | render/mod 24, ahead 20, pdc 10, locate_pdc 8… pass with the allocator counting; latency by impulse; EBU 3341 ±0.1 LU; `render_bench` p99 ≤ old ×1.1 [p](parity/project.md#enginegraph) | old engine on the same machine (bench) | **partly** ([walk](parity/walk.md#row-25)) | | |
| 26 | `engine/devices` (+ settings view, MIDI monitor) | 1 | 9,557 | move as is (backends), rewire | null device 2 s, no xruns; MIDI codec property test; `pw-link` name matching; audio-settings 5 pass; manual smoke per backend [p](parity/project.md#enginedevices) [s §2.1](parity/screens.md#21-screens) | Linux + macOS by hand (iOS: macOS) | **partly** ([walk](parity/walk.md#row-26)) | | |
| 27 | `engine/plugin-hosting` (+ plugin-shell, VST3, FTS CLAP extensions) | 4 | 9,409 | rewrite wiring | clap-ext 16 unchanged; clap_host on in-test CLAPs; extension ids unchanged; every bundle loads, ids = `bundler.toml`, state round-trip bit-identical [p](parity/project.md#engineplugin-hosting) [d §3](parity/dsp.md#3-feature-table) | plug-in id choice (table 4) | **partly** ([walk](parity/walk.md#row-27)) | | |
| 28 | `engine/set-playback` * | later | 693 | rewrite wiring | set_audio 4 pass; queued next project starts on its exact sample (handover test) [p §4 #1](parity/project.md#behaviours-with-no-folder-in-the-plan) | setlist hand-over decision (table 4) | **partly** ([walk](parity/walk.md#row-28)) | | |
| 29 | `items/shared` | 2 | 2,542 | new | lanes 2, item_ops 1 pass; per-action/refusal; split at 1.5 s of a faded 4 s item nulls ≤ −120 dBFS [p](parity/project.md#itemsshared) |  | **partly** ([walk](parity/walk.md#row-29)) | | |
| 30 | `items/audio` | 2 | 414 | new | stretch_render 3, declick 3 pass; reference render R1 (table 3) [p](parity/project.md#itemsaudio) |  | **partly** ([walk](parity/walk.md#row-30)) | | |
| 31 | `items/midi` (+ midi-editor) | 6 | 28,407 | rewrite wiring | SMF round trip of the 4 keyflow `.mid` byte-identical; note at 1.000 s on frame 48,000; editor gestures per App. A §1.4; the editor's 1,041 old tests recovered and pass [p](parity/project.md#itemsmidi) [s §2.1](parity/screens.md#21-screens) | the editor's pre-monorepo repo (tests) | **partly** (the editor is rebuilt new, owner 2026-12-02) ([walk](parity/walk.md#row-31)) | | |
| 32 | `items/chord-charts` | 8 | 4,233 | rewrite wiring | keyflow-session 40 pass; CHART_APPLY rebuilds tempo/meters/sections; chart follows the playhead [p §2c](parity/project.md#2c-items-held-by-other-workers-fed-from-this-slice) [m](parity/music-lighting.md#music) |  | **partly** ([walk](parity/walk.md#row-32)) | | |
| 33 | `items/guide` * | 8 | 7,067 | move as is (guide), rewire | midi guide 45 + proto guide 4 pass; new: click/count/cue notes sample-accurate for a song with and without a chart; TTS cache keyed by SHA-256 [m](parity/music-lighting.md#music) [p §4 #6](parity/project.md#behaviours-with-no-folder-in-the-plan) | guide samples, cbx ONNX model | **partly** ([walk](parity/walk.md#row-33)) | | |
| 34 | `items/lighting-cues` | 9 | 1,560 | new | ignition-session 6, studio_clock 7 pass; cue at bar 9 beat 1, 120 bpm → first DMX frame spanning frame 768,000 carries it [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-34)) | | |
| 35 | `dsp/shared` (+ stack, test support) | 4 | 6,165 | move as is | dsp-core 183, stack/pool 4 (+ stack 15 from b79^) pass; golden harness and counting allocator in test support [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-35)) | | |
| 36 | `dsp/eq` | 5 | 28,660 | move as is; wrappers merged | (a)–(e) of [dsp §3](parity/dsp.md#3-feature-table); golden_eq 13 + 43 restored pass bit-exact [d §2](parity/dsp.md#eq-family-eq-17925-lines) |  | **partly** ([walk](parity/walk.md#row-36)) | | |
| 37 | `dsp/dynamics` | 5 | 20,134 | move as is; wrappers merged | (a)–(e) of [dsp §3](parity/dsp.md#3-feature-table); golden_comp 9 + 12 restored; gate 2; lookahead declared as latency [d §2](parity/dsp.md#comp-family-dynamics-3583-lines) |  | **partly** ([walk](parity/walk.md#row-37)) | | |
| 38 | `dsp/delay` | 5 | 11,895 | move as is; wrappers merged | (a)–(e) of [dsp §3](parity/dsp.md#3-feature-table); golden_delay 10 + 1 restored [d §2](parity/dsp.md#delay-family-delay-6419-lines) |  | **partly** ([walk](parity/walk.md#row-38)) | | |
| 39 | `dsp/reverb` | 4 | 22,221 | move as is; wrappers merged | (a)–(e) of [dsp §3](parity/dsp.md#3-feature-table); golden_reverb 8 + 85 restored (pattern_lanes fixed: `sync_index`→`division`); 3 live hall goldens [d §2](parity/dsp.md#reverb-family-reverb-16118-lines) | IR files | **partly** ([walk](parity/walk.md#row-39)) | | |
| 40 | `dsp/saturation` | 5 | 9,590 | move as is; wrappers merged | (a)–(e) of [dsp §3](parity/dsp.md#3-feature-table); golden_saturate 10 + 23 restored [d §2](parity/dsp.md#saturate-family-saturation-3445-lines) |  | **partly** ([walk](parity/walk.md#row-40)) | | |
| 41 | `dsp/modulation` | 5 | 6,271 | move as is | (b)–(e); engines_differ + inline; goldens per engine × type recorded from old code first [d §2](parity/dsp.md#modulation-family-modulation-3541-lines) | old build (goldens) | **partly** ([walk](parity/walk.md#row-41)) | | |
| 42 | `dsp/pitch` (+ tune, unison) | 5 | 3,862 | move as is | (b)–(d); pitch 102 + tune 19 (b79^); every shifter's `latency()` by impulse; goldens recorded first [d §2](parity/dsp.md#pitch-family-pitch-2438-lines) | librubberband, world-sys | **partly** ([walk](parity/walk.md#row-42)) | | |
| 43 | `dsp/vocal-leveling` (+ editing lanes) | 5 | 3,040 | move as is | (b)(c)(d); 58 b79^ tests; `level::stored` JSON round trip with today's format [d §2](parity/dsp.md#level-family-vocal-leveling-1904-lines) |  | **partly** ([walk](parity/walk.md#row-43)) | | |
| 44 | `dsp/mic-modeling` | 5 | 2,396 | move as is | (b)–(e); 4 current tests; golden `mic__ld47k` fails (not returns) when `.micm` missing [d §2](parity/dsp.md#mic-family-mic-modeling-1622-lines) | private `.micm` captures | **partly** ([walk](parity/walk.md#row-44)) | | |
| 45 | `dsp/drum-trigger` | 5 | 2,590 | move as is | (b)–(e); 72 b79^ tests; note at onset ± detector latency [d §2](parity/dsp.md#trigger-family-drum-trigger-1632-lines) |  | **partly** ([walk](parity/walk.md#row-45)) | | |
| 46 | `dsp/alignment` | 5 | 1,427 | move as is | 20 b79^ tests [d §2](parity/dsp.md#align-family-alignment-1058-lines) |  | **done**: `cargo test -p alignment-dsp -p alignment` ran on voyager at `rewrite` `d69c893d1`: 21 + 2 passed, the 20 b79^ `tests/align.rs` names all present ([walk](parity/walk.md#row-46)) | | |
| 47 | `dsp/multiband` | 5 | 275 | move as is | 5 b79^ tests; N-band split of white noise sums to input within 1e-9 [d §2](parity/dsp.md#stack-multiband-transient-family-shared--multiband--transient) |  | **partly** ([walk](parity/walk.md#row-47)) | | |
| 48 | `dsp/transient` | 5 | 171 | move as is | 3 inline + (b) [d §2](parity/dsp.md#stack-multiband-transient-family-shared--multiband--transient) |  | **done**: `cargo test -p transient-dsp -p transient-engine` ran on voyager at `d69c893d1`: the 3 inline tests + `tests/contract.rs` 1; (b) `transient-engine/tests/play.rs` 8 (latency by impulse, no allocation) ([walk](parity/walk.md#row-48)) | | |
| 49 | `dsp/spectrum-analyzer` | 5 | 874 | move as is | new: sine at f peaks in its bin within 0.5 dB; sharing A→B [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-49)) | | |
| 50 | `dsp/analysis` (hits, pitch-detect, analyzer kit) | 5 | 4,572 | move as is | hits 19 + tune 19 (b79^); analyzer null test [d §2](parity/dsp.md#analyzer-family-analysis-not-the-spectrum-analyser-1867-lines) | ONNX models (sha in `models.json`) | **partly** ([walk](parity/walk.md#row-50)) | | |
| 51 | `dsp/metering` * | 5 | 275 | rewrite wiring | (b)(d); dsp-core loudness 19 kept; meter plugin bundle loads [d §5](parity/dsp.md#5-what-the-plan-gets-wrong-or-misses-for-this-slice) |  | **partly** ([walk](parity/walk.md#row-51)) | | |
| 52 | `dsp/stretch` | 7 | 1,073 | move as is (pv); contract new | 11 b79^ tests; conformance on the contract: ratio 1 = identity ≤1e-6, duration = input × ratio ± 1 block [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-52)) | | |
| 53 | `apps/fx-plugins` | 4 | 51 | rewrite wiring | every effect has a bundle; bundle list = `bundler.toml` (15 + Tune) [d §3](parity/dsp.md#3-feature-table) | plug-in id choice | **not started** ([walk](parity/walk.md#row-53)) | | |
| 54 | `instruments/shared` (rig, rig-view, rig-engine, FTS Signal CLAP) | 6 | 45,290 | move as is (core), rewire | 99 tests + macromod 140 (ported part); perform-rule tests; old `SignalState`/CLAP blobs load and null ≤ −100 dBFS; rig-view gesture tests [i](parity/instruments.md#instrumentsshared-rig-rig-view-and-rig-engine-which-the-plan-lacks) | rig setlists decision; corpus of old states | **partly** ([walk](parity/walk.md#row-54)) | | |
| 55 | `instruments/sampler` | 6 | 42,515 | move as is (voices), rewire | 59 + 6 pass; b79^ rt_safety, host_sim, live_params, mirror_parity, annotation_parity; old-vs-new render ≤ −100 dBFS per committed spec [i](parity/instruments.md#instrumentssampler) | AudioHaven libraries (thebattleship) | **partly** ([walk](parity/walk.md#row-55)) | | |
| 56 | `instruments/amp-sim` (+ guitar/bass rigs, rig faces) | 6 | 125,056 | move as is (faces, models), rewire | every factory chain = `blues-chains.txt`; old-vs-new on 3 DI clips ≤ −100 dBFS; patch switch gapless; rig faces (e) [i](parity/instruments.md#instrumentsamp-sim-with-the-guitar-and-bass-rigs) | `rig-models` (airlock) | **partly** (the fixed guitar rig not carried, owner 2026-12-01) ([walk](parity/walk.md#row-56)) | | |
| 57 | `instruments/neural-amps` | 6 | 12,177 | move as is | valverig 138 compiled and pass; NAM parity vs C++ on 9 models; tone3000 32 offline [i](parity/instruments.md#instrumentsneural-amps) | valverig `assets/vectors` (not found) | **partly** ([walk](parity/walk.md#row-57)) | | |
| 58 | `instruments/synth` | 6 | 14,392 | move as is (import), rewire | 37,006 Omnisphere patches parse; 20 patches old-vs-new ≤ −100 dBFS; gig_extract [i](parity/instruments.md#instrumentssynth) | Omnisphere library | **partly** ([walk](parity/walk.md#row-58)) | | |
| 59 | `instruments/keys` | 6 | 20,267 | move as is (default build), rewire | alias-audit restored; Wurlitzer, NI, Keyscape old-vs-new ≤ −100 dBFS [i](parity/instruments.md#instrumentskeys) | Keyscape, NI packs | **not carried** (owner, 2026-12-01: no fixed instruments; built from sampler, synth and the block engine) ([walk](parity/walk.md#row-59)) | | |
| 60 | `instruments/drums` | 6 | 3,367 | rewrite wiring; parsers as is | Cradle parser on a mix file; MM2 map; GGD groove old-vs-new ≤ −100 dBFS; drum-map conversion [i](parity/instruments.md#instrumentsdrums) | GGD library (airlock) | **not carried** (owner, 2026-12-01: no fixed instruments; built from sampler, synth and the block engine) ([walk](parity/walk.md#row-60)) | | |
| 61 | `instruments/fretted` | 6 | 2,171 | move as is | per probe mode old-vs-new ≤ −100 dBFS; string/fret golden traces; Kontakt no regression vs `null.json` [i](parity/instruments.md#instrumentsfretted) | Shreddage libraries; Kontakt baseline | **not carried** (owner, 2026-12-01: no fixed instruments; built from sampler, synth and the block engine) ([walk](parity/walk.md#row-61)) | | |
| 62 | `instruments/sample-libraries` (+ orchestra) | 6 | 4,338 | move as is | velocity_zones passes; 5 library tests fail (not skip) without data; `render_css_live` ≤ −100 dBFS; Kontakt `strict_db` within ±0.1 dB of old [i](parity/instruments.md#instrumentssample-libraries) | CSS/MOJO libraries; Kontakt renders (voyager) | **not started**; the orchestra part **not carried** (owner, 2026-12-01) ([walk](parity/walk.md#row-62)) | | |
| 63 | `instruments/rig-browser` | 6 | 2,625 | move as is (space), rewire | feature vector of a fixed WAV = old; old `.space` folders read the same; fixed seed deterministic [i](parity/instruments.md#instrumentsrig-browser) | GGD `Space/` (airlock) | **partly** ([walk](parity/walk.md#row-63)) | | |
| 64 | `music/keyflow` | 8 | 15,772 | move as is | proto/lang parse tests + keyflow facade's 302 end-to-end tests pass [m](parity/music-lighting.md#music) |  | **partly** ([walk](parity/walk.md#row-64)) | | |
| 65 | `music/chord-charts` (+ chord-chart-view) | 8 | 31,970 | move as is; view rewire | proto chart 188, chord 322, edit 77, `edit_vault` 29 fixtures byte-identical; view: 100 tests, `OP_ACTIONS`, 32 KEYFLOW_* ids [m](parity/music-lighting.md#music) [s §2.1](parity/screens.md#21-screens) |  | **partly** ([walk](parity/walk.md#row-65)) | | |
| 66 | `music/engraving` | 8 | 36,965 | move as is | 940 tests pass + SVG goldens generated from the old engraver first [m](parity/music-lighting.md#music) | commercial corpus (outside git) | **partly** ([walk](parity/walk.md#row-66)) | | |
| 67 | `music/finale-import` (+ score, pdfscore) | 8 | 16,233 | move as is | musx 9, musicxml tests pass; real inputs committed first [m](parity/music-lighting.md#music) | Finale/MusicXML inputs (outside git) | **partly** ([walk](parity/walk.md#row-67)) | | |
| 68 | `music/lyrics` (+ lyrics-view) | 8 | 3,889 | move as is | sync 30, lrc 6, lrc_lyric_lane 10 pass; new layer tests from `lanterns.lrc`; lyrics-ui 4 [m](parity/music-lighting.md#music) | alignment models (download) | **partly** ([walk](parity/walk.md#row-68)) | | |
| 69 | `music/chart-analysis` | 8 | 3,801 | move as is | midi 32 + tests 021–024 pass; produced `.kf` byte-equal to old output [m](parity/music-lighting.md#music) | old build (goldens) | **partly** ([walk](parity/walk.md#row-69)) | | |
| 70 | `lighting/fixtures` (+ light-beams maths) | 9 | 2,082 | move as is | fixture 30, beams 51 pass; every `data/fixtures` file expands to the old channel map [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-70)) | | |
| 71 | `lighting/fixture-profiles` * | 9 | 5,138 | move as is (vendored) | every `.gdtf` loads; each DMX mode = old channel map [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-71)) | | |
| 72 | `lighting/patch` * | 9 | 1,341 | move as is | rig 56 pass; venues round-trip; 9 unverified `patch.md` requirements get tests [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-72)) | | |
| 73 | `lighting/effects` (colour, effects) | 9 | 3,408 | move as is | colour 19, effects 49 pass; spec ids kept [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-73)) | | |
| 74 | `lighting/shows` (+ programmer, authoring) | 9 | 17,200 | move as is (model); player new | show 342, playback 25, core 20, daw 60 pass; the 491 spec ids compared by `spec_coverage.py`; live-ui 69 if kept [m](parity/music-lighting.md#lighting) |  | **partly** ([walk](parity/walk.md#row-74)) | | |
| 75 | `lighting/dmx-out` | 9 | 1,088 | move as is | dmx 18 pass; sACN and Art-Net bytes = old encoder; rate limiter on a fake clock [m](parity/music-lighting.md#lighting) |  | **done**: `cargo test -p dmx-artnet` ran on voyager at `d69c893d1`: 18 + `tests/conformance.rs` 7 (sACN and Art-Net byte layouts, rate limiter on explicit timestamps); the encoder is the old one unchanged but for formatting ([walk](parity/walk.md#row-75)) | | |
| 76 | `lighting/daslight` (was daslight-import) | 9 | 2,565 | move as is | 32 tests; `roundtrip.rs` on `mobile-lighting.dvc`; read and write both tested [m](parity/music-lighting.md#lighting) |  | **done**: `cargo test -p daslight` ran on voyager at `d69c893d1`: 31 + `tests/roundtrip.rs` 4 on `mobile-lighting.dvc` (read and write) ([walk](parity/walk.md#row-76)) | | |
| 77 | `apps/stage-viz` | 9 | 57,798 | move as is | viz 267, pane 12, bevy_pbr 4, ignition 37 pass; 68 IGNITION_* ids exist; receives Art-Net/sACN only [m](parity/music-lighting.md#lighting) [s §2.1](parity/screens.md#21-screens) | Vulkan or software adapter | **not started** ([walk](parity/walk.md#row-77)) | | |
| 78 | `session/sync` | 3 | 5,135 | rewrite wiring | live-doc 15, session doc 9+1, relay 6 pass; convergence 100/600/20 % loss [p](parity/project.md#sessionsync) |  | **partly** ([walk](parity/walk.md#row-78)) | | |
| 79 | `session/transport-link` | later | 4,902 | move as is (clock maths) | transport-sync 8, sim 5 (one copy), follow 5, lead 3; MIDI clock/SPP/MTC/LTC decoder tests [p](parity/project.md#sessiontransport-link-to-add) [m §5.5](parity/music-lighting.md#5-what-the-plan-gets-wrong-or-misses) |  | **partly** ([walk](parity/walk.md#row-79)) | | |
| 80 | `session/rooms` | later | 2,079 | rewrite wiring | room 23 + 2 pass; two-engine room test runs [p](parity/project.md#sessionrooms-to-add) | carrier decision (iroh vox vs gossip) | **partly** ([walk](parity/walk.md#row-80)) | | |
| 81 | `session/carriers` | 3 | 232 | new | gate 4 pass [p](parity/project.md#sessioncarriers) |  | **partly** ([walk](parity/walk.md#row-81)) | | |
| 82 | `session/telemetry` (+ CPU meter, SESSION_PERF) | 1 | 1,736 | rewrite wiring | studio-otel 9, telemetry 6, perf_meter 3, audio_health 3; metric names in one list [p](parity/project.md#sessiontelemetry) |  | **partly** ([walk](parity/walk.md#row-82)) | | |
| 83 | `control/actions` (+ studio-mcp, batch ops) | 1 | 5,901 | rewrite wiring; mcp moved as is | `the_list_registers_cleanly`; ids ⊇ the golden list from the old engine; 39 MCP tool names + schemas golden; studio-mcp 60 pass; `just test-fixtures` [p](parity/project.md#controlactions-to-add-and-apps) [s §2.2](parity/screens.md#22-control) | old engine run once (golden lists) | **partly** ([walk](parity/walk.md#row-83)) | | |
| 84 | `control/key-bindings` (+ REAPER key profiles, action-id table) | 3 | 2,294 | move as is | 92 defaults + 537 profile bindings parse and resolve to the same actions; `action_of` table kept; user path per OS [s §2.2](parity/screens.md#22-control) |  | **partly** ([walk](parity/walk.md#row-84)) | | |
| 85 | `control/control-surfaces` (+ Kontrol) | later | 3,807 | move as is | MCU codec tests per App. C §6; zone file parses the same [s §2.2](parity/screens.md#22-control) |  | **partly** ([walk](parity/walk.md#row-85)) | | |
| 86 | `control/extensions` * | later | 0 (in another row) | rewrite wiring | fts.session DAW_READ/WRITE with grants and ENGINE_EXT_* providers tested over the action surface [p §4 #14](parity/project.md#behaviours-with-no-folder-in-the-plan) |  | **partly** ([walk](parity/walk.md#row-86)) | | |
| 87 | `ui/kit` | 3 | 73,100 | move as is (widgets), rewire | daw-theme 29, daw-view-kit 28, daw-view-tools 8; fts-audio-ui 118, preset-browser 41 (b79^) as gesture functions [s §2.1](parity/screens.md#21-screens) [d §3](parity/dsp.md#3-feature-table) |  | **partly** ([walk](parity/walk.md#row-87)) | | |
| 88 | `ui/navigator` | 3 | 283 | rewrite wiring | tap-to-seek maps x to time [s §2.1](parity/screens.md#21-screens) |  | **partly** ([walk](parity/walk.md#row-88)) | | |
| 89 | `ui/performer` * | 3 | 0 (in another row) | rewrite wiring | performer screen draws the same lines for a position [s §6.10](parity/screens.md#6-what-the-plan-gets-wrong-or-misses-this-slice) |  | **not started** ([walk](parity/walk.md#row-89)) | | |
| 90 | `apps/engine` | 1 | 7,983 | rewrite wiring | engine_headless, view_link, live 7 pass; fixture harness against the new binary [p](parity/project.md#controlactions-to-add-and-apps) |  | **partly** ([walk](parity/walk.md#row-90)) | | |
| 91 | `apps/studio` (+ screens host, org/setlist/song screens) | 3 | 43,204 | rewrite wiring | the app opens the golden template and every pane in `hosted.rs` opens; 41 STUDIO_* ids exist; 15 `tests/it` run [s §2.1](parity/screens.md#21-screens) [p](parity/project.md#controlactions-to-add-and-apps) | where the shell code goes (table 4) | **partly** ([walk](parity/walk.md#row-91)) | | |
| 92 | `apps/studio-web` (the engine in the page) * | later | 4,555 | rewrite wiring | `web_boot` tests pass (multitrack-click plays in the page) [p §4 #18](parity/project.md#behaviours-with-no-folder-in-the-plan) | keep or drop (table 4) | **not started** ([walk](parity/walk.md#row-92)) | | |
| 93 | `apps/kf` (+ chart-import) | 8 | 5,597 | move as is | kf 23 + chart-import 3 pass; each subcommand runs on the fixtures [m](parity/music-lighting.md#tools) |  | **partly** ([walk](parity/walk.md#row-93)) | | |
| 94 | `apps/keyflow-lsp` * | 8 | 277 | move as is | LSP diagnostics on the keyflow fixtures equal the old [m](parity/music-lighting.md#homeless-today-the-plan-has-no-folder-listed-so-nothing-is-dropped) |  | **partly** ([walk](parity/walk.md#row-94)) | | |

### Where each "plan misses" behaviour went

Every behaviour an inventory found with no folder in the plan has a row. Those that fit an existing folder are named in that row's Feature cell and check.

| Behaviour (source) | Row |
|---|---|
| Set engine and live roll-on; the engine accepts a queued next project (p §4 #1) | 28 `engine/set-playback` * |
| Mix snapshots, variants, blind A/B (p #2) | 6 `project/mix-snapshots` * |
| Listening, MIX_MEASURE, render worker, crash attribution (p #3, #4) | 23 `project/render` |
| Phones/IEM bus (p #5) / metronome click and count-in (p #5) | 4 `project/routing` / 1 `project/transport` |
| Guide without a chart (p #6; m §5.6: three copies of the guide) | 33 `items/guide` * |
| Key track and transposition (p #7) | 24 `project/key` * |
| Vocal leveler editing lanes, drum clip-gain leveling (p #8) | 43 `dsp/vocal-leveling`, 20 `project/editing-tools` |
| RPP export, patched save (p #9) | 14 `project/import` (rpp) |
| Ableton show split (p #10) | 16 `project/import` (ableton…) |
| Media streaming, share links, offline setlist download (p #11) | 12 `project/media-streaming` * |
| VST3 hosting and scanning; FTS CLAP extensions (p #12, #13) | 27 `engine/plugin-hosting` |
| Out-of-process engine extensions, `daw.edit` providers (p #14) | 86 `control/extensions` * |
| Ext state; checkpoints, branches, autosave, history; audio accessors, digest; old `.session` generations and `song-file convert` (p #15, #17, #20, #24) | 13 `project/document` |
| Batch op program, `if_revision` (p #16) | 83 `control/actions` |
| Web engine (p #18) | 92 `apps/studio-web` * |
| Per-track CPU meter, SESSION_PERF, first-audio latency (p #19) | 82 `session/telemetry` |
| POIs and per-track marks (p #21) | 9 `project/markers` |
| MIDI drum-map converter (p #22) | 60 `instruments/drums` |
| PipeWire/ALSA tuning, built-in-mic refusal (p #23) | 26 `engine/devices` |
| Tempo from stems, pitch-ext, rhythm provider (p #26) | libraries in 2, 42, 20; the extension wrappers in table 2 |
| Metering family; stack; analyzer kit; tune/unison (d §5.1) | 51 `dsp/metering` *, 35, 50, 42 |
| Plug-in identity, ids and state format as a contract (d §5.5) | 27, 53 (and table 4 #4) |
| `rig-engine`, a rig as one processor (i §5.1; spike) | 54 `instruments/shared` |
| `sample-stream` library (i §5.4) | 11 `project/media` |
| Kontrol Light Guide is a control surface (i §5.11) | 85 `control/control-surfaces` |
| Saved Signal/rig state compatibility (i §5.9) | 54 |
| `lighting/patch`, `lighting/fixture-profiles`, show authoring (m §5.9) | 72 *, 71 *, 74 |
| Follow another DAW: MIDI clock, SPP, MTC, LTC (m §5.5) | 79 `session/transport-link` |
| Daslight is mostly export (m §5.4) | 76 `lighting/daslight` |
| Cue player needs an audio input (m §5.7) | 34, 74 (and the spike's finding) |
| Track naming taxonomy, dynamic-template, golden template (m homeless; s §6.5) | 18 `project/track-templates` * |
| `music/lyrics`, `music/chart-analysis`, `apps/kf`, `apps/keyflow-lsp`, orchestra (m §5.9) | 68, 69, 93, 94 *, 62 |
| Import beyond rpp/dawproject: Ableton, Pro Tools, Logic, AAF (s §6.4) | 15, 16 |
| The three things inside REAPER crates: format conversion; 64 key profiles (537 bindings); the action-id table (s §6.3) | 17; 84; 84 |
| No golden of the MCP/action surface (s §6.7; p §6) | 83, and table 3 G1 |
| Performer screen; device settings view; lyrics-view (s §6.10) | 89 `ui/performer` *, 26, 68 |
| Editing tools live inside the arrangement as lanes (s §6.11) | 19 and 20 share App. A's lane gestures |

### New work with no old code (not gated)

Not parity, so not rows: `items/video` (step 10), `lighting/dmx-out`'s `dmx-usb` (m §5.3), `control/osc` (s §2.2), `stretch-hq` (d §5.8), a live LUFS meter (p §4 "Other mismatches"), DAWproject write (p §4), an iOS app (s §4). Each gets its own check when someone builds it.

## Table 2: not carried (not gated)

Lines here leave with evidence. Rows 14–17 and 84 carry what the REAPER crates hold that Studio still needs.

| What | Slice | Old code lines | Evidence |
|---|---|---|---|
| engine-host (proxies, peaks, import, guide-library, lyrics fetch, player, vault-sync; legacy GUI) | project | 9,664 | project.md §4 item 25: recorded as a deliberate drop |
| daw-control | project | 6,566 | project.md App. A: replaced by service traits in contracts |
| daw-sync | project | 3,257 | project.md App. A: not ported |
| shell, engine side (SetlistService, songs, vault sync, studio-proto, dock-model, fts-account, utils…) | project | 15,479 | project.md App. A: app-shell/Drive; the hand-over itself is row engine/set-playback |
| engine-domain rest (REAPER / shell) | project | 2,158 | project.md App. A |
| REAPER in this slice (allocator, test-macro, audio proto, daw-module) | project | 1,001 | project.md App. A (1,249 less xtask devtools 169 and session-reaper 79, counted in screens) |
| REAPER-only daw-proto modules | project | 1,024 | project.md App. A |
| REAPER-shaped stubs in standalone | project | 414 | project.md App. A |
| dead: song, daw-audio-graph | project | 502 | project.md App. A |
| extensions: studio-tempo-map 690, rhythm-ext 439, pitch-ext 276 | project | 1,405 | project.md §4 item 26: none bundled; their libraries are ported in rows |
| facade (daw) | project | 142 | plan: facades deleted |
| stretch-wsola | dsp | 537 | dsp.md §1: byte-identical copy of dsp/pitch/wsola.rs; users 0 |
| rhythm-bench | dsp | 1,835 | dsp.md §1: users 0, private corpus; metrics kept as a bench |
| rhythm-daw-live | dsp | 404 | dsp.md §1: excluded from the workspace, does not build |
| stem-separation | dsp | 312 | dsp.md §1: users 0 |
| eq-standalone | dsp | 463 | dsp.md §1: dev harness, users 0 |
| frame-view, frame-editor | dsp | 1,690 | dsp.md §1: Frame's, users 0 |
| stretch-host-tests | dsp | 0 | dsp.md §1: tests the ABI that goes |
| legacy signal stack (signal, controller, live, storage, import, daw-bridge, content-*, core-clap) | instruments | 20,030 | instruments.md: no app root reaches them; owner confirms (table 4) |
| openwurli generated solvers (non-default features) | instruments | 14,675 | instruments.md §1: compiled only by non-default features |
| rigs/ekit (deferred) | instruments | 1,155 | instruments.md §1: no dependent links it; owner decides (table 4) |
| keyflow-proto ast/parsing (never compiled) | music-lighting | 893 | music-lighting.md Totals: replaced by shims |
| music-convention | music-lighting | 4,863 | music-lighting.md: no dependents |
| keyflow facade | music-lighting | 500 | music-lighting.md §1: a facade; its 302 tests move to keyflow-lang |
| tree-sitter-keyflow stub, ignition-engine, lighting/profile | music-lighting | 575 | music-lighting.md: no dependents / broken path |
| Frame (frame, frame-architect, frame-doc, frame-cli, frame-mcp) | screens | 90,693 | screens.md §2.5, §5: belongs to Frame. Tonight's default: carried in-tree as is, in one folder, not a parity row |
| shell: dock, studio-shell, library, patch-list, rig/setlist | screens | 18,059 | screens.md §2.5: app-shell / Drive; library has no dependents |
| REAPER: 26 crates | screens | 81,993 | screens.md §2.5. Holds daw-reaper/src/project_import.rs (≈2,242 lines), carried by a row in table 1 |
| dead: studio-views, kit-sheet | screens | 386 | screens.md §2.5: no dependents |
| expression editor, never compiled for Studio | screens | 12,945 | screens.md §2.1, §6.12 |
| xtask/workflows (CI generator) | screens | 2,943 | replaced by step 0's CI (REPORT: verified, 4a4a2c4) |
| **Total** | | **296,563** | |

## Table 3: the whole-engine gate

From ORCHESTRATION.md's "The swap". Item 3's "CI is green" reads **"the same checks pass locally on `rewrite`"** (owner, 12:50 UTC: don't wait on CI).

| # | Gate item | The check | Needs | State |
|---|---|---|---|---|
| G0 | Every row of table 1 is `done` | count of `done` = 94 | | 4 of 94 (the walk, 2026-12-01) |
| G1 | Golden lists exist before screens and actions are rebuilt | the old engine prints its action list once (`run {id:"SESSION_ACTIONS"}` or MCP `actions` + `describe`) and the 39 MCP tool names and schemas; both committed; rows 83, 91 check against them ([p §2b](parity/project.md#controlactions-to-add-and-apps), [s §2.2](parity/screens.md#22-control)) | an old build in a separate checkout | **partly** ([walk](parity/walk.md#g1)): the lists are committed (`reference/6985ad98f/actions.json`, `mcp-tools.json`, `studio-actions.json`) and `actions/tests/coverage.rs` checks against them (2 passed on voyager); schemas aren't checked, the app's described MCP schemas and 26 Appendix B ids never captured |
| G2 | Reference renders of the agreed projects match the old engine | **R1** six fixture sessions (arrangements, chart-repeats, drum-kit, markers-only, multitrack-click, same-name) + `Waltz.RPP`, generated media: whole-song MIX_RENDER sample-aligned null ≤ −120 dBFS and integrated LUFS within 0.01 LU (relaxing to −100 dBFS for summing order is decided once and written here). **R2** drum-kit with its fx chain at 64, 128, 1024 frames, render-ahead on and off: every render nulls against the others. **R3** Unbreakable (thebattleship only, skipped visibly elsewhere): whole song and `MIX_RENDER {from:"IN", to:"OUT end"}`; LUFS within 0.1 LU, true peak within 0.2 dB, per-track post-fader null ≤ −90 dBFS without third-party plug-ins, master correlation ≥ 0.999; free-running plug-ins compared by loudness only, by name. **R4** `template.rpp`: RPP → open → save byte-identical (no render). ([p §3](parity/project.md#proposed-reference-set-for-the-whole-engine-render)) | the set agreed (table 4 #10); old renders made | not started |
| G3 | On `rewrite`: layout, clippy, tests | locally on `rewrite`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` for every target, every test, `cargo xtask layout` (step 0's `just ci`) | | passes at step 0 (`4a4a2c4`); re-run at the swap |
| G4 | The app starts, opens a real project, plays, two windows edit together, automated | one automated run: start the engine and `studio`, open a fixture session (R1), play, check the playhead advances and audio leaves the null device; open a second window, edit in one, see it in the other | | **partly** ([walk](parity/walk.md#g4)): one run built (`rw/two-processes`): `studio/tests/two_processes.rs: two_studio_processes_open_r1_play_it_edit_together_and_close_cleanly` (two `studio` processes on R1: plays through the null device, playhead and device asserted, the second joins by the launcher, edits seen both ways, both exit cleanly) passes on macOS (the worker) and on Linux (the orchestrator, four runs of four at the merge, `rewrite` `076c82465`). **Taken back on 2026-12-01 at `f007f7432`: flaky, 1 failure in 36 runs on Linux ("Disconnected" by the worker's report, about 1 in 3 under load); done again only when it passes 200 runs in a row under load.** |
| G5 | The old main is safe | tag `legacy-<date>` and branch `legacy` at the old main's commit, pushed, confirmed with `git ls-remote` | | not started |
| G6 | What landed on old `main` after `6985ad98f` is in this list | `git log 6985ad98f..origin/main` (GitHub `main` was at `1dcad37` tonight) read; each new behaviour is a row here or in table 2 | | **done** ([walk](parity/walk.md#g6)): `6985ad98f..1dcad370e` is one CI-generator commit (table 2's row); GitHub `main` checked with `git ls-remote` on 2026-12-01: still `1dcad370e`. Redo at the swap |

G6 is added by this file: the inventories stop at `6985ad98f` (REPORT decision 7), so without it item 1 would gate on a stale list.

**The old engine's render recipe** ([p §3](parity/project.md#how-the-old-engine-renders-one-today)). There is no one-shot render command. In a separate checkout of `6985ad98f`, never the read-only one:

```sh
cargo build --profile desktop-dev -p daw-extension
T=$(mktemp -d)
FTS_AUDIO_DEVICE=null FTS_MCP_PORT=0 FTS_MCP_PRIVATE=1 FTS_RENDER_WORKER=process \
FTS_DAW_ENGINE_DIR=$T/engine FTS_ENGINES_DIR=$T/engines FTS_DAW_LEAD_PORT=0 \
  target/<triple>/desktop-dev/daw-extension --engine &
MCP=$(jq -r .mcp $T/engines/studio-*.json)
call() { curl -s "$MCP" -H 'content-type: application/json' -H 'accept: application/json' \
  -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"run\",\"arguments\":{\"id\":\"$1\",\"args\":$2}}}"; }
call SESSION_OPEN '{"path":"<song>.session"}'   # poll SESSION_OPENING until every song is open
call MIX_RENDER '{"to_file":"/tmp/ref/<song>.wav"}'   # 48 kHz, 32-bit float, stereo
```

`FTS_DAW_LEAD_PORT=0` and posting `tools/call` without `initialize` are inferred. The `reference` bin writes into the song folder and leaves out guide tracks, so it is not used for references.

## Table 4: needs the owner

| # | What | Exactly what is needed | Rows it blocks | Default tonight |
|---|---|---|---|---|
| 1 | Kontakt references | Kontakt + REAPER on voyager, by hand, to render r1/r2 per (section, mode); and agreement that the pass rule is "no regression against the old engine's `null.json` (±0.1 dB)", not −60 dB, which the old engine doesn't reach | 61, 62 | rows stay `blocked` |
| 2 | Corpora outside git | Finale `.musx` and MusicXML inputs, the engraver's commercial corpus, `keyflow-examples/{mxl,wikifonia,png-project-charts}`, the tempo `reference_set` songs: permission to commit them to `studio-assets` (or say where they live) | 66, 67, 2 | no check for those parts |
| 3 | Private capture files | the `.micm` mic set added to `assets.txt`; `rig-models` reachable where the gate runs; OK to download the ONNX models (ADTOF is non-commercial) | 44, 56, 50 | rows run only where the files are |
| 4 | Plug-in id | which plug-in a saved `com.fasttrackstudio.<fx>` id means: the `fts-model-*` crate or the bundled shell | 27, 36–41, 53 | the bundled shells' ids (`bundler.toml`) |
| 5 | Frame and app-shell tags | un-archive `FastTrackStudios/frame`, push Studio's newer copy, tag it; tag `app-shell` at or after `46a0d04` | 87, 91 (pin by tag) | Frame carried in-tree as is; app-shell pinned at `46a0d04` |
| 6 | Rig setlists vs the shell | are a rig's profiles, songs, parts and setlists rig data (`instruments/shared`) or the shell's? | 54, 56 | undecided; nothing built on it |
| 7 | Setlist hand-over | confirm: the engine accepts a queued next project and starts it on its exact sample (today's `schedule_handoff`), while setlists stay outside the engine | 28 | build the queue and hand-over, no setlist type in the engine |
| 8 | The 26k lines of org, setlist and song screens in `apps/studio` | which repository they belong to (no shell repository holds them; Drive and auth hold the data) | 91 | they stay in the `studio` app, moved as is |
| 9 | Drops to confirm | legacy signal stack 20,030; `rigs/ekit` 1,155; engine-host's CLI tools 9,664; views with no dependents today (live-ui 5,435, synth-ui 1,902, drums-ui 610) | table 2; 58, 60, 74 | dropped / kept as rows, as listed |
| 10 | The agreed reference set | agree R1–R4 and their tolerances (G2), including Unbreakable as the real song | G2 | as proposed in G2 |
| 11 | The MIDI editor's 1,041 tests | where the editor's pre-monorepo repository is | 31 | row 31 checks only what is in the tree |
| 12 | Keep the web engine? | `studio-engine` in the browser page (`web_engine.rs`, AudioWorklet) is a row; drop it to table 2, or keep | 92 | kept as a row |

## Conflicts between inventories, and how they were settled

| Conflict | Settled as | Why |
|---|---|---|
| Track naming taxonomy: `project/tracks/track-templates` (m) vs `project/track-templates` (s) | `project/track-templates`, one folder | dynamic-template (17,944) is its main user and has its own golden files |
| Rig faces (62,014): `instruments/rig-browser`/`rig-view` (d) vs amp-sim face (s, for guitar-ui) | `instruments/amp-sim`, with guitar-ui | they are amp heads, cabs and pedals of the guitar rigs |
| The guide: under `items/chord-charts` (plan, m) vs "guide without a chart" (p) | its own folder `items/guide`; chord charts feed it sections | it plays for songs with no chart, and three copies become one |
| `sample-stream`: new library (i) vs `project/media` (p) | a library in `project/media` | media, the sampler and IR loading all read through it; media is where it is used first (step 2) |
| Follow another DAW: lighting's clock decoders (m) and Link/transport-sync (p) | both in `session/transport-link` | one clock-following feature |
| Web engine: "not ported" (p Appendix A) vs a behaviour users have (p §4 #18) and wasm builds kept (i §5.12) | a row (92), with table 4 #12 | not dropped silently; the owner can move it |
| tempo-map library: "port" (d) vs studio-tempo-map extension "not ported" (p) | library in row 2; the extension wrapper in table 2 | no contradiction once split |
| Expression editor: whole crate "rewrite" (s §1) vs 12,945 never compiled for Studio (s §6.12) | the 12,945 in table 2; the compiled 23,601 in row 31 | never-compiled code isn't carried |
| openwurli: whole crate "port" vs 14,675 generated lines used only by non-default features (i) | the 14,675 in table 2 | same rule |
| Daslight: `daslight-import` (plan) vs mostly export (m) | `lighting/daslight`, both directions tested | m §5.4 |
| Frame: "not carried" vs tonight's default of carrying it in-tree | table 2, not a parity row | it is a dependency, not a Studio feature; carrying it is how step 3 builds |

## Where the lines come from

Per row, from the inventories' `count.py` figures. "≈" marks a module split an inventory estimated; the crate's remainder is in the row named, so each slice sums exactly. P = project.md, D = dsp.md, I = instruments.md, M = music-lighting.md, S = screens.md.

| # | Feature | Sources |
|---|---|---|
| 1 | `project/transport` | P transport 1,597; S transport-ui 885 |
| 2 | `project/tempo` | P tempo 4,320; D tempo-map lib 3,547; P ignition-daw-proto 315 |
| 3 | `project/tracks` | P tracks 3,779 |
| 4 | `project/routing` | P routing 1,503 |
| 5 | `project/mixer` | P mixer 798; S mixer-view 23,884; S studio-mixer 797 |
| 6 | `project/mix-snapshots` | P mix-snapshots 2,742 |
| 7 | `project/fx-chain` | P fx-chain 4,795; D signal-effects 6,851; D plugin-processors 3,176 |
| 8 | `project/automation` | P automation 3,226 |
| 9 | `project/markers` | P markers 1,961 |
| 10 | `project/recording` | P recording 1,566 |
| 11 | `project/media` | P media 5,637 |
| 12 | `project/media-streaming` | P media-streaming 3,208 |
| 13 | `project/document` | P document 22,591 |
| 14 | `project/import` | S dawfile-reaper 20,899; P import 5,102 |
| 15 | `project/import` | S interchange 5,266 |
| 16 | `project/import` | S ableton 9,538; S protools 6,116; S logic 1,005; P import-ableton 377 |
| 17 | `project/import` | lines counted in another row or table 2 |
| 18 | `project/track-templates` | S dynamic-template 17,944; M monarchy+derive+catalog+palette 5,781 |
| 19 | `project/timeline` | S arrangement-view 21,057; S timeline 3,129; S studio-arrangement 425; P daw-view, daw-timeline 10,873 |
| 20 | `project/editing-tools` | P editing-tools 18,826; D editing 1,703; D rhythm-editing 2,066 |
| 21 | `project/stretch-markers` | P stretch-markers 234 |
| 22 | `project/groups` | P groups 66 |
| 23 | `project/render` | P render 7,274 |
| 24 | `project/key` | P key 568 |
| 25 | `engine/graph` | P graph 7,366 |
| 26 | `engine/devices` | P devices 8,873; S audio-settings 643; S midi-ui 41 |
| 27 | `engine/plugin-hosting` | P plugin-hosting 7,928; D family-clap 501; D plugin-core rest 615; S xtask/clap-host 365 |
| 28 | `engine/set-playback` | P set-engine 693 |
| 29 | `items/shared` | P items/shared 2,542 |
| 30 | `items/audio` | P items/audio 414 |
| 31 | `items/midi` | P items/midi 2,317; S editor (compiled part) 23,601; S midi-editor 2,489 |
| 32 | `items/chord-charts` | P chart document + apply 4,233 |
| 33 | `items/guide` | P guide + cbx 6,112; M midi guide + proto guide 700; D guide-plugin 255 |
| 34 | `items/lighting-cues` | P ignition-session 360; M ignition clocks ≈ 1,200 |
| 35 | `dsp/shared` | D dsp-core 5,423; D dsp stack 708; D dsp lib/rest 34 |
| 36 | `dsp/eq` | D dsp eq 17,051; D fx/eq 1,027; D fts-model-eq 552; D plugin-ui eq 8,979; D faces eq 1,051 |
| 37 | `dsp/dynamics` | D dsp comp+gate 4,028; D fx/comp+limiter 780; D models comp+gate 787; D limiter-plugin 224; D plugin-ui comp 4,798; D faces comp 9,517 |
| 38 | `dsp/delay` | D dsp delay 6,419; D fx/delay 320; D fts-model-delay 221; D plugin-ui delay 1,230; D faces delay 3,705 |
| 39 | `dsp/reverb` | D dsp reverb 16,118; D fx/reverb 629; D fts-model-reverb 286; D plugin-ui reverb 1,791; D faces reverb 3,397 |
| 40 | `dsp/saturation` | D dsp saturate 3,445; D fx/saturate 321; D fts-model-saturate 330; D plugin-ui saturate 2,117; D faces saturate 3,377 |
| 41 | `dsp/modulation` | D dsp modulation 3,541; D fx/modulation 141; D modulation-plugin 223; D plugin-ui modulation 1,249; D faces modulation 1,117 |
| 42 | `dsp/pitch` | D dsp pitch 2,438; D pitch-core correction ≈ 800; D pitch/tune/unison plugins 624 |
| 43 | `dsp/vocal-leveling` | D dsp level 1,904; D level-plugin 189; P vocal-leveling 947 |
| 44 | `dsp/mic-modeling` | D dsp mic 1,622; D fx/mic 192; D mic-plugin 427; D plugin-ui mic 155 |
| 45 | `dsp/drum-trigger` | D dsp trigger 1,632; D trigger-plugin 315; D plugin-ui trigger 643 |
| 46 | `dsp/alignment` | D dsp align 1,058; P align 369 |
| 47 | `dsp/multiband` | D dsp multiband 275 |
| 48 | `dsp/transient` | D dsp transient 171 |
| 49 | `dsp/spectrum-analyzer` | D eq/analyzer 874 |
| 50 | `dsp/analysis` | D rhythm-hits 1,861; D onnx-env 34; D pitch-core detection ≈ 810; D dsp analyzer 1,867 |
| 51 | `dsp/metering` | D meter-plugin 275 |
| 52 | `dsp/stretch` | D stretch-abi 285; D stretch-pv 788 |
| 53 | `apps/fx-plugins` | D 6 shells 48; S xtask/plugins 3 |
| 54 | `instruments/shared` | I shared 18,514; P signal-proto, rig-extension, rig-discover… 17,104; D signal-plugin 194; S rig grid/grid-ui/perform/shell/panes 9,478 |
| 55 | `instruments/sampler` | I sampler 37,783; P fts-sample signalpack 3,864; D signal-sampler-clap 868 |
| 56 | `instruments/amp-sim` | I amp-sim 30,385; D rig faces 62,014; S guitar-ui 32,657 |
| 57 | `instruments/neural-amps` | I neural-amps 9,150; D nam-plugin 478; S tone3000 UI 2,549 |
| 58 | `instruments/synth` | I synth 12,490; S synth-ui (dead today) 1,902 |
| 59 | `instruments/keys` | I keys minus unused wurli 14,733; S keys + keys-ui 5,534 |
| 60 | `instruments/drums` | I drums 2,757; S drums-ui (dead today) 610 |
| 61 | `instruments/fretted` | I fretted 2,171 |
| 62 | `instruments/sample-libraries` | I sample-libraries 871; M orchestra + annotate 3,467 |
| 63 | `instruments/rig-browser` | I rig-browser 2,574; S rig/browser 51 |
| 64 | `music/keyflow` | M proto syntax 2,647; M lang text, chordpro, chordsheet, live 13,125 |
| 65 | `music/chord-charts` | M proto model + edit 21,909; S keyflow-ui, editor-keyflow, extension 10,061 |
| 66 | `music/engraving` | M engraver 36,965 |
| 67 | `music/finale-import` | M musx, musicxml, score, pdfscore 16,233 |
| 68 | `music/lyrics` | M lyrics, sync, lrc 2,977; S lyrics-ui, studio-lyrics 912 |
| 69 | `music/chart-analysis` | M midi import 3,462; D keyflow-daw-analysis 339 |
| 70 | `lighting/fixtures` | M fixture + beams math ≈ 1,858; P ignition-proto 224 |
| 71 | `lighting/fixture-profiles` | M vendor/gdtf 5,138 |
| 72 | `lighting/patch` | M rig 1,341 |
| 73 | `lighting/effects` | M colour + effects 3,408 |
| 74 | `lighting/shows` | M show, playback, core, daw authoring ≈ 11,765; S ignition-live-ui (dead today) 5,435 |
| 75 | `lighting/dmx-out` | M dmx 1,088 |
| 76 | `lighting/daslight` | M daslight 2,565 |
| 77 | `apps/stage-viz` | M ignition rest ≈ + beams render ≈ 2,615; S viz 17,489; S pane 6,010; S bevy_pbr fork 31,684 |
| 78 | `session/sync` | P session/sync 5,135 |
| 79 | `session/transport-link` | P transport-sync + Link 2,902; M MIDI clock, MTC, LTC decoders ≈ 2,000 |
| 80 | `session/rooms` | P rooms 2,079 |
| 81 | `session/carriers` | P carriers 232 |
| 82 | `session/telemetry` | P telemetry 1,736 |
| 83 | `control/actions` | P actions 2,179; S studio-mcp 3,722 |
| 84 | `control/key-bindings` | S keybinds 2,294 |
| 85 | `control/control-surfaces` | S control-surfaces 3,599; I kontrol 208 |
| 86 | `control/extensions` | lines counted in another row or table 2 |
| 87 | `ui/kit` | D fts-audio-ui 9,540; D plugin-core canvas+meters+ui 4,734; D preset-browser 770; D plugin-ui rest 378; D plugin-faces shared 363; S daw-view-kit 13,313; S daw-ui 26,770; S audio-controls 6,894; S signal-widgets 3,389; S daw-theme 2,003; S daw-view-tools 4,946 |
| 88 | `ui/navigator` | S navigator 283 |
| 89 | `ui/performer` | lines counted in another row or table 2 |
| 90 | `apps/engine` | P apps (engine) + bins + view link 7,983 |
| 91 | `apps/studio` | P apps/studio + fts-version 26,402; P engine-runtime client 3,170; S view-link, engine-client, rig/link 1,048; S studio-panels 9,063; S studio-ui 3,521 |
| 92 | `apps/studio-web` | P web engine + wasm worklet 4,555 |
| 93 | `apps/kf` | M kf + chart-import 5,597 |
| 94 | `apps/keyflow-lsp` | M lsp 277 |
