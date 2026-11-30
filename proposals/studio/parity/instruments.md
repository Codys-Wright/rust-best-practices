# Parity: instruments (`crates/studio-engine/signal`, `rig-library/`)

Inventory of today's Studio at `6985ad98f9e3d481be7f26eb446b625ecda7abb1`, read from a detached worktree. Nothing was built and no test was run. Line counts come from `python3 proposals/studio/count.py`. "Physical" means `wc -l`. "(inferred)" marks anything concluded rather than read.

## 0. Totals

```
$ python3 proposals/studio/count.py --total crates/studio-engine/signal rig-library
code    test   tests  total   path
167496  31928  341    263544  crates/studio-engine/signal
167496  31928  341    263544  TOTAL          # rig-library/ has no .rs files
```

- The crate table (§1) sums to **167,496** code lines, the same as `--total`.
- 32 crates.
- `rig-library/` holds 2.4 MB of data: 8 frozen `.nam` Cores and a README. Captures and IRs are linked in from the private `rig-models` repo.

What the 341 tests really are:

| Group | Tests | Note |
|---|---|---|
| `valverig-nam` | 138 | **Not compiled**: `[lib] test = false`, and its `assets/` reference vectors were not vendored |
| `tone3000` | 32 | Network client unit tests |
| Ignored | 6 | 2 in signal-core, 4 in core-clap |
| Pass with no checks | 5 | In `kontakt_match.rs`, when the library is missing |
| Rest | about 160 | |

**Tests were cut, not lost.** Commit `b79cf3475` ("cut tests to core", #203, 2026-10-24) deleted about 1,050 tests from the signal app crates, under the old `features/signal/…` paths. It also deleted most of the sampler's suite: `rt_safety.rs`, `annotation_parity.rs`, `host_sim.rs`, `live_params.rs` and `mirror_parity.rs` are still cited in src comments. `git show b79cf3475^:<path>` recovers them.

## 1. Crate table

Columns: code, test lines and number of tests from `count.py`. "Reached by" is computed from `Cargo.lock` reverse dependencies. The roots are `studio-app`, `studio-engine`, `studio-mcp`, `signal-plugin`, `rig-extension`, `daw-extension` and `web-audio-worklet`. "none" means no app links the crate.

| Old crate (`crates/studio-engine/signal/…`) | code | test | #t | What it is | Reached by | Goes to (`features/instruments/…` unless noted) | Verdict |
|---|---|---|---|---|---|---|---|
| `core` (signal-core) | 5845 | 3703 | 67 | "Signal's one processor": lanes of blocks, sample-accurate splitting at change points, lock-free graph swap, `SignalState` JSON, null-test harness | engine, app, plugin | `shared/rig-engine` (**not in plan**, §5.1) + `shared/rig` (state contract) | port |
| `core-clap` | 358 | 247 | 4 | Signal block run by a CLAP; hot-reload block override | none | — | **not ported**: no dependent, all 4 tests `#[ignore]` (`SIGNAL_FAMILY_CLAPS`) |
| `nam` (signal-nam) | 1788 | 66 | 0 | NAM/IR library manager: catalogue, sha256 ids, TONE3000 provenance, `.nam` probe into a similarity space, REAPER/CLAP NAM-plugin chunk rewrite | engine, app | `neural-amps/nam-library`. `vst_chunk.rs` goes to `project/import` (REAPER) | port |
| `rigs/drums` | 2757 | 363 | 0 | Drum rig: `.signalpreset` kits, mic tracks, GGD Cradle mix import, MM2 FX mapping, Light Guide colours, drum-map conversion | app | `drums/drum-kit` (contract) + `drums/drum-rig` | rewrite (port the `cradle.rs` / `mm2fx.rs` parsers) |
| `rigs/ekit` | 1155 | 47 | 0 | Electronic-kit pads from a similarity space: random/similar/morph | none | `drums/electronic-kit` | **deferred**: no dependent links it. Decision for the owner (§5) |
| `rigs/fretted` (signal-fretted) | 87 | 179 | 0 | Shreddage 3.5 library rows + loaders; Python Kontakt null scripts | none (tooling) | `fretted/fretted-libraries` | port (fix the broken spec path, §5.6) |
| `rigs/fx` (signal-fx) | 2724 | 253 | 9 | Engine built-in FX: `FTS Bass Rig`, `FTS Kit Mic`, `FTS Signal Rig` (`FxFactory`) | engine, app | registrations in `apps/studio-engine`; state compatibility in `project/import` | rewrite (the names and JSON states must still load) |
| `rigs/guitar` | 24685 | 3503 | 2 | Guitar and bass rigs: chain, NAM amps/drives, IR cabs, Time module, macros, compose (module → preset → patch), stacks, songs, setlists, freeze, 191-method `Rig` service, MCP | engine, app, rig-ext | `amp-sim/amp-sim` + `amp-sim/guitar-rig` + `shared/rig` (perform rules) | rewrite (service and plumbing) + port (macros, compose rules, time-sync, freeze) |
| `rigs/host` (signal-rig-host) | 1755 | 299 | 10 | Starts a daw `Standalone` per rig; Loro "book" library; footswitch gestures; MIDI learn; styx dirs | all 7 | rules go to `shared/rig`; bootstrap goes to the assembly | rewrite. Port the 10 `tests/book.rs` tests if the book stays |
| `rigs/keys` | 6471 | 2327 | 0 | Keys rig backend (lanes, engines, stacks, 55-method service), worship profile, pack levels | app, rig-ext | `keys/keys` | rewrite |
| `rigs/keys/wurli` (openwurli-dsp, vendored GPL) | 20742 | 1 | 0 | Wurlitzer 200A model: reeds, pickup, MLP, preamp, tremolo, power amp, speaker | all 7 | `keys/wurlitzer` | port the **default-feature** build. 14,675 lines of melange-generated code are compiled in only by non-default features (§2 keys) |
| `rigs/kontrol` | 208 | 385 | 0 | Native Instruments Komplete Kontrol Light Guide over HID | app | `features/control/control-surfaces/kontrol` (not instruments) | port |
| `rigs/orchestra` (signal-orchestra) | 871 | 2358 | 6 | Cinematic Studio / MOJO library rows, MusicXML → document render, legato arrival timing, Kontakt match tests and the Python null suite | none (tooling) | `sample-libraries/orchestral-libraries` | port |
| `rigs/perform-store` | 1426 | 0 | 0 | Profiles, songs, setlists and stacks for non-guitar rigs, in styx | app | `shared/rig` (perform rules, pure) | rewrite |
| `rigs/synth` | 4642 | 1232 | 1 | "Signal Engine" 4-module layer; Omnisphere patch import (37,006 patches parse); Gig Performer reader | app, rig-ext | `synth/synth` + `synth/omnisphere-import` | port the import; rewrite the engine wiring |
| `rigs/synth-rig` | 873 | 0 | 0 | Thin synth backend reusing the keys host | none | folded into `synth/synth` | not ported (no dependent; its function is covered by synth + keys) |
| `sampler` | 54737 | 10114 | 59 | Sampler engine plus everything that grew on it (see the split in §2) | all 7 | `sampler/{sampler-library, sampler-core, sampler}`; parts go to amp-sim, keys, synth, fretted | port the voices; rewrite the hosting |
| `signal` (facade) | 1311 | 0 | 0 | Re-exports; SQLite bootstrap; REAPER patch and scene appliers | none | — | **not ported** (REAPER is out; no dependent) |
| `signal-clap` | 4268 | 338 | 13 | FTS Signal as a nice-plug CLAP: 256 param slots, `signal/1` extension, sleep extension, state | engine, app, plugin | `apps/signal-plugin` + `plugin-shell`; in-engine use becomes a direct processor | rewrite. **The CLAP id and state format must stay loadable** |
| `signal/browser` | 1274 | 0 | 0 | Database-backed browser columns + `.signal*` pack header scan | none | `rig-browser/pack-index` (scan only) | rewrite the scan; the database part is not ported |
| `signal/content-client` | 371 | 0 | 0 | Resumable, sha256-verified download of library files over vox/HTTPS | none | — | not ported (no dependent; flag for device sync) |
| `signal/content-library` | 382 | 34 | 0 | Serves library files and kit bundles over vox | none | — | not ported (as above) |
| `signal/controller` | 3620 | 0 | 0 | `SignalController`: CRUD ops over the 5-level hierarchy, variation switching | none | — | not ported (legacy, no caller) |
| `signal/daw-bridge` | 181 | 0 | 0 | REAPER FX tree to Signal chain inference | none | — | not ported (REAPER) |
| `signal/grid` | 510 | 11 | 0 | Grid-slot layout of chains (wrap at 14 columns, etc.) | app (via guitar-ui) | `shared/rig-view` (pure layout function) | port |
| `signal/import` | 3450 | 1999 | 0 | FabFilter `.ffp`/FFBS, Pro-Q 4 / Pro-C 3 / Pro-R 2 / Valhalla → FTS translators; byte-preserving `.rpp` edit | none | — | not ported tonight. Translators flagged to the dsp area; `rpp` editing to `project/import` |
| `signal/live` | 6152 | 0 | 0 | Override-policy resolver, REAPER gapless swaps, morph, macro registry | none | — | not ported (legacy; 142 tests recoverable) |
| `signal/macromod` | 1986 | 0 | 0 | MacroBank, knobs, curves, LFO/envelope/follower/pattern sources, mod processor | all 7 (types only) | `shared/rig` (MacroBank types); runtime goes to `shared/modulation` if kept | port the types; the runtime has no live caller (inferred) |
| `signal/space` | 1300 | 102 | 0 | Sound similarity space: 56-dimension features, PCA + t-SNE, cosine KNN, `.space` format | engine, app | `rig-browser/sound-space` | port |
| `signal/storage` | 4205 | 0 | 0 | SeaORM SQLite, 23 tables; RfxChain/TrackTemplate library | none | — | not ported (legacy; live rigs use styx) |
| `vendor/tone3000` | 1373 | 366 | 32 | TONE3000 API client (OAuth PKCE, tones, models) | app | `neural-amps/tone3000` (implementation, network) | port (vendored) |
| `vendor/valverig-nam` | 5989 | 4001 | 138 | Pure-Rust NAM inference. Reached through `neural-amp-modeler` via `[patch.crates-io]` | all 7 | `neural-amps/nam-inference` (or stays vendored) | port as is |
| **Sum** | **167496** | **31928** | **341** | | | | |

The "not ported" rows add up to 20,030 lines: signal, controller, live, storage, import, daw-bridge, content-client, content-library and core-clap. These lines vanish because nothing calls them, not because the rewrite is shorter; report them separately (§6).

## 2. Feature table

These are the old code lines assigned to each plan folder. The assignment sums to 167,496 (§6). The sampler split comes from per-file `count.py` counts:

| Sampler part | Lines | Files |
|---|---|---|
| `engine/` | 16,328 | includes `fretboard.rs` (2,084) |
| hosting | 6,768 | `sampler_rig`, `bank`, `rig_profile`, `runtime`, `rig_node`, `rig_library`, `rig_manager`, `kit_tracks` |
| `native/` | 5,263 | |
| spec | 4,192 | `spec`, `sample_map`, `lib` |
| pack tooling | 4,063 | |
| amp/fx | 3,150 | `nam`, `nam_calibrate`, `convolver`, `amp_blend`, `tail_stage`, `time_stage`, `block*` |
| `api/` | 2,983 | |
| `rig.rs` | 2,550 | guitar rig |
| keys | 2,195 | `keys_rig`, `piano_*`, `nord` |
| document mode | 1,734 | |
| `node_render/` | 1,712 | |
| analysis | 860 | |
| `library/` + `packs/` | 455 | |
| misc | 2,484 | |

### instruments/sampler

**Old code: 37,783 lines.** sampler minus `rig.rs`, keys, `native/`, `node_render/`, amp/fx and `fretboard.rs`.

**Voices** (`engine/voice.rs`):
- Up to 160 voices per pool. Steal policies: `ReleaseFirstQuietest` (default), `Oldest`, `Quietest`, `SameNoteFirst`, `DropNew`. A steal fades over 128 frames.
- Per-note strikes: `max_repeat_strikes` (0 means every strike rings, as CSS does); `group_polyphony`, `choke_group`, SFZ `off_by`.
- Retire below 6e-5 for 19,200 frames.
- CPU shed levels 1 and 2 (30 ms fade, never fewer than 16 held notes).
- Voice kinds: SustainNV/Vib/Lo/Hi, SustainLayer (N-layer CC1 crossfade), Legato, Release, Short, Zoned.

**Envelopes, filters, interpolation:**
- Envelopes: linear AR/ADS; `FlexEnv` breakpoints; Kontakt 8.7.1 AHDSR at a 16-frame control rate.
- Per-voice SVF with its own ADSR, keytrack and resonance.
- Kontakt group inserts: SV filter, one-pole, EQ (peak = 2 × stored dB), width, CC/velocity routes; Kontakt Limiter and Saturation.
- Interpolation: linear, or `KontaktNormal` 4-point Lagrange.

**Round robins:**
- Cycle, `random`, `no-repeat-random`.
- Per note or per key (`rr_per_note`, `rr_per_key`), `rr_sequence` with CC59 base, avoid-last (4 deep).
- CC59 resets the cycle.
- Forced-draw queues for replay: rr, tunes, variants, attacks, offsets, pitch envelopes.
- KSP `random()` reproduced draw for draw (macOS Park–Miller).

**Velocity:** zone ranges, `vel_thresholds`, layer dB, `velocity_splits`.

**Crossfades and CCs:**
- CC1 dynamics, CC2 vibrato pair, CC11 volume, CC5 portamento volume.
- Kontakt group CC tables.
- Zone triggers by CC or aftertouch range.

**Releases:**
- Release samples by type and by held time, as tables (`release_ms_by_held`, `release_held_db`).
- Delay, curve, `fade_releases_ms`, Pacific overlap.

**Legato:**
- CSS style: velocity-zone pre-delays, CC58 expressive/low-latency, overlap-delay curves, LT offsets, 3-voice handoff, `kontakt_legato` / `kontakt_marcato` transitions.
- Pacific style; MOJO script legato; re-bow; portamento (CC5 > 10, velocity ≤ 20).
- Live chord window turns chords into divisi lines; ensemble players.

**Keyswitches:**
- `cc58_map` tokens: articulations, `@legato-*`, `@sordino-*`, `@overlay-*`, `@novib`, `@ignore`.
- Velocity-sensitive keyswitch notes, latched CC selector, UACC, `artic_change_fade_ms`.

**Loops:**
- Forward, reverse, alternate; crossfade loops (`loop_xfade`).
- Omnisphere FLAC `STINFO` loop metadata.
- Body variants loop past the end of the file.

**Stretch and pitch:**
- Granular stretch (2048-frame grain) and Kontakt Time Machine II.
- Master/zone/key tuning, random detune with gate, pitch envelopes.
- Pitch bend ±2 st by default (0..24).
- A key between samples is resampled, not pitch-shifted (asserted).

**Streaming** (in `fts-sample`, outside this slice, re-exported):
- Head 12,000 frames kept as i16; 12,000-frame chunks, read-ahead 4,800.
- 2–4 streamer threads; a starved chunk plays silence and is counted.
- RAM budget 15% (384 MB–4 GB); mmap of PCM packs; decoded stream cache.
- Preload profiles: FastAudition, Performance, Full, DrumKit, PianoCenterOut, OrchestralArticulation.

**Formats read:**
- `.signalpack` v1: 64-byte header `SIGPACK\0`, kinds FLAC i24 / Ogg proxy / PCM i16 / PCM i24, spec embedded as styx.
- `LibrarySpec` in styx or toml.
- Merged CS config + `_patches/<inst>/library.styx` + `section.styx`.
- Filename convention `{Section}_{Artic}_{Mic}_{Dyn}_{NoteOct}[_{Dir}][_{RR}].wav`.
- SFZ: zone opcodes only (sample, key ranges, vel, transpose, tune, volume, pan, offset, end, loops, seq, group, off_by, trigger, on_lo/hicc).
- `.signalengine` / `.signalmodule` / `.signalpreset`.
- **Not read here: Kontakt NKI/NCW/NKX/NKR, Decent Sampler, SF2, EXS, STEAM `.db`.** Kontakt decoding is the external `nkx-extract`; STEAM extraction is `sc-import` (external).

**KSP:** no interpreter. Each library's script is re-implemented by hand from offline decodes. Docs: `sampler/docs/css-ksp-*.md`, 1,759 lines.

**Document mode:** offline lookahead render with legato prefire (`PlayMode::Lookahead`), a real-time document player, and a host timeline (`host-timeline` feature).

**Pack tooling:** `fts signal pack …` (build, retag, rewrite, render-report, match-ref).

**Old tests and references:**

`#[test]` functions:

| File | Tests |
|---|---|
| `src/engine/voice.rs` | 7 |
| `src/engine/inserts.rs` | 7 |
| `src/engine/resample.rs` | 6 |
| `src/spec.rs` `kontakt_table_tests` | 5 |
| `src/engine/tm2.rs` | 4 |
| `src/engine/kontakt_limiter.rs` | 4 |
| `src/engine/players.rs` | 3 |
| `kontakt_ahdsr`, `ksp_rand`, `kontakt_marcato`, `script_legato`, `document_timeline`, `rig_manager`, `examples/build_ni_packs.rs` | 2 each |
| `engine/midi.rs`, `engine/helpers.rs`, `engine/kontakt_saturation.rs` | 1 each |
| `tests/document_player.rs` | 6 (bit-exact player = offline render, seek, edits; self-made sine fixture) |

All of these run with no external data.

Kontakt comparison, outside cargo:
- `examples/null_css_rr.rs`, `null_ceiling.rs`, `spectral_ab.rs`.
- `tests/css-ab/score.py`: level ratio within 0.8–1.25 and an envelope "shape" metric, against `$CSS_REF_DIR` (default `/run/media/AudioHaven/Signal/Reference/CSS`, 78–320 MB per WAV, bounced on voyager).

No golden files in git. 16 `data/piano_release/*.tsv` tables (1–62 KB) are compiled in.

**The check:**
1. All 59 src and 6 integration tests above pass in the new crates.
2. Recover and port the cut sampler tests from `b79cf3475^`: rt_safety, host_sim, live_params, mirror_parity, annotation_parity.
3. **Old vs new render null**, which needs no Kontakt: for each committed spec (§4) plus a library on disk, render the same probe MIDI through the old sampler (`render_css_live` / `fts signal pack render-report`) and the new one; the residual must be ≤ −100 dBFS, or bit-exact where the code path is unchanged.
4. Allocator-counting `process` test.
5. Tests to write for untested behaviour: each steal policy, each RR mode, the CC58 token map, loop modes, the streaming starvation counter, the SFZ import opcode table, the `.signalpack` header round trip.

**Size estimate: about 26–28k.**
- Stays about the same: voices and Kontakt ports (14.2k), spec schema (4.2k), analysis (0.9k).
- Hosting 6.8k → about 1.5k: becomes one processor plus assembly registration.
- `api/` trait framework 3.0k → about 0.5k: replaced by `processor`.
- Pack CLI 4.1k → about 3k, in a tool crate.

**Depends on:** `processor`, `midi`, `audio`, `dsp-core`, `resample`, **a streaming/sample-file library** (`fts-sample`, missing from the plan), `chord-chart` / keyflow (document articulations, inferred from the `keyflow-annotate` dependency).

**Risk:**
- **High.** Document-mode lookahead does not fit a block-only `processor` contract (§5.3).
- Kontakt match depends on forced-draw hooks and exact control-rate timing.
- `fts-sample` belongs to another slice.

### instruments/shared (rig, rig-view, and rig-engine, which the plan lacks)

**Old code: 18,514 lines.**

| Crate | Lines |
|---|---|
| signal-core | 5,845 |
| signal-clap | 4,268 |
| signal-fx | 2,724 |
| macromod | 1,986 |
| rig-host | 1,755 |
| perform-store | 1,426 |
| grid | 510 |

**Behaviours:**

signal-core:
- A preset is lanes of blocks.
- Host blocks are split at every param, macro, MIDI or breakpoint change and at 1024 frames, so changes are sample-accurate.
- Up to 32 channels.
- A graph is built on the control thread and swapped in through a lock-free ring; old graphs are dropped off the audio thread.
- Blocks: gain, gate, drive, eq, comp, delay, reverb, trigger, transient, nam, cab (FIR), sample (8 voices), offline `level` and `align`.
- 8 macros, input/output gain, bypass.
- `SignalState` JSON at version 1; a newer version is refused.
- Sleep at ≤ −150 dBFS for the hold time.

signal-clap:
- 256 stable parameter slots named `Tone · Comp · Attack`.
- `com.fasttrackstudio.signal/1` extension: `list_actions`, `run_action`, `chain`, `revision`, `param_stable_id`, mod sources.
- Actions: `SIGNAL_CHAIN`, `SIGNAL_SET`, `SIGNAL_BLOCK_*`, `SIGNAL_SESSION`, `SIGNAL_REVISIONS`, `SIGNAL_METERS`, `SIGNAL_ANALYZE`, `SIGNAL_ANALYSIS*`, `SIGNAL_ALGORITHMS`.
- State is the param values plus `"signal-state"`.

signal-fx engine FX:
- `FTS Bass Rig`: profile or scene mode, 8 ms equal-power scene crossfade with tails; patch mode; INPUT/OUTPUT ±24 dB, SCENE.
- `FTS Kit Mic`: per piece and mic, round robins kept together.
- `FTS Signal Rig`: the whole guitar/bass rig, PATCH param. Its library is `<config>/fts/<instrument>-rig`.

Perform rules:
- Profiles, stacks, songs → parts, setlists.
- First start seeds a "Default" profile with one stack per preset, patches named `Preset · Variation`.
- Duplicate names repaired as "name 2", "name 3".

Footswitches (rig-host gestures): tap, hold, long-hold, chords, momentary.

MIDI learn: CC ≥ 64 or a note-on counts as a press.

MacroBank:
- Knobs hold bindings (min, max, curve, invert) and sub-knobs; groups chosen by a selector knob.
- Curves: multi-point, easing, power.

Grid layout: wrap at 14 columns, layers pack up to 24, row stride 2, phantom slots for empty dry lanes.

**Old tests and references:**

| Crate | Tests |
|---|---|
| signal-core | 67: 17 core, 11 ports, 10 offline, 3 block_ports, 2 keyed_reverb, 1 keyed_dyn_eq, 1 rescue_eq, 1 transient, 21 unit. 2 are ignored and need `SIGNAL_TEST_NAM` |
| signal-clap | 13: 5 sleep, 4 ext, 1 block_set, 1 lib, 1 slots, 1 strip |
| signal-fx | 9 |
| rig-host `tests/book.rs` | 10 |

signal-core's tests include zero allocation in playback, played lanes equal host automation sample for sample, bypass equals no block, block-grid independence, preroll equals full render, and null ≤ −100 dBFS.

`core/src/null_test.rs` (457 physical lines) is library code that `count.py` counts as test because of its file name.

Recoverable from `b79cf3475^`: 140 macromod tests and 263 signal-proto tests (signal-proto is outside this slice).

**The check:**
1. Those 99 tests pass.
2. Port the 140 macromod tests for whatever part of macromod is ported.
3. A pure perform-rules test per rule above.
4. Old `SignalState` and CLAP state blobs (capture a corpus from the old plugin) load in the new one and render nulled at ≤ −100 dBFS.

**Size estimate: about 10–11k.**
- rig-engine about 4.5k (`graph.rs` alone is 1.8k).
- signal-clap becomes plugin-shell use, about 2k (`ext.rs` 1.3k stays).
- signal-fx becomes about 0.3k of registrations.
- Host bootstrap is replaced by the assembly: −1.5k.
- Perform-store and guitar compose become one pure rule set, about 1.5k.

**Depends on:** `processor`, `param`, `midi`, `plugin-shell`, `dsp/*` families.

**Risk: high.**
- The plan has no crate that runs a rig's chain (§5.1).
- Saved projects reference `FTS Signal Rig` / `FTS Bass Rig` / `FTS Kit Mic` and the `com.fasttrackstudio.signal` CLAP state.

### instruments/amp-sim (with the guitar and bass rigs)

**Old code: 30,385 lines.** guitar 24,685 + `sampler/rig.rs` 2,550 + sampler amp/fx 3,150.

**Behaviours:**

Amps:
- Amps are **NAM captures only**; there is no circuit or WDF model.
- 27 amp module names: Fender Deluxe/Twin/Bassman, Vox AC30, Dumble ODS, Marshall Plexi/JCM800, Friedman BE-100, Soldano SLO-100, Mesa Dual Rectifier / Mark IIC+, EVH 5150 III, Peavey 5150/6505, Bogner Uberschall, Diezel VH4, ENGL Powerball/Fireball, Hiwatt DR103, 4 dual-amp blends, a John Mayer set.
- Amp L/R run in parallel when both are loaded (`amp_blend.rs`).
- NAM calibration in and out in dB from the capture's dBu metadata.
- No resampling of captures; a rate mismatch only warns.

Drives:
- NAM captures per slot: King of Tone, Morning Glory, Klon, Bluesbreaker, TS808, Katana (no capture).
- Native boost: 0 / +9 / +18 dB with a 10 ms glide.
- Native `Drive`, Phaser and Rotary blocks are **passthrough placeholders**.

Cab:
- Direct FIR, zero latency, capped at 4,096 taps, mono to stereo.
- IRs resampled on load.

Chain order:
1. Transpose, Dive Bomb, Pre Comp, Pitch, Harmonizer, Filter, Volume
2. Boost + Drive 1–3
3. Pre FX (Mod/Delay/Motion/Verb)
4. Amp/Cab L/R
5. Gate, Post Comp, Amp EQ (5 bands), Boost
6. Motion, Modulation
7. Patch Trim
8. Time module (DLY 1/2, VERB 1/2)
9. Master EQ, Limiter

Parallel FX run fully wet with level in dB. Legacy mix converts to 20·log10, floored at −60. The bass chain is the guitar chain minus Pre FX and Motion.

Delay and reverb:
- Delay styles 0–13: Tape … Reverb.
- Reverb algorithms 0–14: Room … Convolution. Custom IR in Convolution.
- About 150 block presets in `blocks.styx`.

Time module:
- Picks a Delay and a Reverb.
- Tempo sync (`time_sync.rs`): the delay locks from bpm and divisions; the reverb decay rings for `REVERB_BEATS`; modulation rates lock via `MOD_BEATS`.

Compose:
- Module snapshot, then preset snapshot, then patch overrides (`set` / `bypass`).
- Roles: Clean, Crunch, Drive, Lead, Ambient.

Macros:
- Knobs: Drive, Gain, Tone, Comp, Mod, Delay (5 sub-knobs), Reverb (5), Width.
- Relative to the patch: rest at 0.5, offset −1..1. A macro move is never stored as an override.
- Response curves resolve module, then block preset, then seed, then default.

Freeze:
- Renders the Core on NAM's `v3_0_0.wav` at 48 kHz and trains an A2 model; the Gate stays live; A/B compare between live and frozen.

Library and assets:
- Library is styx: `default-config/`, `default-config-bass/`, profiles blues/metal/rock/test/worship; `factory.txt` hashes.
- Captures are embedded only in debug non-wasm builds; release and web stream them from the rig store.
- DI clips (3 WAVs, 1.3 MB, in git).

Bass rig: Aguilar Tone Hammer captures, PARALLAX, JHS Kilt.

Other surfaces:
- Headphone mixer process (`signal-phones`).
- `/watch/v1` SSE.
- Web bundle with content-addressed assets.
- MCP server (feature `mcp`).

**Old tests and references:**
- 2 tests: library moves into its book; missing phones mixer reported once.
- `tests/golden/blues-chains.txt` (555 lines: 15 Blues patches as `name | nam= | ir= | bypassed= | params`) has **no reader**.
- `ship-library.sh` calls a `record_factory` test that does not exist.
- Benchmarks as examples: `rig_bench`, `patch_bench`, `switch_bench`, `freeze_bench`, `startup_cost`, `latency_probe`.

**The check:**
1. A test that builds every factory patch's chain and compares it to `blues-chains.txt`. This file **is** the spec of the chain builder; extend it to every profile by capturing from the old build.
2. **Old vs new render** of each factory patch on the 3 DI clips with captures from `rig-models` (available on airlock): ≤ −100 dBFS, or bit-exact (same valverig code).
3. Patch-switch test: no gap, tails ring.
4. Pure tests for compose layering, macro offset rules, time-sync formulas.
5. The two old tests.

**Size estimate: about 15–17k.**
- `session.rs` is **10,825 lines (44% of the crate)** of service plumbing for 191 methods; it should become about 2k with `#[architect::service]`.
- Profile and node models are two representations of one chain (`nodes.rs` 674 converts between them); keep one.
- Macros (3.0k), compose (1.6k) and time-sync are logic and stay.

**Depends on:** `shared/rig`, `rig-engine`, `neural-amps`, `dsp/delay`, `dsp/reverb`, `dsp/eq`, `dsp/dynamics`, `processor`.

**Risk: high.** It has 2 tests today, so parity must be built from captured goldens before any code moves. The captures are private and release builds stream them.

### instruments/neural-amps

**Old code: 9,150 lines.** valverig-nam 5,989 + signal-nam 1,788 + tone3000 1,373.

**Behaviours:**

`.nam` formats read:
- JSON 0.5.0–0.7.0.
- WaveNet, every generation (gated, bottleneck, groups, per-layer kernels, FiLM, heads), A1 and A2 (fast path), LSTM, `condition_dsp`, `SlimmableContainer` (full width only), `Sequential`.
- Linear and ConvNet are recognised and **refused**.

Real-time behaviour:
- `reset()` allocates; `process` is allocation-free and panics if called before `reset`.
- AVX2/AVX-512 paths are bit-identical to the 4-lane path.

Library (signal-nam):
- sha256 identity, `nam/catalog.json`, tag inference, IR header probe.
- TONE3000 provenance kept (creator, licence, URL; the API terms require it).
- `NAM_LIBRARY_PATH`.

TONE3000 client:
- Search, tone, models, download, user, OAuth PKCE exchange and refresh.
- Consumer: `studio-connect/views/rig/tone3000`.

**Old tests and references:**
- valverig: 138 tests, **not compiled**, reference vectors not vendored.
- Upstream C++ parity lives in the external `neural-amp-modeler` (`tests/parity.rs`, needs `--features cpp`, tolerance `max_abs < 5e-4·max(rms,1)`, rel < 2e-3, over `NeuralAmpModelerCore/example_models/*.nam`).
- A local clone exists on airlock at `/Volumes/build-disk/development/neural-amp-modeler-rs`, commit `2803578`. Studio pins `bd6a156`.
- tone3000: 32 tests.
- signal-nam: 0 tests.

**The check:**
1. valverig's 138 tests compiled and passing. This needs its upstream `assets/` vectors: location not determined.
2. NAM parity against C++ over the 9 example models with the tolerance above.
3. The 8 frozen Cores and every `rig-models` capture load, and render bit-exact against the old build.
4. The 32 tone3000 tests, offline.
5. New tests for signal-nam: catalogue round trip, chunk rewrite.

**Size estimate: about 9k, no shrink.** It is vendored algorithm code. Excluding vendored crates from the count would be honest; it's an orchestrator decision.

**Depends on:** `audio`, `processor`.

**Risk:** medium. The reference data is missing, and the pinned upstream is not the local clone.

### instruments/synth

**Old code: 12,490 lines.** synth 4,642 + synth-rig 873 + `sampler/native` 5,263 + `node_render` 1,712.

**Behaviours:**

"Signal Engine" layer:
- 4 modules, each Source → 2 filters → Amp → FX rack.
- Sources: sample with ADSR and unison, or a native oscillator.
- 4 LFOs (sine, triangle, saw, square, S&H; plus SawDown in `native/control`), 2 mod envelopes.
- Destinations: pitch, cutoff, resonance, level, pan, width.
- 8 macro groups; arpeggiator; mod matrix and send buses (`node_render`).

Omnisphere import:
- `.prt_omn` / `.mlt_omn`; 37,006 factory patches parse with 0 failures.
- Native: wavetables (64×4096), 70 filter types fitted to the plugin (`15 Hz × 2^(9.55·v)`), breakpoint ADSR, waveshaper, frequency shifter.
- **Pass-through placeholders:** Unison, FM, Ring Mod, Granular, FX parameter values.

Gig Performer `.gig` reader.

City Grand modal/waveguide piano in `native/`. MPE: none.

**Old tests and references:**
- 1 test (`gig_extract`, ignored, needs `GIG_FILE`).
- The `#[ignore]` audible tests the spec mentions are gone.
- `tools/omni_probe/` calibrates against the real Omnisphere through daw's `omni_render`, with data at `$FTS_SAMPLED_ROOT/Synth/Omnisphere-Measurements/` (external).

**The check:**
1. A parse test over the Omnisphere factory library: 37,006 patches, 0 failures. Needs the library.
2. Old vs new render of N patches (pick 20, fixed MIDI) ≤ −100 dBFS.
3. Pure tests for the filter-cutoff law and LFO shapes.
4. The `gig_extract` test.

**Size estimate: about 10.5k.** The import (2.9k) and native DSP stay; the synth-rig backend goes.

**Depends on:** `processor`, `midi`, `sampler-core` (sample sources), `dsp-core`.

**Risk:** medium. There are almost no tests, and its data is on AudioHaven only.

### instruments/keys

**Old code: 29,408 lines.** keys 6,471 + wurli 20,742 + sampler keys 2,195.

**Behaviours:**

Lanes and engines:
- Every lane is a Signal Engine layer.
- Sources: Keyscape packs (STEAM extraction), Omnisphere soundsources, NI pianos (Grandeur, Maverick, Gentleman, Giant, Giant Cinematic) split into Piano and Resonance packs (`specs/ni-pianos.styx`).
- NI piano laws: Color/Dynamic Range, release tables.
- **Organ: no model.** The Organ engine lanes are empty, and `Rotary` is a passthrough.

Wurlitzer 200A (openwurli):
- 7-mode reeds, hammer, electrostatic pickup, MLP correction, 2× oversampler, DK preamp (legacy 8-node by default), Twin-T tremolo (melange), power amp (**behavioural `legacy-power-amp` by default**), speaker; 64 voices.
- The melange power amp (`gen_power_amp.rs`, 11,792 lines) and the melange preamp (`gen_preamp.rs`, 2,883 lines) are compiled into the shipping build only through non-default features.

Worship profile:
- 7 engines, 5 stacks (Spotlight, Verse, Energy, Hooks, Underscore), fader −60..+6 dB.

Storage:
- Profiles, user presets, pack levels (−18 LUFS target, max trim 32) and MIDI learn in `~/.config/signal/keys/*.styx`.

**Old tests and references:**
- **0 tests.**
- `wurli/tests/baselines/alias_audit_v0_5_1.json` (1,746 B) is orphaned; its test was not vendored.
- 17 probe examples.

**The check:**
1. Restore the alias-audit test against that JSON (notes 72/84/91, velocity 120, 44.1 kHz).
2. Old vs new render of the Wurlitzer and of each NI piano and Keyscape preset ≤ −100 dBFS.
3. Pure tests for the Color law (`keys.piano.color.*` spec ids) and the pack-level trim.

**Size estimate: about 11k.**
- Keys backend 5.1k → about 2k.
- Wurlitzer, default features only: 20.7k → about 6.1k. Dropping the two unused generated solvers is a decision; it's reversible.
- Pianos 2.2k stay.

**Depends on:** `sampler-core`, `synth`, `processor`.

**Risk:** medium. There are no tests, and the libraries are only on AudioHaven or a local `Libraries/`.

### instruments/drums

**Old code: 4,120 lines.** drums 2,757 + ekit 1,155 + kontrol 208. Kontrol goes to `control/`.

**Behaviours:**

Kits:
- A kit is a `.signalpreset`: one engine per piece, GM routing, mic layout.
- Swappable pieces are `.signalengine` files grouped by `engine_type`.
- Mic tracks: close mics to master, overheads and rooms to buses.
- Drum-map conversion: StrataPrime / Fts / Ggd → MM2.
- Round robins and velocity come from sampler zones.

Mix import:
- GGD Cradle mix (Lua-table `audio.mixer`).
- MM2 FX mapped to built-in blocks: EQ, Modern/Vintage comp, limiter, reverb, transient, drive.

Other:
- Piece similarity ("similar snare") through signal-space.
- Light Guide colours per piece, with a white flash on hits.
- ekit: 4×4 pads, base note 36, channel 10, deterministic re-roll, morph, lock.

Library roots: `$SIGNAL_DRUM_LIBRARY`, else `Libraries/Drum Kits/GGD Modern and Massive 2`, …

**Old tests and references:** 0 tests. Examples: `swap_probe`, `cradle_dump`, `mix_audit`, `kit_lights`.

**The check:**
1. A Cradle parser test against a mix file. The GGD library on airlock has `Mixes/`.
2. MM2 FX mapping table tests.
3. Old vs new render of a GGD kit groove ≤ −100 dBFS. **Runnable on airlock**: `/Volumes/build-disk/development/libraries/Signal/Drum Kits/GGD Modern and Massive 2`, 862 MB, 13 packs, 13 engines, 31 presets.
4. Pure tests for drum-map conversion.

**Size estimate: about 2.5k.** The backend shrinks; the parsers stay. ekit is not counted (deferred).

**Depends on:** `sampler`, `rig-browser/sound-space`, `processor`, `midi`.

**Risk:** low–medium.

### instruments/fretted

**Old code: 2,171 lines.** signal-fretted 87 + `engine/fretboard.rs` 2,084.

**Behaviours:**
- Shreddage 3.5 Abyss, Argent and Darkwall.
- Zones carry their recording string; the fretboard stage places each note on a string and fret the way the script does.
- Slides, hammer-ons, picking.
- Single mic, channel 0.

**Old tests and references:**
- 0 Rust tests.
- 9 Python scripts: `shreddage_probe`, `shreddage_kontakt` (renders on voyager), `shreddage_null` (`strict_db`, lag ±960 then ±48, **no pass threshold**), `shreddage_kontra`, …
- References in `target/fretted-ab/` on some machine; not in git.

**The check:**
1. Old vs new render per probe mode (sus, stac, harm, rel, legato, slide, chord) ≤ −100 dBFS. Needs the libraries on AudioHaven.
2. Pure tests of string and fret choice from the old trace (capture old traces as goldens).
3. Kontakt null: no regression against a recorded `null.json` baseline. None is recorded in git.

**Size estimate: about 2.1k.**

**Depends on:** `sampler`.

**Risk:** medium. The spec paths are broken today (§5.6).

### instruments/sample-libraries

**Old code: 871 lines** (signal-orchestra), plus 21 committed styx specs (6,040 physical lines of data).

**Behaviours:**
- Library rows: Cinematic Studio Strings, Woodwinds, Brass, Solo Strings; MOJO 2 Horn Section.
- `CSS_CONFIG` holds every CSS number: legato curves, retire crossfades, makeup gains, tune, envelopes, keyswitch map.
- MusicXML → keyflow → offline document render.
- Legato arrival timing verification.

**Old tests and references:**

`tests/kontakt_match.rs`, 6 tests:

| Test | Checks | Tolerance | Runs where |
|---|---|---|---|
| `velocity_zones_match_the_script` | splits `[64,100]` | exact | anywhere |
| `soft_first_note_plays_only_the_body` | | | needs the CSS library |
| `key_between_samples_is_resampled` | rate 2^(109/1200) | ±1e-4 | needs the CSS library |
| `full_level_body_is_plus_2_55_db_over_the_file` | ×1.3414 | ±0.01 | needs the CSS library |
| `body_variant_keeps_sounding_past_the_file_end` | RMS > 0.01 | threshold | needs the CSS library |
| `every_brass_phrase_plays_its_releases` | 4 releases | exact | needs CSB |

The five that need a library **pass vacuously** when it is absent.

The real null suite is `tests/null_suite.sh`, `null_all.sh`, `null_batch.py` and `null_test.py`:
- Per-unit strict residual over Kontakt energy, no lag or gain fix, stereo, 48 kHz.
- `TARGET_DB = -60`, `DET_DB = -100` (only deterministic units are held to target).
- 30 sections in `sections.tsv`; strings modes probe, legato, leg2, marcato, marc2, shorts, pizz, trem, rebow, attack; ext for winds and brass.
- Kontakt renders twice in a headless REAPER on **voyager** (`KONTAKT_HOST`), chains `target/orchestra-ab/chains/fxchain_<tag>.txt`.
- **Current state: strings mean −38.7 dB (2026-11-16), not −60.** The working rule is "a refactor leaves all 50 strings probes unchanged" against the previous `null.json` (`orchestra-kontakt-match` skill).

Also: `perc_null.sh` (Damage, STRIKEFORCE, Symphony Series Percussion) and `kontra_null.sh` (KONTRA trace vs refs).

**The check:**
1. `velocity_zones_match_the_script` passes.
2. The other 5 **must fail, not skip**, when the library is missing on the machine that runs the gate.
3. Old vs new `render_css_live` output nulls ≤ −100 dBFS for every (section, mode) probe. This needs no Kontakt.
4. Kontakt null: per (section, mode), the new engine's `null.json` `strict_db` is within ±0.1 dB of the old engine's on the same Kontakt renders (`SKIP_KONTAKT=1`).
5. Not the −60 dB target: the old engine doesn't reach it either.

**Size estimate: about 0.9k** of Rust; the specs move unchanged.

**Depends on:** `sampler`, `music/chord-charts` (keyflow orchestra).

**Risk: high for the gate.** The references, `_patches` overlays and libraries are off-git (§3).

### instruments/rig-browser

**Old code: 2,574 lines.** signal-space 1,300 + signal-browser 1,274.

**Behaviours:**

Pack header scan:
- `.signalpack`, `.signalblock`, `.signalmodule`, `.signalengine`, `.signalpreset`.
- Reads footers only (the doc claims about 5,000 packs in under a second).
- Filters: instrument, category, text.

Similarity space:
- Audio decoded to mono at 22,050 Hz, at most 1.5 s, leading silence trimmed.
- Features: 48 log bands (floored, mean-centred dB) plus 8 shape features ×3.
- Classes: kick, snare, clap, hat-closed, hat-open, cymbal, tom, perc, fx, other.
- PCA down to ≤ 24 dimensions, then Barnes-Hut t-SNE (perplexity n/12 clamped to 5..40, 750 epochs).
- Cosine KNN; filters scope both the map and the KNN.
- Piece granularity: at most 12 files per piece.
- `.space/{space.json, features.bin}` with magic `SIGSPACE` v1.

**Old tests and references:** 2 space tests, cut in `b79cf3475`. 0 at HEAD apart from 102 test lines.

**The check:**
1. A feature vector of a fixed WAV equals the old one (golden captured from the old build).
2. Reading the old `.space` folders returns the same map, e.g. GGD `Space/pieces.space` on airlock.
3. Deterministic build with a fixed seed.

**Size estimate: about 1.5k.**

**Depends on:** `audio`, `resample`.

**Risk:** low.

### Not ported: legacy signal stack

**Old code: 20,030 lines.** signal, controller, live, storage, import, daw-bridge, content-client, content-library, core-clap.

**Behaviours, kept only as reference:**
- Five-level hierarchy CRUD over SQLite.
- Override-policy resolver.
- Three REAPER gapless switching schemes.
- Variation switching: 1-based, no wrap.
- FabFilter and Valhalla preset translators.
- Content transfer over vox.

**Evidence:** no app root in `Cargo.lock` reaches any of them. `signal-extension` notes the controller is not hosted, and `daw_compat.rs` stubs out the REAPER calls it needs.

**Old tests:** 0 at HEAD. About 790 are recoverable from `b79cf3475^`.

**The check:** none. The parity list records it as dropped, and the owner confirms.

**Risk:** a behaviour the owner still wants could be in here. The candidates are the FabFilter → FTS translators, content transfer for device sync, and Profile/Song/Setlist variation switching.

## 3. External data the tests need

| Data | Needed by | Where it lives | Size | In git / LFS? | thebattleship | airlock | voyager |
|---|---|---|---|---|---|---|---|
| Cinematic Studio Strings, Woodwinds, Brass, Solo Strings (decoded WAVs + `_ksp/` + `_patches/*/{library,section}.styx`) | kontakt_match (5), null suite, CS examples, sample-libraries old-vs-new | `/run/media/AudioHaven/Sampled/Orchestral/Cinematic Series/…` | not measured; CS libraries are tens of GB each (inferred) | no | probably: Linux path, `BIN` is `x86_64-unknown-linux-gnu` (inferred) | **no** (`/run/media` absent) | the Kontakt originals, not the decodes (inferred) |
| MOJO 2 Horn Section | mojo specs, null scripts | `/run/media/AudioHaven/Sampled/Horns/MOJO 2 Horn Section`, Kontakt original `/run/media/AudioHaven/Kontakt/MOJO 2…` (67 GB NKX) | 67 GB+ | no | probably | no | ? |
| Shreddage Abyss, Argent, Darkwall | fretted | `/run/media/AudioHaven/Sampled/Guitar/Shreddage *` | ? | no | probably | no | ? |
| Damage, STRIKEFORCE, Symphony Series Percussion | `perc_null.sh` | `/run/media/AudioHaven/{Kontakt,Sampled}/…/Percussion` | ? | no | probably | no | ? |
| Kontakt reference renders (r1/r2 per section/mode) and `null.json` baselines | null suite | `target/orchestra-ab/sec/<tag>/<mode>/` and `target/fretted-ab/` on the machine that ran them | ? | **no**, not even the baselines | if previously run (inferred) | no | the renders are made there |
| Factory Kontakt FX chains | null suite | `target/orchestra-ab/chains/fxchain_<tag>.txt`; voyager `~/orchestra-ab/` | small | no | ? | no | yes |
| Kontakt + REAPER + Native Access licence | making references | voyager (`192.168.1.10`), GUI, "only when the user says voyager is free" | licensed | — | no | no | yes, but not unattended |
| KONTRA, `kontra-inspect`, `nkx-extract` | decode, `kontra_null.sh` | `/run/media/Development/{KONTRA, KONTRA-inspect-vars, FastTrackStudio-legacy/nkx-extract}` | ? | separate repos, local branches not pushed | yes (inferred) | no | no |
| CSS A/B refs (`CSS Param Test.wav` …) | `tests/css-ab/score.py` | `/run/media/AudioHaven/Signal/Reference/CSS` | 78–320 MB each | no | probably | no | rendered there |
| Keyscape, Omnisphere, NI piano packs | keys, synth | `$FTS_PACK_LIBRARY` (default `/run/media/AudioHaven/Signal/Libraries`), `$FTS_SAMPLED_ROOT` | large | no | probably | no | ? |
| Omnisphere factory patches + measurements | synth parse check, omni_probe | `…/Spectrasonics-Patches/Omnisphere/…`, `…/Omnisphere-Measurements/` | ? | no | probably | no | ? |
| GGD Modern & Massive 2 (signalpacks, engines, presets, Mixes, Space) | drums old-vs-new, Cradle parser, space | airlock: `/Volumes/build-disk/development/libraries/Signal/Drum Kits/GGD Modern and Massive 2` | 862 MB | no | ? | **yes** | ? |
| `rig-models` (guitar and bass NAM captures + IRs) | amp-sim old-vs-new, guitar debug builds | private repo `rig-models` → `rig-library/{guitar,bass}/models` via `just assets` (`assets.txt`); clone on airlock `/Volumes/build-disk/development/rig-models` @ `e2b274a` | 49 MB (118 `.nam`, 5 `.wav`) | private repo | if cloned | **yes** | ? |
| Frozen Cores (8 `.nam`) | amp-sim, neural-amps | `rig-library/guitar/frozen/` | 2.4 MB | **yes, plain git** | yes | yes | yes |
| Guitar DI clips (3 WAVs) | amp-sim renders | `rigs/guitar/default-config/di/` | 1.3 MB | yes | yes | yes | yes |
| NAM C++ example models | NAM parity | `neural-amp-modeler-rs/NeuralAmpModelerCore/example_models/` (9 files); clone on airlock @ `2803578`, Studio pins `bd6a156` | 114 MB repo | external public repo | if cloned | yes | ? |
| valverig `assets/vectors/`, `expectations.txt` | valverig's 138 tests | upstream valverig-nam; not vendored | ? | no | ? | not found | ? |
| `SIGNAL_TEST_NAM` capture | 2 ignored signal-core tests | any `.nam` | | | yes | yes | yes |
| FTS family CLAP bundles | 4 ignored core-clap tests | `SIGNAL_FAMILY_CLAPS` | | | | | (not ported) |

**Null tests tonight:**
- **Can run anywhere:** `velocity_zones_match_the_script`; every in-crate unit test above; `document_player.rs`.
- **Can run on airlock** (data present): old-vs-new render nulls for amp-sim (rig-models + DI clips + frozen Cores) and drums (GGD); NAM parity against the C++ example models, if the C++ core builds.
- **Thebattleship only** (inferred: AudioHaven is a Linux mount): the 5 library-gated `kontakt_match` tests, old-vs-new for orchestra, fretted, keys and synth, and `null_suite.sh` with `SKIP_KONTAKT=1`, if old Kontakt renders exist in its `target/`.
- **Cannot run tonight:** anything that makes new Kontakt references. That needs voyager's GUI REAPER/Kontakt and the owner's say-so, so **the Kontakt null rows cannot close tonight** unless thebattleship already holds both the Kontakt renders and `null.json` baselines from the old engine.

## 4. Self-describing libraries: how articulations are described today

They are already mostly data, not code. Articulation names almost never appear in engine code (1–2 literals per file, mostly in `pack_cli.rs`). The data is in three places:

1. **Library specs in git**: 21 styx files, 6,040 physical lines. The shared structure is articulations, `cc58_map` keyswitches, legato engine parameters, curves, envelopes and defaults.

   | File | Lines |
   |---|---|
   | `rigs/orchestra/specs/cinematic-strings.styx` | 1,236 |
   | `rigs/orchestra/specs/cinematic-solo-strings.styx` | 1,166 |
   | `rigs/orchestra/specs/cinematic-woodwinds.styx` | 1,081 |
   | `rigs/orchestra/specs/cinematic-brass.styx` | 1,016 |
   | `rigs/orchestra/specs/mojo2-horns.styx` | 249 |
   | `rigs/orchestra/specs/pacific-ensemble-strings.styx` | 182 |
   | `rigs/orchestra/specs/cinematic-piano.styx` | 166 |
   | `rigs/orchestra/specs/pacific-brass.styx` | 67 |
   | `rigs/orchestra/specs/pacific-solo-strings.styx` | 37 |
   | `rigs/orchestra/specs/*-packs.styx` | 8 pack manifests |
   | `rigs/keys/specs/ni-pianos.styx` | 103 |
   | `rigs/fretted/specs/shreddage-{abyss,argent,darkwall}.styx` | 270 in total |

   The schema is `sampler/src/spec.rs` (`LibrarySpec`, 5,007 physical lines).
2. **Per-instrument zones and overlays, NOT in git:**
   - `<library root>/_patches/<instrument>/library.styx` holds the zones, synced from the decoded `zones.tsv`.
   - `section.styx` holds the overlay: articulation overrides, legato knobs, `rr_per_key`, gain, pan, players, start/mirror CCs, vibrato controller, fretboard.
   - Both live on AudioHaven, generated by `rigs/orchestra/tests/{css_section_spec,csw_instrument_spec,csb_instrument_spec,csss_instrument_spec,mojo_instrument_spec}.py` from `nkx-extract` output (`_ksp/<NKI>/zones.tsv`, `groups.json`, `script_N.ksp`, `persistent_N.tsv`).
   - About 30 instruments (`sections.tsv`).
3. **A copy of the spec embedded in each `.signalpack`** at build time, read in preference to the source, so it drifts (`sampler/tests/css-ab/README.md`).

**Still in code, per library:**
- Library rows (name, root, spec) in `signal_orchestra::LIBRARIES` and `signal_fretted::LIBRARIES`, with **hard-coded `/run/media/AudioHaven/…` roots**.
- Script behaviour that the spec only parameterises: `kontakt_legato.rs` and `kontakt_marcato.rs` (CSS), `script_legato.rs` and `players.rs` (MOJO), `phrase.rs` (CSB Taka), `fretboard.rs` (Shreddage), `piano_release.rs` (NI), all hand-ported from KSP.

**What changes for `sampler-library`:**
- The contract has to hold the spec schema. That is a large contract: 5k lines today, with about 150 fields.
- Library rows become data (an index file or a scan), not `const` arrays.
- The off-git overlays need a versioned home, for example an asset repo in `assets.txt`, or they stay "describes itself" in name only.
- The `.signalpack` embedded copy needs a precedence rule.
- "Describes its own articulations" cannot cover script behaviours. Those stay as named legato/phrase *engines* that a spec selects (`LegatoStyle::{Css, Pacific}`, script legato), so `sampler-core` keeps per-vendor engine code.

## 5. What the plan gets wrong or misses

1. **There is no crate that runs a rig's chain.** amp-sim, synth and keys depend on `rig` (a contract), but signal-core's work has no home in the plan: lanes of blocks, sample-accurate parameter/macro splitting, graph swap, 8 macros, `SignalState`. Either a rig is a sub-graph in `graph-engine` (then `graph-engine` needs nested graphs and macro modulation), or add `instruments/shared/rig-engine`.
2. **The rig performance layer collides with the shell's setlists.** The guitar, bass, keys and drum rigs each have profiles, stacks, songs → parts, setlists and footswitches. The 191-method guitar service is mostly this. The plan puts setlists in app-shell and says the engine doesn't know what a setlist is. Decide whether a rig's songs and setlists are rig data, in `shared/rig`, or the shell's.
3. **`processor` has no lookahead.**
   - The orchestral match depends on `PlayMode::Lookahead` / document mode: legato prefire reads the coming notes from a `TrackDocument`, and the null tests use `SIGNAL_NO_PREFIRE` and `SIGNAL_ARRIVAL_SEMANTICS`.
   - A block-only processor cannot do that. Either `midi-item-player` hands instruments future events with declared lookahead, or the processor contract grows a "read ahead" port.
   - The weakness list doesn't mention this.
4. **Streaming and sample files have no crate.** `fts-sample` (`daw/audio/sample`, 7,975 physical lines: streaming, mmap, `.signalpack` format, resampling on load) is shared by the sampler, media and IR loading. The plan's `media`/`media-store` and `sampler-core` both need it; add a `sample-stream` library.
5. **The sampler isn't one feature.** It hosts the guitar rig (`rig.rs`), keys, the synth composition tree (`native/`, `node_render/`), NAM, the convolver and pack tooling. `sampler-core` "depends on audio, dsp-core, sampler-library" today means also fts-sample, keyflow and openwurli. The table in §2 gives the split.
6. **Paths have been broken since the monorepo move.** These are bugs to fix, not port:
   - `rigs/fretted/src/lib.rs` spec paths: `features/rigs/fretted/specs/…` via `checkout_path`, a folder that doesn't exist (`spec_path()` resolves to a missing file; inferred).
   - The same stale `CSS_CONFIG` in 14 sampler examples.
   - The null scripts compute the repo root as 4 levels up, which is now `crates/studio-engine`.
7. **"Port the tests first" mostly finds nothing to port.**
   - Of 341 test functions, 138 are not compiled.
   - The guitar rig has 2 tests; keys, drums and synth have 0.
   - About 1,050 tests were deleted on 2026-10-24.
   - The real Kontakt tests are Python with **no pass threshold** (strings at −38.7 dB, against a −60 dB target).
   - So parity has to be built: (a) recover the cut tests, (b) capture old-engine goldens and renders before code moves, (c) gate Kontakt rows on no regression against old-engine `null.json`, not on −60 dB.
8. **Kontakt support is not in this repo.** NKI/NCW/NKX decoding is `nkx-extract` (FastTrackStudio-legacy); KSP ground truth is KONTRA (local branches). Neither is in the plan. Its "sample library formats" are, in practice, styx + WAV/FLAC + `.signalpack` + SFZ zones.
9. **Compatibility of saved state.**
   - Projects store `FTS Signal Rig` / `FTS Bass Rig` / `FTS Kit Mic` states (JSON) and `com.fasttrackstudio.signal` CLAP state (`"signal-state"` + 256 slots).
   - The rig library is styx (`<config>/signal/rig/`) or a Loro book (`<dir>.session`).
   - `project-import` must read all of these; the plan's weakness 8 covers new kinds, not these.
10. **Placeholders the plan may count as features:** native Drive, Phaser and Rotary are passthrough; Organ has no model; Omnisphere Unison/FM/Ring/Granular pass through. Parity is "passes through", not "emulates".
11. **Misplaced in the plan:**
    - Kontrol Light Guide is a control surface (`control/control-surfaces`).
    - The rig MCP server (guitar feature `mcp`) belongs to `control/actions`.
    - `vst_chunk.rs` (REAPER NAM-plugin state) belongs to `project-import`.
    - signal-space has no folder (use `rig-browser`).
    - `tone3000` is a network implementation, not part of amp-sim.
12. **wasm:** sampler, keys lanes, the guitar rig (`signal_rig_page.rs`) and `web-audio-worklet` build for wasm32 today. The instruments folders must keep a wasm build (`stream_wasm`, 768 MB budget).
13. **The README's numbers for `sampler` count physical lines.** "sampler (77,520 lines)" is physical `src/` lines; the `count.py` code figure is 54,737. Use one measure.
14. **Vendored code counts.** openwurli (20.7k) and valverig (6.0k) are vendored upstream code. Decide whether "fewer lines" counts them; porting them shrinks nothing except the unused generated wurli solvers.

## 6. Totals for this slice

| Feature (plan folder) | Old code | Expected new | Basis |
|---|---|---|---|
| instruments/shared (+ rig-engine) | 18,514 | about 10,500 | host bootstrap, signal-fx wiring and perform duplication go; graph and CLAP extension stay |
| instruments/sampler | 37,783 | about 27,000 | voices and spec stay; hosting and `api/` shrink |
| instruments/amp-sim | 30,385 | about 16,000 | `session.rs` 10.8k of plumbing; two chain models become one |
| instruments/neural-amps | 9,150 | about 9,000 | vendored algorithms |
| instruments/synth | 12,490 | about 10,500 | synth-rig backend goes |
| instruments/keys | 29,408 | about 11,000 | 14.7k unused generated wurli; backend shrinks |
| instruments/drums (+ kontrol → control/) | 4,120 | about 2,700 | ekit deferred (1,155 not counted as new) |
| instruments/fretted | 2,171 | about 2,100 | |
| instruments/sample-libraries | 871 | about 900 | specs are data |
| instruments/rig-browser | 2,574 | about 1,500 | database browser not ported |
| not ported (legacy stack) | 20,030 | 0 | no app reaches it |
| **Sum** | **167,496** | **about 91,000** | |

Check: 18,514 + 37,783 + 30,385 + 9,150 + 12,490 + 29,408 + 4,120 + 2,171 + 871 + 2,574 + 20,030 = **167,496** = `count.py --total`.

About 34.7k of the 76k reduction comes from code that is dropped, not rewritten shorter: 20.0k of legacy and 14.7k of unused generated code. On the ported code alone, the estimate is 132.8k → 91k (about −31%). All new figures are estimates (inferred), not measurements.
