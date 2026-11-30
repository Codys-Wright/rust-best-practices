# Parity: the DSP slice

**Scope:** the old crates under `crates/studio-engine/dsp`, `crates/studio-engine/analysis`, `crates/studio-engine/plugins` and `crates/studio-connect/plugin-ui`, as of `FastTrackStudios/studio` `6985ad98f9e3d481be7f26eb446b625ecda7abb1`. That is **52 crates and 227,856 code lines**.

**Inputs:**
- Read from a detached worktree of that commit.
- Lines are counted with `proposals/studio/count.py`.
- Dependents come from every `Cargo.toml` in the workspace (path and `workspace = true` dependencies, dev and build included).
- The old tests that are no longer in the tree come from `git show b79cf3475^:<path>`.

Cells marked "(inferred)" were not read directly.

**Three facts change how to read everything below:**

1. **Most of this slice's tests were deleted, not lost.**
   - Commit `b79cf3475` ("cut tests to core", 2026-10-24) removed 341,531 lines repo-wide.
   - For this slice's code as it stood then (`features/dsp/*`, `features/ui/{fts-audio-ui,plugin-faces,plugin-core}`, `features/preset-browser`, `features/editing`, `apps/plugins`), `count.py --total` gives **62,484 test lines and 2,316 test functions**.
   - At `6985ad98f` the slice has **12,418 test lines and 413 test functions**, and `dsp` (63k lines) has 29.
   - **The parity check for this slice is mostly "bring back what b79cf3475 removed and make it pass".** The files are named below.
2. **206 golden reference renders are in the tree but no test reads them.**
   - They sit in `crates/studio-engine/dsp/dsp/{comp,delay,eq,reverb,saturate}/tests/golden/` (3.6 MB).
   - The `golden.rs` tests that read them are in `b79cf3475^:features/dsp/<family>/tests/golden.rs` (50 test functions).
   - These, plus 4 live goldens, are this slice's reference renders. There are **no null tests against other products in the tree**. The mic golden is "renders as recorded" against private `.micm` captures and silently passes without them.
3. **The same 15 effects are wrapped four times, and two of the wrappers share plugin IDs.**
   - The wrappers are the `fts-model-*`/`fx/*` nice-plug plugins, `family-clap` over `plugin-processors`, the `Native*` types in `signal-effects`, and `signal-effects::engine::Embedded` hosting the first in-process.
   - All six `fts-model-*` declare the same CLAP id and VST3 class id as the `family-clap` shell of the same name (`com.fasttrackstudio.comp` / `FtsCompPlugin001` in `dsp/effects/models/comp/src/lib.rs:438,451` and `plugins/fx/comp/src/lib.rs:12-13`).
   - Only the shells are bundled (`just plugins-bundle` looks under `plugins/`).
   - The new layout must choose which one a saved project's plugin id means.

## 1. Crate table

Columns: code / test / #tests are from `python3 count.py <dir>`, one row per `Cargo.toml`. "Users" counts workspace crates that depend on it; "users: 0" is the evidence for "not ported".

| Old crate (package) | code | test | #tests | What it is | Where it goes | Verdict |
|---|---|---|---|---|---|---|
| studio-engine/dsp/dsp (`dsp`) | 63,185 | 2,221 | 29 | Every effect algorithm, behind 30 cargo features (section 2). 31 users | `features/dsp/<family>/<family>` (sound) and `<family>-params` (profiles, configs), one family per top-level module: section 3 | **port**, split per family |
| studio-engine/dsp/dsp-core (`dsp-core`) | 5,423 | 2,400 | 183 | Biquad, delay line, envelopes, smoothing, LFO, oversampling (Lanczos 2/4/8×), loudness (BS.1770), meters (LUFS, K, phase, true peak, spectrum), modulation, golden harness, counting allocator. 23 users | `features/dsp/shared/dsp-core`. Meters → the engine's `meter`. golden + alloc → a test-support crate in `dsp/shared` | **port** (tests come along) |
| studio-engine/dsp/effects (`signal-effects`) | 6,851 | 0 | 0 | Engine-side effects: `Native*` daw `PluginInstance`s with their own `ParamSpec` tables (one 6,203-line lib.rs), `factory.rs` (`signal.fx.*` ids), `engine::Embedded<P>` hosting the nice-plug plugins in-process. 11 users | Registration → each family's processor plus the `studio-engine` assembly's fx-host registry. ParamSpec tables → `<family>-params` | **rewrite** (no tests to port; behaviours listed in section 3) |
| dsp/effects/models/comp (`fts-model-comp`) | 354 | 0 | 0 | nice-plug comp plugin: `stack::pool` of `dsp::comp`, 48 param ids × 8 stages, plugin-ui editor. Only user is signal-effects | `features/dsp/dynamics/dynamics` (processor) + `apps/fx-plugins` | **rewrite** (wrapper) |
| dsp/effects/models/delay (`fts-model-delay`) | 221 | 13 | 1 | Same shape for delay (18 ids × 8) | `dsp/delay/delay` + fx-plugins | **rewrite**; the 1 test → `delay-params` |
| dsp/effects/models/eq (`fts-model-eq`) | 552 | 0 | 0 | Same for EQ (77 ids, stereo aux in, `MAX_STAGE_LATENCY` 4096) | `dsp/eq/eq` + fx-plugins | **rewrite** |
| dsp/effects/models/gate (`fts-model-gate`) | 433 | 49 | 2 | Gate with stereo sidechain and per-mode lookahead (no stack) | `dsp/dynamics/dynamics` + fx-plugins | **rewrite**; 2 tests → `dynamics-params` |
| dsp/effects/models/reverb (`fts-model-reverb`) | 286 | 36 | 2 | Reverb (34 ids × 8; IRs reload per stage) | `dsp/reverb/reverb` + fx-plugins | **rewrite**; 2 tests carried |
| dsp/effects/models/saturate (`fts-model-saturate`) | 330 | 0 | 0 | Saturation (15 ids × 8, oversampler latency) | `dsp/saturation/saturation` + fx-plugins | **rewrite** |
| studio-engine/dsp/plugin-processors | 3,176 | 800 | 27 | Headless effects behind one `Processor` trait: `ParamSpec` tables, expression language, `.styx` algorithm files (4 built-in), dyn-EQ, transient, gain, trigger. Users: family-clap, signal-clap, signal-core, signal-core-clap | Processor trait → `foundation/processor`. ParamSpec → `<family>-params`. `.styx` algorithms: no slot in the plan (section 5). **Shared with the signal/instruments worker** (signal-core depends on it) | **rewrite**; 27 tests carried |
| dsp/stretch/stretch-abi | 285 | 0 | 0 | C ABI vtable (`daw_stretch_vtable`, ABI v1) + libloading host | `features/dsp/stretch/stretch` (the contract, as a Rust trait). Dynamic loading: no, per the default for open decision 3 | **rewrite** |
| dsp/stretch/stretch-pv | 788 | 0 | 0 | Phase-locked phase vocoder; `map::render` with anchors. Used by daw-standalone (`stretch_render.rs`) as an rlib | `dsp/stretch/stretch-pv` | **port**; old `quality.rs` (7) + `no_alloc.rs` (1) + 3 inline come back from b79^ `features/dsp/stretch` |
| dsp/stretch/stretch-wsola | 537 | 0 | 0 | WSOLA stretcher. `src/wsola.rs` is **byte-identical** to `dsp/src/pitch/wsola.rs` (difflib ratio 1.00, 404/404 lines) | One copy only, in `dsp/pitch` or `dsp/stretch` | **not ported as a crate**: users 0 in any manifest, reached only by dlopen in an ignored test |
| dsp/stretch/stretch-host-tests | 0 | 94 | 1 | `#[ignore]` dlopen-and-swap test | Becomes a conformance test on the `stretch` contract (every engine renders, RMS sane) | **not ported** (tests the ABI that goes away) |
| analysis/editing (`editing`) | 1,703 | 0 | 0 | Quantize, groove, drum fills, comping, seams, level for a recorded performance. 5 users (engine-*) | `features/project/editing-tools` (to add) | **port**; 67 old inline tests at b79^ `features/editing` |
| analysis/keyflow-daw-analysis | 339 | 0 | 0 | `MidiCharts` RPC: chord detection and chart text over the daw client. 1 user (engine-domain) | `features/music/chart-analysis` (to add; music worker) | **rewrite** (the RPC wiring goes; the detection calls keyflow) |
| analysis/onnx-env | 34 | 0 | 0 | The single ort `Environment` (`ORT_DYLIB_PATH`). Users: rhythm-hits, vendor/cbx | `features/dsp/analysis` (a private module of `hits`) | **port** |
| analysis/pitch-core | 1,610 | 0 | 0 | YIN, note segmentation and tracking, scale snap, "DNA" polyphonic estimate, pitch-blob model, WORLD resynthesis (`render`, world-sys). Users: tune-plugin, pitch ext, signal-effects, expression-editor | `features/dsp/analysis/pitch-detect` (detection) + `features/dsp/pitch` (correction/render, i.e. Tune) | **port**; 19 old tests at b79^ `features/dsp/tune/tests/{detect,dna,tracker,basic_pitch_probe}.rs` + inline |
| analysis/rhythm-bench | 1,835 | 27 | 2 | Benchmark CLI over a hard-coded `/run/media/...` album corpus. Users: 0 | `xtask` or `tools/` beside `dsp/analysis` | **not ported as a crate** (users 0; needs a private corpus). Keep its metrics (onset F-measure at 20/50 ms) as a bench |
| analysis/rhythm-daw-live | 404 | 0 | 0 | Batch hybrid quantize through live daw services. **Excluded from the workspace** (`Cargo.toml:12`); stale path, does not build (inferred) | — | **not ported** (excluded, users 0) |
| analysis/rhythm-editing | 2,066 | 1,394 | 38 | Slip-vs-stretch hybrid planner, hit placement, drum-edit `plan`, group render. Users: rhythm ext, rhythm-bench | `features/project/editing-tools` | **port**; 38 tests carried |
| analysis/rhythm-hits | 1,861 | 0 | 0 | Drum hit/beat detector registry: kit-fusion, envelope-gate, ADTOF (5 variants, ONNX), Beat This. 7 users | `features/dsp/analysis/hits` | **port**; 19 old tests at b79^ `features/dsp/hits` |
| analysis/stem-separation (`stem-seperation`) | 312 | 67 | 2 | Runs the external `audio-separator`/`demucs` executables. Its own Cargo.lock and flake. Users: 0 | No feature in the plan | **not ported** (users 0). If wanted, a `tools/` binary |
| analysis/tempo-map | 3,547 | 1,174 | 49 | Tempo map from stems: onsets, beat tracking, snap, backbeat phase, repair, bar-1 candidates, meter, one point per bar; CLI. 1 user (studio-tempo-map ext) | `features/project/tempo` as a library `tempo-detect` (not in the plan: section 5) | **port**; 49 tests carried |
| plugins/family-clap | 501 | 0 | 0 | `family_clap!`: generic CLAP/VST3 over a plugin-processors family; 192 parameter slots named by the loaded algorithm | `features/engine/plugin-hosting/plugin-shell` | **rewrite** |
| plugins/fx/comp (`comp-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `comp`, `com.fasttrackstudio.comp`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/dynamics` | **rewrite** (1 line) |
| plugins/fx/delay (`delay-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `delay`, `com.fasttrackstudio.delay`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/delay` | **rewrite** (1 line) |
| plugins/fx/eq (`eq-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `eq`, `com.fasttrackstudio.eq`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/eq` | **rewrite** (1 line) |
| plugins/fx/gate (`gate-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `gate`, `com.fasttrackstudio.gate`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/dynamics` | **rewrite** (1 line) |
| plugins/fx/reverb (`reverb-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `reverb`, `com.fasttrackstudio.reverb`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/reverb` | **rewrite** (1 line) |
| plugins/fx/saturate (`saturate-plugin`) | 8 | 0 | 0 | `family_clap!` shell, family `drive`, `com.fasttrackstudio.saturate`; bundled. Users: 0 | `apps/fx-plugins` entry for `dsp/saturation` | **rewrite** (1 line) |
| plugins/fx/eq-standalone | 463 | 0 | 0 | Standalone Blitz EQ app with live capture. Users: 0; named in `xtask/clap-host` and `plugin-ui/src/eq/ui/cheatsheet.rs` | — | **not ported** (dev harness, users 0). Decision noted in section 5 |
| plugins/fx/level | 189 | 0 | 0 | Vocal leveler plugin (5 params) | `dsp/vocal-leveling` + fx-plugins | **rewrite** |
| plugins/fx/limiter | 224 | 0 | 0 | Limiter (5 params; 4× true-peak estimate) | `dsp/dynamics` + fx-plugins | **rewrite** |
| plugins/fx/meter | 275 | 0 | 0 | Meter plugin (0 params; its own editor over plugin-core meters) | `dsp/metering` (not in the plan) + fx-plugins | **rewrite** |
| plugins/fx/mic | 427 | 0 | 0 | Mic modeller (22 params) | `dsp/mic-modeling` + fx-plugins | **rewrite** |
| plugins/fx/modulation | 223 | 0 | 0 | Chorus/trem/wah (11 params) | `dsp/modulation` + fx-plugins | **rewrite** |
| plugins/fx/pitch | 197 | 0 | 0 | Pitch shifter (5 params) | `dsp/pitch` + fx-plugins | **rewrite** |
| plugins/fx/trigger | 315 | 0 | 0 | Drum trigger → MIDI notes (12 params, defined in plugin-ui) | `dsp/drum-trigger` + fx-plugins | **rewrite** |
| plugins/fx/tune | 222 | 0 | 0 | Pitch correction over pitch-core (5 params) | `dsp/pitch` + fx-plugins | **rewrite** |
| plugins/fx/unison | 205 | 0 | 0 | Unison/detune (8 params) | `dsp/pitch` + fx-plugins | **rewrite** |
| plugins/guide (`guide-plugin`) | 255 | 0 | 0 | Click and count-in plugin, MIDI in (7 params). Bundled | `items/chord-charts` guide-player (music worker) + a bundle entry | **rewrite**; listed here for the bundle |
| plugins/plugin-core | 8,759 | 74 | 5 | nice-plug framework: `fx/` parameter trees per effect (3,602: the real param ranges/defaults/units), `canvas/` widgets (3,647), `meters/` (969), `editor/`, `ui/`, `feed`, `time_params`. 16 users | `fx/` → `<family>-params` contracts. canvas/meters/editor → `ui/kit` on Frame. feed → plugin-shell | **rewrite**; 5 tests carried |
| plugins/signal/nam (`nam-plugin`) | 478 | 0 | 0 | NAM amp player (2 params) + tone3000 browser | `instruments/neural-amps` + `apps/signal-plugin` (instruments worker) | accounted here; **rewrite** there |
| plugins/signal/sampler (`signal-sampler-clap`) | 868 | 72 | 1 | Sampler instrument, CLAP only | `instruments/sampler` + `apps/signal-plugin` (instruments worker) | accounted here; **rewrite** there |
| plugins/signal/signal (`signal-plugin`) | 194 | 2,281 | 22 | `signal_clap::FtsSignal` + editor; 22 tests, all `#[ignore]` (need a built bundle) | `apps/signal-plugin` (instruments worker) | accounted here; tests must be un-ignored there |
| plugin-ui/plugin-ui (`plugin-ui`, renamed `dsp` by 5 consumers) | 21,340 | 766 | 27 | Per-effect editors (eq 8,979, comp 4,798, saturate 2,117, reverb 1,791, modulation 1,249, delay 1,230, trigger 643, mic 155), Vello/WGSL visualisers, stack host. 17 users | `<family>-face` per family | **rewrite**; the 27 param round-trip tests → `<family>-params` |
| plugin-ui/fts-audio-ui | 9,540 | 61 | 3 | Widget kit: knobs, sliders, faceplate kit (`hardware/` 3,971), shell, chrome, gestures, WGSL. 10 users | `features/ui/kit` (on Frame) | **rewrite** (behaviour into gesture functions, look into Frame) |
| plugin-ui/plugin-faces | 84,541 | 0 | 0 | Generator for hardware-style faces as `.frame` files (procedural vector art): effect faces 22,164, rig/amp/pedal faces 62,014, shared 363. Output `generated/` (123 MB, 867 `.frame`, not in git; `just faces`). Read from disk by mixer-view and guitar-ui. Only Cargo user: frame-doc (dev) | Effect faces → `<family>-face`. Rig faces → `instruments/rig-browser`/`rig-view` (instruments worker) | **port** (art, not logic); 71 old tests at b79^ `features/ui/plugin-faces/tests/` |
| plugin-ui/preset-browser | 770 | 65 | 0 | Preset library: model, JSON on disk, one panel | Preset values → the `param` contract. Panel → `ui/kit` | **rewrite**; 41 old tests at b79^ `features/preset-browser` |
| plugin-ui/frame-view | 903 | 205 | 7 | `frame.surface` view kind + `frame-surface` process extension. Cargo users: 0 | Frame repository | **not ported here** (Frame's) |
| plugin-ui/frame-editor | 787 | 619 | 12 | Frame theme editor on figcraft. Users: 0 | Frame repository | **not ported here** (users 0; Frame's) |

**Sum of the code column:** 227,856. `count.py --total` gives the same figure (section 6).

## 2. Algorithm table: `dsp` and the model crates

Lines are `code` lines from `count.py`'s line rules, counted per file or folder with a wrapper that imports `count.py` (`/Volumes/build-disk/development/wt/parity-dsp-scratch/mods.py`). `dsp/src` sums to 63,320 by file. `count.py` gives 63,185 for the crate because it treats files named `tests.rs` as test code.

Column meanings:

- **Params**: where the parameter struct, ranges and presets live today. "plugin" means the nice-plug `Params` derive in the wrapper crate (section 3).
- **Lat**: the latency the code declares. "0" means it has no latency function, so none is reported.
- **Now**: the tests and references at `6985ad98f`.
- **Old**: what existed before `b79cf3475` (test files in `features/dsp/<family>/tests/`), recoverable with `git show b79cf3475^:<path>`.

`dsp` has **29 test functions** today: 16 inline and 13 in `tests/it`. It has 4 live golden files, `tests/golden/{mic__ld47k, reverb__hall_concert, reverb__hall_cathedral, reverb__hall_arena}`, 64 KB in total. The **206 golden files** under `dsp/{comp,delay,eq,reverb,saturate}/tests/golden/` (3.6 MB) are **read by no test**. `dsp_core::golden!()` resolves to `<crate>/tests/golden`. The `golden.rs` files that wrote and read them were deleted in `b79cf3475`, and section 3 gives their test names. The golden harness (`dsp-core/src/golden/golden.rs`) passes in one of two ways: the FNV hash is bit-exact, or 64 windows (RMS, peak, mean, ±1 projection) and 64 probes are each within `tol × peak`. `tol` is 1e-6 for f64 and 2.5e-4 for f32.

### comp (family: dynamics). 3,583 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| comp/components.rs | 193 | Composable mono compressor components (dBFS, positive GR) | struct fields | 0 | 1 inline test |
| comp/chain.rs | 345 | Stereo chain: **lookahead** ring plus sidechain EQ | `CompressorConfig` | lookahead ms (`set_lookahead`) | golden `chain_stereo_lookahead` (orphan) |
| comp/gain_curve.rs | 175 | Threshold, ratio, knee, attack/release coefficients | config | 0 | golden `curve_*` ×5 (orphan) |
| comp/detector.rs | 56 | Level detector | config | 0 | — |
| comp/smoother.rs | 51 | GR attack/release smoothing | config | 0 | — |
| comp/hermite.rs | 81 | GR smoothing with reference-informed change detection | — | 0 | — |
| comp/biquad.rs | 28 | Sidechain biquad | — | 0 | — |
| comp/styles.rs | 85 | Styles: Clean, Fet, Vca, Optical, Reserved | enum | 0 | golden `style_*` ×5 (orphan) |
| comp/model.rs | 288 | `Model::{Generic, La2aGray}`, `CompressorConfig`, `latency_samples()` | `CompressorConfig` | `latency_samples()` | — |
| comp/la2a.rs | 169 | LA-2A built from a measured unit | fixed | 0 | old `capture_release.rs` against `comp/tests/fixtures/la2a_release.csv` (25 KB, still present) |
| comp/opto.rs | 149 | Optical cell fitted to LA-2A Gray release captures | `OptoParams` | 0 | same CSV; fit scripts `comp/tools/*.py` |
| comp/multiband.rs | 220 | 3-band multiband compressor | config | 0 | golden `multiband` (orphan) |
| comp/pro_c.rs | 566 | Pro-C-style host processor with upward/expander stages | config | 0 | golden `extreme_*` ×3 (orphan) |
| comp/profiles/* | 1,144 | Hardware profiles: CL1B, dbx160, Distressor, Fairchild 670, LA-2A, Manley Vari-Mu, SSL bus, 1176; `presets.rs` (186), `control.rs` | profile structs | 0 | — |
| comp/mod.rs | 33 | — | — | — | — |

- **Old:** 188 tests in `golden.rs` (9: every style, GR trajectory, static curve, extremes, multiband, stereo chain, no divergence, silence, **no allocation**), `gain_law`, `capture_release`, `model`, `tempo_sync`, `param_round_trip`, `gui_editor`, `ui_limiter_gui_editor`, `screenshots`.
- **Golden files:** 16 golden files are present but orphaned.

### delay (family: delay). 6,419 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| delay/engine.rs | 848 | `DelayEngine`. `DelayStyle` has 14 values: Tape, Clean, Bbd, LoFi, Shimmer, Reverse, Pitch, Rhythm, Drum, OilCan, MultiTap, Spectral, Filter, Reverb. `Family` has 6: Digital, Tape, Analog, Pitch, Rhythmic, Special | engine params | 0 | golden `engine_*` ×14, `modulated_*` ×14, `tick_at_*` ×14 (orphan) |
| delay/chain.rs | 583 | Chain: engines, ducking, diffusion, freeze, ping-pong, L/R offset, width | chain params | 0 | golden `chain_*` ×8 (orphan) |
| delay/tape_delay.rs | 522 | Tape echo | engine | 0 | ↑ |
| delay/modulation.rs | 435 | Wow and flutter | engine | 0 | ↑ |
| delay/clean_delay.rs | 286 | Digital delay | engine | 0 | ↑ |
| delay/bbd_core.rs | 359 | Holters–Parker BBD model | — | 0 | ↑ |
| delay/bbd_delay.rs | 196 | BBD delay (oversampled) | engine | 0 | ↑ |
| delay/lofi_delay.rs | 327 | Lo-fi | engine | 0 | ↑ |
| delay/multitap_delay.rs | 622 | Multitap | engine | 0 | ↑ |
| delay/spectral_delay.rs | 414 | Spectral (FFT) delay | engine | 0 | ↑ |
| delay/filter_delay.rs | 285 | Filter delay | engine | 0 | ↑ |
| delay/drum_delay.rs | 230 | Drum (tempo) delay | engine | 0 | ↑ |
| delay/reverb_delay.rs | 247 | Delay into reverb | engine | 0 | ↑ |
| delay/pitch_delay.rs | 201 | Pitch-shifted repeats (uses `pitch`) | engine | 0 | ↑ |
| delay/reverse_delay.rs | 186 | Reverse | engine | 0 | ↑ |
| delay/oilcan_delay.rs | 179 | Oil can | engine | 0 | ↑ |
| delay/shimmer_delay.rs | 131 | Shimmer | engine | 0 | ↑ |
| delay/rhythm_delay.rs | 115 | Rhythm | engine | 0 | ↑ |
| delay/tilt.rs | 43 | Repeat-voicing tilt EQ | — | 0 | — |
| delay/profiles/mod.rs | 171 | Hardware/preset profiles | profile | 0 | — |
| delay/mod.rs | 39 | — | — | — | — |

- **Old:** 234 tests in `golden.rs` (10: every style, under modulation, time-mod entry, inert params, stereo chain, **block size invariance**, reset-before-update, silence, max feedback, **no allocation**), `families_differ`, `knob_readouts`, `shifter_quality`, `tempo_sync`, `time_field`, `param_round_trip`, `screenshots`.
- **Golden files:** 50 orphaned.
- **Specs:** `delay/spec/timeline-mx-*.md` (a parity spec against a hardware delay).

### eq (family: eq). 17,925 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| eq/engine.rs + eq/engine/ | 684 + 541 | The one EQ engine: processing, routing (L/R/M/S placement), output | `EqConfig` | `latency()` (linear-phase/brickwall stages) | 3 tests in `engine/tests.rs` |
| eq/config.rs | 613 | `EqConfig`, `BandConfig`: editable config | here | — | — |
| eq/filter.rs | 265 | Validated filter designs | — | — | — |
| eq/prepared.rs | 327 | Prepared, allocation-free processor | — | `latency_samples()` | — |
| eq/model.rs | 203 | `PreparedModel<Coloration>`, oversampled analog colour | — | `latency_samples()` | — |
| eq/host.rs | 158 | `CanonicalBandConfig`: preset/host encoding | — | — | — |
| eq/pultec_color.rs | 73 | Empirical Pultec transfer residual | fixed | 0 | old fit against `eq/tests/fixtures/pultec_coloration.csv` (4.5 KB, present) |
| eq/design/ (bell, shelf, shelf_zpk, shelf_proq4, notch, bandpass, allpass, lp, hp.rs, tilt, slope, fractional, brickwall, biquad, common, constants, mod) | 2,193 | Filter designs: Pro-Q 4 slope aliases, fractional slopes, elliptic brickwall | — | — | golden `impulse_*` ×11, `magnitude_*` ×11, `slope_*` (orphan) |
| eq/design/cascade/ (bandpass, brickwall, notch, s2, shelf_alt, lagrange, tables) | 3,112 | Cascaded high-order sections | — | — | ↑ |
| eq/design/hp/ (odd, s4, s6, s7, s8, s9) | 2,311 | High-pass orders 4–9 | — | — | ↑ |
| eq/design/mzt/ (cut, shelf, bandpass, notch, peak) | 599 | Matched-Z designs | — | — | ↑ |
| eq/design/per_section/ (analog, shelf, peak, notch, limits) | 999 | Per-section analog matching | — | — | ↑ |
| eq/math/ (zpk, elliptic, prototype, transform) | 706 | ZPK maths, elliptic prototypes | — | — | — |
| eq/dynamics/ (dyn_band, detector, spectral, svf, transient, histogram, taper) | 1,422 | Dynamic EQ bands, spectral dynamics, transient split | `DynBandParams`, `SpectralParams`, `SplitParams` | `spectral.latency()` | 1 inline; golden `dynamics_*` ×3 (orphan) |
| eq/hardware/ (hardware_eq, neve_1073, calibration) | 1,624 | Pultec EQP-1A, API 550A, SSL channel, Neve 1073 models | `*Settings` structs | 0 | — |
| eq/profiles/ (api_550a, neve_1073, pultec, ssl_e, ssl_g, control, core) | 507 | Console profiles | profile structs | 0 | — |
| eq/analyzer/ (analyzer, settings, sharing, fft, collision, decayer, smoother, tilter, window, ring, accumulator) | 874 | Real-time spectrum analyser with cross-instance sharing (`sharing.rs`) | `AnalyzerSettings` | 0 | — |
| eq/runtime/ (band, chain, section, response) | 695 | Runtime band chain, response curve | — | — | 1 inline |
| eq/error.rs, inline.rs, mod.rs | 86 | — | — | — | — |

- **Old:** 454 tests: `golden.rs` (13: impulse and magnitude per shape, slope ladder, placement, multiband, dynamic bands, **bypass bit-transparent**, block size, unstable-design fallback, brickwall saturation, rejected bandpass, extreme stability, **no allocation**), `api`, `bandpass`, `engine`, `model`, `shelf_probe`, `overheads_preset`, `proq_presets`, `scene_snapshot`, `gui_*`, `screenshots`, `param_round_trip`.
- **Golden files:** 37 orphaned.
- **Specs:** `eq/spec/spliteq-manual.txt` (21 KB), `eq-suite-plan.md`.

### reverb (family: reverb). 16,118 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| reverb/chain.rs | 1,402 | Top-level processor: algorithm dispatch, pre/post, mix, width, freeze, output EQ, ducker, saturation | `AlgorithmParams` | 0 (convolution: see ir) | `tests/it/reverb*.rs` (block, reset, keyed, reverb): 9 tests |
| reverb/algorithm.rs | 891 | `AlgorithmType` has 16 values: Room, Hall, Plate, Spring, Cloud, Bloom, Shimmer, Chorale, Magneto, NonLinear, Swell, Reflections, Velvet, FreeVerb, Convolution, Random. Per-algorithm params: Shimmer, Magneto, Spring, Chamber, NonLinear, Cloud, Bloom, Chorale, Hall, Impulse, ConvolutionMod | here | — | — |
| reverb/algorithms/hall.rs, hall_arena.rs, hall_cathedral.rs | 933 | Halls | ↑ | 0 | live golden `hall_concert`, `hall_cathedral`, `hall_arena` |
| reverb/algorithms/room.rs, room_chamber.rs, room_studio.rs | 915 | Rooms | ↑ | 0 | orphan goldens |
| reverb/algorithms/plate.rs, plate_lexicon.rs, plate_progenitor.rs | 748 | Plates | ↑ | 0 | ↑ |
| reverb/algorithms/spring.rs, spring_vintage.rs | 519 | Springs | ↑ | 0 | ↑ |
| reverb/algorithms/convolution.rs | 1,098 | Convolution (partitioned) with modulation | `ImpulseParams`, `ConvolutionModParams` | (inferred) partition size | ↑ |
| reverb/algorithms/cloud.rs, bloom.rs, chorale.rs, shimmer.rs, magneto.rs, nonlinear.rs, swell.rs, reflections.rs, velvet.rs, freeverb.rs, random.rs | 2,624 | One algorithm each | ↑ | 0 | ↑ |
| reverb/algorithms/mod.rs | 64 | — | — | — | — |
| reverb/primitives/ (fdn, cloud_ring, biquad, modulated_allpass, allpass_diffuser, reverb_line, multitap_delay, barr_loop, one_pole, spectral_delay, modulated_delay, tilt_eq, response_curves, lcg_random, allpass, saturation, hadamard, householder) | 2,863 | Shared reverb building blocks | — | — | — |
| reverb/ir/ (engine, transforms, prepared, asset, library) | 903 | IR loading (symphonium), transforms (reverse, stretch, trim), directory scan | `ImpulseParams` | (inferred) | old `ir_samples`, `ir_metrics`, `ir_browser` |
| reverb/calibration_tables.rs | 2,734 | Measured decay → RT60 tables per engine and size | data | — | — |
| reverb/calibration.rs | 97 | Lookup into the tables | — | — | old `reverb_time` (builtin) |
| reverb/analysis.rs | 41 | Display probe: folded IR | — | — | — |
| reverb/profiles/mod.rs | 268 | Hardware/preset profiles | here | — | old `presets` |
| reverb/mod.rs | 19 | — | — | — | — |

- **Old:** 195 tests: `golden.rs` (8: every algorithm IR, programme, chain controls, controls differ, silence, no runaway at max decay, block size, **no allocation**), `impulse_params`, `engine_params`, `generator_params`, `voice_params`, `presets`, `families_differ`, `conv_mod`, `true_stereo`, `cloud_character`, `stability`, `tempo_sync`, `pattern_lanes`, `knob_readouts`, `ir_*`, `param_round_trip`, `screenshots`.
- **Golden files:** 55 orphaned, 3 live.
- **Specs:** `reverb/spec/` (references for two hardware reverbs and one plug-in reverb).
- **Bench:** `reverb/benches/cost.rs` (not wired into Cargo.toml). `examples/reverb_costs.rs` (146 lines, wired).

### saturate (family: saturation). 3,445 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| saturate/mod.rs | 171 | `SaturationCurve`: Tanh, Tape, Tube, Hard | here | — | golden `curve_*` (orphan) |
| saturate/curve_table.rs | 127 | Tabulated closed-form curves | — | — | — |
| saturate/preamp.rs | 438 | Class-A preamp, asymmetric even-order | profile | 0 | golden `preamp_*` (orphan) |
| saturate/deluxe.rs | 573 | Level-Loc-style crushing limiter with distortion (oversampled) | `DeluxeParams`, `DetectorParams` | via oversampler | old `deluxe.rs` |
| saturate/bluebox.rs | 811 | Tube harmonics generator (oversampled) | `BlueboxParams`, `SatFreq`, `Cal` | `latency()` | 1 inline; old `bluebox`, `bluebox_no_alloc` |
| saturate/emphasis.rs | 263 | Emphasis/de-emphasis EQ pair (invertible) | `EmphShape` | 0 | old `emphasis_eq` |
| saturate/digital.rs | 84 | Bit depth and rate reduction | — | 0 | orphan golden |
| saturate/halfband.rs | 205 | Half-band oversampling filter | — | `latency()` | — |
| saturate/oversample.rs | 166 | Oversampler | — | yes | — |
| saturate/profiles/mod.rs | 607 | `Engine::{Preamp, Deluxe, Bluebox}`, `Character` (10 values) | here | — | — |

- **Old:** 122 tests: `golden.rs` (10), `shaper_contract`, `gain_comp`, `sat_viz`, `knob_readouts`, `param_round_trip`, `screenshots`.
- **Golden files:** 48 orphaned.
- **Specs:** `saturate/spec/` (references for three hardware units).

### modulation (family: modulation). 3,541 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| modulation/chorus/ (engine, classic, chain, dsp) | 1,767 | `EffectType::{Chorus, Flanger, Vibrato}`; `EngineType::{Cubic, Bbd, Tape, Orbit, Juno, Ce2, Dimension, Clone, TriChorus}` | engine | 0 | — |
| modulation/trem/ (tremolo, chain, dynamics) | 477 | Tremolo, including dynamic (envelope-driven) | chain | 0 | — |
| modulation/wah/ (filter, chain) | 358 | Wah / auto-wah | chain | 0 | — |
| modulation/profiles/ | 1,001 | `Profile`, `Chain`, `Circuit`, `Character`, `Clock` | here | — | 2 tests (`profiles/tests.rs`) |

- **Old:** 123 tests (`engines_differ`, `screenshots`, and inline tests).

### pitch (family: pitch). 2,438 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| pitch/chain.rs | 393 | `Algorithm::{FreqDivider, Pll, Granular, Psola, Wsola, Rubberband, Allpass, PolyOctave, Spectral}` | here | `latency()` per algorithm | — |
| pitch/divider.rs | 110 | Octave divider | `DivideRatio` | `latency()` | — |
| pitch/pll.rs | 154 | PLL sub-octave synth | `SubWaveform`, `PllOctave` | `latency()` | — |
| pitch/granular.rs | 83 | Granular shifter | — | `latency()` | — |
| pitch/psola.rs | 285 | PSOLA | — | `latency()` | — |
| pitch/wsola.rs | 404 | WSOLA shifter | — | `latency()` | — |
| pitch/rubberband.rs | 228 | Rubber Band FFI (`pitch-rubberband` feature; links librubberband) | — | `latency()` from `rubberband_get_latency` | — |
| pitch/allpass_shift.rs | 77 | Frequency shift with an allpass (Hilbert) | — | `latency()` | — |
| pitch/pog.rs | 206 | Polyphonic octave generator | `OctaveShift` | `latency()` | — |
| pitch/spectral.rs | 346 | Spectral shifter | — | `latency()` | — |
| pitch/unison.rs | 139 | Unison/detune voices | `UnisonConfig` | `latency()` | — |

- **Old:** 102 tests: `comparison.rs` 9, `psola_accuracy.rs` 2, and 91 inline (chain 17, pog 13, allpass 10, …).
- **Benches:** `pitch/benches/{throughput,quality}.rs` are present but not wired into Cargo.toml.

### mic (family: mic-modeling). 1,622 lines

| Module | Lines | What | Params | Lat | Now / Old |
|---|---|---|---|---|---|
| mic/engine.rs | 685 | Dual-capsule mic model: pattern, axis, low cut, proximity, rear trim, phase, capsule swap. Mono, dual and stereo | `Settings`, `DualSettings`, `StereoSettings` | `latency(sr)`; the convolver is 0 | `tests/it/mic.rs` (4 tests) |
| mic/model.rs | 485 | `.micm` measured-model loader (`MicModel::from_bytes`) | file | — | ↑ |
| mic/conv.rs | 203 | Zero-latency FIR (direct head, non-uniform partitions) | — | 0 (tested) | `the_convolver_is_direct_convolution_with_no_latency` |
| mic/section.rs | 240 | First-order corner IIR | — | 0 | — |

- **Golden:** `mic__ld47k` needs the private `.micm` models (`FTS_MIC_MODELS` or `~/.local/share/fts/mic-models`). **When they are absent the test returns early and passes.** `mic-models` is not listed in `assets.txt`.
- **Old:** 10 tests (`divide`, `engine`, `gui_editor`, `param_round_trip`).
- **Bench:** `mic/benches/cost.rs` (not wired).

### level (family: vocal-leveling). 1,904 lines

| Module | Lines | What |
|---|---|---|
| level/envelope.rs | 539 | Gain-envelope contributions (gate, de-breath, ride, de-ess) |
| level/classify.rs | 234 | ZCR + centroid + flux block classifier (`BlockClass`) |
| level/analyze.rs | 162 | Offline analysis of a take |
| level/segment.rs | 107 | Segmentation |
| level/events.rs | 126 | Events |
| level/rider.rs | 105 | Real-time vocal rider |
| level/gate.rs | 108 | Real-time gate |
| level/deess.rs | 107 | De-esser |
| level/debreath.rs | 91 | De-breather |
| level/stored.rs | 101 | The four lanes as stored on an item (facet JSON) |
| level/drums.rs | 35 | Drum profile |
| level/filter.rs | 65 | — |
| level/mod.rs | 124 | `VocalLeveler` bundle |

- **Params:** struct fields; the level plugin (section 3).
- **Lat:** 0.
- **Now:** no tests.
- **Old:** 58 tests (`envelope`, `pipeline`, and inline tests).

### gate (family: dynamics). 445 lines

| Module | Lines | What | Lat |
|---|---|---|---|
| gate/engine.rs | 329 | Drum gate. `Mode::{Kick, SnareTop, SnareBottom, Toms}` | `latency_for(mode, sr)` (lookahead) |
| gate/filter.rs | 108 | Filter blocks resolved from measurements | 0 |
| gate/mod.rs | 8 | — | — |

- **Now:** no tests in `dsp`; fts-model-gate has 2 tests.
- **Old:** 10 tests (`engine.rs`).

### trigger (family: drum-trigger). 1,632 lines

| Module | Lines | What | Lat |
|---|---|---|---|
| trigger/detector.rs | 271 | Envelope state-machine onset detector | `latency_samples()` |
| trigger/spectral_flux.rs | 316 | Spectral-flux onsets | `latency_samples()` |
| trigger/hpss.rs | 187 | Harmonic/percussive separation (median) | `latency_samples()` |
| trigger/chain.rs | 184 | The chain | `latency_samples()` |
| trigger/fingerprint.rs | 132 | Spectral fingerprint for bleed rejection | — |
| trigger/multiband.rs | 140 | Multiband onset classification | — |
| trigger/sampler.rs | 226 | Sample playback: velocity layers, round robin | — |
| trigger/velocity.rs | 73 | Energy → velocity curves | — |
| trigger/transient_shape.rs | 73 | Pre-detection transient shaping | — |
| trigger/mod.rs | 30 | — | — |

- **Now:** no tests.
- **Old:** 72 tests (`drum_material`, `greenfield_compat`, `trigger`, `gui_editor`).

### align (family: alignment). 1,058 lines

| Module | Lines | What |
|---|---|---|
| align/dtw.rs | 242 | Dynamic time warping |
| align/features.rs | 230 | Alignment features (`FeatureConfig`) |
| align/anchors.rs | 213 | Anchors (`AnchorConfig`) |
| align/offset.rs | 201 | Global offset (`OffsetConfig`) |
| align/mod.rs | 172 | Vocal align: retime a dub to a reference, output as timing edits |

- **Now:** no tests.
- **Old:** 20 tests (`tests/align.rs`).

### analyzer (family: analysis; not the spectrum analyser). 1,867 lines

| Module | Lines | What |
|---|---|---|
| analyzer/reverb_character.rs | 648 | A reverb's character as numbers |
| analyzer/elements.rs | 243 | Measure one mix element |
| analyzer/eq_transfer.rs | 181 | Distance between two EQs |
| analyzer/decay.rs | 172 | EDC / RT60 |
| analyzer/reverb_stimuli.rs | 162 | Test stimuli |
| analyzer/compare.rs | 109 | The comparison report |
| analyzer/loudness.rs | 101 | BS.1770-weighted comparison |
| analyzer/filters.rs | 90 | — |
| analyzer/null.rs | 80 | **Null test**: subtract two renders, `align_by_latency` |
| analyzer/generators.rs | 65 | — |
| analyzer/mod.rs | 16 | — |

- **Now:** no tests.
- **Old:** 70 tests.
- **Note:** this is the measuring kit the reference renders use, so it belongs in `dsp/shared` or a test-support crate.

### stack, multiband, transient (family: shared / multiband / transient)

| Module | Lines | What | Lat | Now / Old |
|---|---|---|---|---|
| stack/mod.rs | 270 | FX stack: parallel lanes of serial stages; every effect is a stack | `latency()` (max over lanes, compensated) | — |
| stack/pool.rs | 330 | Param-driven pooled stack, used by 5 of the 6 fts-model wrappers (not gate) | `latency()` | 4 inline |
| stack/verify.rs | 108 | Gain-compensation verification harness | — | — |
| multiband/mod.rs | 275 | Linkwitz-Riley 4 splitter with allpass phase match: "make any effect multiband" | 0 (inferred) | old 5 tests |
| transient/mod.rs | 171 | Transient designer (attack/sustain ±dB, differential envelopes) | 0 | 3 inline |

- **Old:** stack had 15 tests; multiband had 5.

### Model crates (fts-model-*, plugins built on `dsp` + `plugin-core` + `plugin-ui`)

| Crate | Lines | Wraps | Params | Lat | Tests |
|---|---|---|---|---|---|
| fts-model-comp | 354 | `comp` in a `stack::pool` | nice-plug `Params` in lib.rs | `pool.latency()` → `set_latency_samples` | 0 |
| fts-model-delay | 221 | `delay` | lib.rs | `pool.latency()` | 1 |
| fts-model-eq | 552 | `eq` (`MAX_STAGE_LATENCY` 4096) | lib.rs | `pool.latency()` | 0 |
| fts-model-gate | 433 | `gate` | lib.rs | `wanted_latency()` (per mode) | 2 |
| fts-model-reverb | 286 | `reverb` | lib.rs | `pool.latency()` | 2 |
| fts-model-saturate | 330 | `saturate` (bluebox max stage latency) | lib.rs | `pool.latency()` | 0 |

## 3. Feature table

One row per feature folder of the plan that this slice feeds.

**The Old tests column** names files from `b79cf3475^` (written `b79^`) unless it says "now". Every one of those files is in git and can be restored with `git show b79cf3475^:<path>`. For a family folder, the path is `features/dsp/<old>/tests/<file>`.

**What every effect family's check includes,** written once here and not repeated in each row:

- **(a) b79^ golden.** The family's old `golden.rs` is restored against its orphan golden directory, and it passes under the harness rule: bit-exact hash, or every window and probe within `tol × peak` (1e-6 for f64, 2.5e-4 for f32).
- **(b) Processor test** (testing doc). `process` is called by hand with the counting allocator, and allocation must be 0 after `prepare`. Declared latency is measured with an impulse and must equal what the processor reports, for every mode that reports one.
- **(c) params round trip.** Every parameter parses the string it prints. Stage-1 ids and persist keys equal today's (`plugin-ui/src/<fx>/tests/param_round_trip.rs`, 27 tests now), so old projects load.
- **(d) Plug-in.** The bundle loads in a CLAP host and nulls against the in-engine processor within 1e-6 (today's `signal-plugin` tests do this for Signal, `#[ignore]`d). Its CLAP id and VST3 id are the ones in today's `bundler.toml` shells.
- **(e) Face.** The b79^ plugin-faces checks for that family pass: every face lints, every binding resolves to the face's own entries, params are namespaced per face, regeneration is byte-identical, and no brand name is printed. Each face's control set is exactly its `-params` contract.

**On size estimates:** "algorithms stay about the same" means within ±10% of today's lines. The estimate for the wrapper layer comes from the four-layers fact plus the measured boilerplate in section 4.

| Feature | Old code (non-test lines) | Behaviours | Old tests and references | The check | Size estimate | Depends on | Risk |
|---|---|---|---|---|---|---|---|
| **dsp/shared** (dsp-core, resample; + test-support) | dsp-core 5,423; `dsp/stack` 708; `dsp/analyzer/null.rs` 80 | Filters (biquad, one-pole, DC, denormal), delay line, envelope, gain curve, dB, soft clip, dither, smoothing/slew, LFO, note sync, grain pitch, windows, PRNG. Oversampling Lanczos 2/4/8× with `latency()`. BS.1770 loudness and true peak. Modulation (patterns, followers, triggers, tempo). The **FX stack**: parallel lanes × serial stages, gain-compensated, latency = max over lanes. Golden harness and counting allocator. Null-test helper `align_by_latency` | now: dsp-core 183 tests (`tests/loudness.rs` 19, `tests/oversampling.rs` 12, inline 152); `dsp/src/stack/pool.rs` 4. b79^: `features/dsp/stack` 15 (3 files), `features/dsp/core` (no extra) | All 183 dsp-core tests pass in the new place under the same names. stack's 15 b79^ tests are restored. A test is added that `stack::verify` gain compensation holds for 1, 2 and 8 lanes | ≈6,000 (same; meters 886 move to `meter`) | foundation `audio` | Low. It's the one crate with real tests |
| **dsp/eq** | `dsp/eq` 17,925; `plugin-core/fx/eq.rs` 1,027; fts-model-eq 552; plugin-ui eq 8,979; NativeEq in signal-effects (inferred ~1,000); plugin-processors eq algorithms; effect faces `eq` 1,051 | Bands: bell, low/high shelf (ZPK, Pro-Q 4 shelf, alt), notch, bandpass, allpass, low/high cut, tilt, flat tilt, band shelf. Slopes include fractional and the Pro-Q 4 slope alias ladder, up to an elliptic brickwall. Placement L/R/M/S/stereo. Dynamic EQ bands (compress/expand) and spectral dynamics. Transient split. Linear-phase/brickwall stages report latency (`eq/engine.rs:537`, `prepared.rs:208,338`). Analog colour via an oversampled `PreparedModel`. Hardware: Pultec EQP-1A (+ empirical colour residual), API 550A, SSL E/G channel, Neve 1073. Real-time analyser with cross-instance sharing. 77 param ids; stereo aux input (sidechain). Presets: no factory set; Pro-Q preset translation (`proq_presets`). Face: Pro-Q-style graph with draggable nodes, analyser, per-band panel, dyn-EQ ring, cheat sheet, hardware faces, preset strip/browser | now: `eq/engine/tests.rs` 3, runtime 1, dynamics 1. b79^: 454 tests: `golden.rs` 13 (37 orphan goldens: `impulse_*` ×11, `magnitude_*` ×11, `slope_*`, `placement_*` ×5, `dynamics_*` ×3, `multiband_eight`), `api`, `bandpass`, `engine`, `model`, `shelf_probe`, `overheads_preset`, `proq_presets`, `scene_snapshot`, `gui_editor`, `gui_headless`, `gui_smoke`, `screenshots`, `param_round_trip`. Fixture `eq/tests/fixtures/pultec_coloration.csv` (4.5 KB). Spec `eq/spec/spliteq-manual.txt` (21 KB) | (a)–(e). Plus by name: `a_bypassed_band_is_bit_transparent` (exact), `block_size_does_not_change_the_output`, `unstable_designs_retain_the_previous_stable_cascade`, `excessive_host_slopes_saturate_at_brickwall`, `unsupported_bandpass_variant_is_rejected`, the `proq_presets` and `shelf_probe` files. GUI and screenshot tests are rewritten as face-state tests (what it would draw for a given state) | sound ≈18,000 (same). params ≈1,200 (today 1,027 + profiles 507). face 8,979 → ≈5,500 (−40%: duplicated control_view scaffold, painter/graph merge; section 4). wrapper ≈150 | dsp/shared, `processor`, `param`, ui-kit | **High**: largest family, Pro-Q matching designs, 454 old tests |
| **dsp/dynamics** (compressor, limiter, gate, transient designer?) | `dsp/comp` 3,583; `dsp/gate` 445; plugin-core `fx/comp.rs` 699 + `fx/limiter.rs` 81; fts-model-comp 354, -gate 433; limiter-plugin 224; plugin-ui comp 4,798 (incl. limiter 245); NativeComp, NativeGate; faces comp_* 9,517 | Compressor: styles Clean/Fet/Vca/Optical/Reserved. Models Generic and LA-2A Gray (opto cell fitted to captures). Pro-C-style processor with upward and expander stages. 3-band multiband. Lookahead with `reserve_lookahead`/`set_lookahead` (reported). Internal 6-band sidechain EQ. Hardware profiles: CL1B, dbx160, Distressor, Fairchild 670, LA-2A, Manley Vari-Mu, SSL bus, 1176; `presets.rs`. Gate: modes Kick/SnareTop/SnareBottom/Toms with lookahead `latency_for(mode, sr)`, stereo sidechain. Limiter: 5 params, 4× true-peak estimate. Face: curve graph with draggable threshold, GR and I/O meters, Basic/Advanced, 8 hardware faces, sidechain EQ view, stack strip, presets | now: comp 1 inline; fts-model-gate 2. b79^: comp 188 (`golden.rs` 9: every style, GR trajectory, static curve, extremes, multiband, stereo lookahead chain, no divergence, silence, no allocation; `gain_law`, `capture_release`, `model`, `tempo_sync`, `param_round_trip`, `gui_editor`, `ui_limiter_gui_editor`, `screenshots`), gate 10 (`engine.rs`). Orphan goldens: comp 16. Fixture `comp/tests/fixtures/la2a_release.csv` (25 KB) + fit scripts | (a)–(e). `capture_release` passes against `la2a_release.csv` within its old tolerance. The gate's 10 engine tests pass. **To write** (none exists): a limiter ceiling test (no sample over ceiling after 4× true-peak, on a full-scale sweep) and a gate sidechain-keying test | sound ≈4,100. params ≈900. face 4,798 → ≈3,300 (−30%). wrappers 1,011 → ≈250 | shared, processor, param | Medium |
| **dsp/delay** | `dsp/delay` 6,419; plugin-core `fx/delay.rs` 320; fts-model-delay 221; plugin-ui delay 1,230; NativeDelay; faces delay 3,705 | 14 styles (Tape, Clean, Bbd, LoFi, Shimmer, Reverse, Pitch, Rhythm, Drum, OilCan, MultiTap, Spectral, Filter, Reverb) in 6 families. Wow/flutter. Holters–Parker BBD (oversampled). Chain: ducking, diffusion, freeze, ping-pong, L/R offset, width, decay tilt. Tempo sync (ms and note). Profiles. Latency 0. Face: family rail, tap picture, time controls | now: fts-model-delay 1. b79^: 234 (`golden.rs` 10; `families_differ`, `knob_readouts`, `shifter_quality`, `tempo_sync`, `time_field`, `param_round_trip`, `screenshots`). Orphan goldens: 50 (`engine_*`, `modulated_*`, `tick_at_*` ×14 each, `chain_*` ×8). Spec `delay/spec/timeline-mx-parity.md` | (a)–(e). `families_differ`, `tempo_sync`, `time_field` by name. `no_style_blows_up_at_maximum_feedback`, `reset_must_precede_update` | sound ≈6,400. face −30% | shared, pitch (shimmer/pitch repeats use `dsp::pitch`) | Medium. Depends on pitch |
| **dsp/reverb** | `dsp/reverb` 16,118; plugin-core `fx/reverb.rs` 629; fts-model-reverb 286; plugin-ui reverb 1,791; NativeReverb; faces reverb 3,397 | 16 algorithms (Room, Hall, Plate, Spring, Cloud, Bloom, Shimmer, Chorale, Magneto, NonLinear, Swell, Reflections, Velvet, FreeVerb, Convolution, Random), with variants: hall arena/cathedral, room chamber/studio, plate lexicon/progenitor, spring vintage. Per-algorithm params. Chain: pre/post, mix, width, freeze, output EQ, ducker, saturation, Post and Decay EQ. IR loading via symphonium (wav/pcm, resampled), with reverse/trim/stretch and a directory library. RT60 calibration tables (2,734 lines of data). Profiles. Face: 7-family rail, decay picture, IR browser, embedded EQs, presets | now: 9 tests in `tests/it/reverb*.rs`, 3 live goldens (hall_concert/cathedral/arena), fts-model-reverb 2. b79^: 195 (`golden.rs` 8; `impulse_params`, `engine_params`, `generator_params`, `voice_params`, `presets`, `families_differ`, `conv_mod`, `true_stereo`, `cloud_character`, `stability`, `tempo_sync`, `pattern_lanes`, `knob_readouts`, `ir_samples`, `ir_metrics`, `ir_browser`, `param_round_trip`, `screenshots`). Orphan goldens: 55. Bench `reverb/benches/cost.rs` (unwired); `examples/reverb_costs.rs` | (a)–(e). The 9 current `tests/it` tests and 3 live goldens pass first. `no_algorithm_runs_away_at_maximum_decay`, `true_stereo`, `ir_metrics`. The plan's step-4 gate ("its old reference renders pass") is exactly (a) for reverb | sound ≈16,000. params ≈900. face 1,791 → ≈1,250 | shared, `media` (IR files) | Medium. Step-4 pilot, so it sets the pattern |
| **dsp/saturation** | `dsp/saturate` 3,445; plugin-core `fx/saturate.rs` 321; fts-model-saturate 330; plugin-ui saturate 2,117; NativeSaturate + NativePreamp; faces saturate 3,377 | Curves Tanh/Tape/Tube/Hard. Engines Preamp (class A, even order), Deluxe (Level-Loc-style limiter with distortion), Bluebox (tube harmonics), each with oversampling and reported latency. Emphasis/de-emphasis pair (must be invertible). Digital stage (bits, rate). 10 Character values. Mix, output trim, gain compensation. Face: circuit rail, transfer curves, emphasis EQ, multiband overview | now: bluebox 1 inline. b79^: 122 (`golden.rs` 10; `bluebox`, `bluebox_no_alloc`, `deluxe`, `emphasis_eq`, `shaper_contract`, `gain_comp`, `sat_viz`, `knob_readouts`, `param_round_trip`, `screenshots`). Orphan goldens: 48 | (a)–(e). `the_emphasis_pair_holds_its_reference_and_stays_invertible`, `gain_comp`, `shaper_contract` | sound ≈3,400. face −30% | shared | Low–medium |
| **dsp/modulation** | `dsp/modulation` 3,541; plugin-core `fx/modulation.rs` 141; modulation-plugin 223; plugin-ui modulation 1,249; NativeMod, NativeTrem; faces modulation 1,117 | Chorus/Flanger/Vibrato over engines Cubic, Bbd, Tape, Orbit, Juno, Ce2, Dimension, Clone, TriChorus. Tremolo (incl. dynamic). Wah/auto-wah. Profiles (Chain, Circuit, Character, Clock). 11 params, 2 persisted. Face: circuit rail, MSEG pattern, live picture | now: 2 (`profiles/tests.rs`). b79^: 123 (`engines_differ`, `screenshots`, inline). No goldens existed | (b)–(e). `engines_differ` and the inline tests. **To write**: golden renders per engine × effect type (27) + trem + wah, recorded from the old code before porting (none exist today) | sound ≈3,500. face −30% | shared | Medium: no reference renders at all |
| **dsp/pitch** (shifting, tune, unison) | `dsp/pitch` 2,438; pitch-core correction/render part (≈800 of 1,610, inferred); pitch-, tune-, unison-plugin 624; NativePitch, NativeTune | 9 shifters: FreqDivider, Pll (sub waveform/octave), Granular, Psola, Wsola, Rubberband (FFI, librubberband, feature), Allpass frequency shift, PolyOctave, Spectral. Each reports `latency()`. Unison voices. Tune: scale snap with hysteresis, WORLD resynthesis (world-sys, feature). Formats: pitch/tune/unison CLAP+VST3, 5/5/8 params, no editors | now: 0. b79^: pitch 102 (`comparison.rs` 9, `psola_accuracy.rs` 2, inline 91). tune 19 (`detect`, `dna`, `tracker`, `basic_pitch_probe`, inline). Benches `pitch/benches/{throughput,quality}.rs` (unwired) | (b)–(d). The 102 + 19 b79^ tests. Each shifter's declared latency equals the measured impulse delay. Rubberband behind a feature with a skip that **fails CI** if the library is expected and missing | ≈3,200 | shared, analysis/pitch-detect | Medium: C library (rubberband), and WORLD |
| **dsp/vocal-leveling** | `dsp/level` 1,904; level-plugin 189; NativeLevel; `editing/level.rs` 84 | Offline: analyse a take, classify (ZCR, centroid, flux), segment, adaptive silence floor, render a gain envelope as four lanes (gate, de-breath, ride, de-ess) stored on an item (facet JSON, `level::stored`). Real time: VocalRider, Gate, DeEsser, DeBreather; `VocalLeveler` bundle. Plugin 5 params, no editor | now: 0. b79^: 58 (`envelope.rs`, `pipeline.rs`, inline) | (b)(c)(d). The 58 tests. `level::stored` JSON round trip with today's stored format (projects hold it) | ≈1,900 | shared, `item` (stored lanes) | Medium: stored format in projects |
| **dsp/mic-modeling** | `dsp/mic` 1,622; plugin-core `fx/mic.rs` 192; mic-plugin 427; plugin-ui mic 155 | Dual-capsule model from measured `.micm` files: pattern, axis, low cut, proximity, rear trim, output, phase, capsule swap. Mono/dual/stereo. Zero-latency FIR convolver. 22 params. Face: one row per mic | now: `tests/it/mic.rs` 4 (zero latency, kernel swap, reset, golden `mic__ld47k`). b79^: 10 (`divide`, `engine`, `gui_editor`, `param_round_trip`). Bench `mic/benches/cost.rs` (unwired) | (b)–(e). The 4 current tests. **The golden must fail, not return, when models are absent in CI**: the `.micm` set gets an `assets.txt` entry (today only rig-models is listed) | ≈2,000 | shared, private mic-models | **High**: the reference depends on private data that no asset entry provides, and the test passes vacuously today |
| **dsp/drum-trigger** | `dsp/trigger` 1,632; trigger-plugin 315; plugin-ui trigger 643 (incl. its 12-param tree); plugin-processors `trigger` | Onsets: envelope state machine, spectral flux, HPSS, multiband classification, transient pre-shaping, fingerprint bleed rejection. Velocity curves; sample playback with velocity layers and round robin. Plugin outputs MIDI notes; sidechain HPF/LPF; Listen. Face: scrolling peaks, draggable threshold, hit markers | now: 0. b79^: 72 (`drum_material`, `greenfield_compat`, `trigger`, `gui_editor`) | (b)–(e). The 72 tests. Note output at the onset sample ± detector latency | ≈2,200 | shared, eq (sidechain filters), midi | Medium |
| **dsp/alignment** | `dsp/align` 1,058 | Vocal align: features, global offset, DTW, anchors; result is timing edits, not audio | now: 0. b79^: 20 (`tests/align.rs`) | The 20 tests | ≈1,050 | shared | Low |
| **dsp/multiband** | `dsp/multiband` 275; comp multiband 220 | LR4 splitter with allpass phase match; sum is magnitude-flat; any effect per band | now: 0. b79^: 5 | The 5 tests + **to write**: N-band split of white noise sums to the input within 1e-9 (magnitude) | ≈300 | shared | Low |
| **dsp/transient** | `dsp/transient` 171; plugin-processors `transient`; signal-effects Transient | Attack/sustain ±dB via differential envelopes, level-independent | now: 3 inline | The 3 tests + (b) | ≈200 | shared | Low |
| **dsp/spectrum-analyzer** | `dsp/eq/analyzer` 874; dsp-core `meter/spectrum` 212; plugin-core `meters/` (spectrum) | FFT analyser: windows, smoothing, decay, tilt, collision, cross-instance sharing | now: 0 | **To write**: a sine at f shows its peak in the bin for f within 0.5 dB of its level; sharing delivers instance A's spectrum to B | ≈900 (merge the three spectrum implementations: plugin-core spectrum ≈ fts-audio-ui spectrum, ratio 0.69) | shared | Low |
| **dsp/analysis** (hits, pitch-detect, + the measurement kit) | rhythm-hits 1,861; onnx-env 34; pitch-core detection ≈800 (inferred); `dsp/analyzer` 1,867 | Hits: kit-fusion, envelope-gate, ADTOF ×5 variants (ONNX, 44.1 kHz, 100 fps, 5 classes), Beat This (22.05 kHz, 50 fps), bleed rejection, flam pairing, calibration. Model files from `rhythm-hits/models.json` (HuggingFace URLs + sha256) into `$FTS_RHYTHM_MODEL_DIR`/XDG cache; never auto-downloaded. Pitch: YIN, note segmentation, tracker, DNA polyphonic estimate. Analyzer: reverb character, element measures, EQ distance, EDC/RT60, BS.1770 comparison, null test | now: 0 for all three. b79^: hits 19 (`tests/unbreakable.rs` + inline), tune 19, analyzer 70 | The b79^ tests. ONNX tests behind the `onnx` feature, with a CI job that has the models (sha-checked). rhythm-bench's onset F-measure at 20/50 ms recorded as a bench with a bound | ≈4,500 | shared; ort | **High**: ONNX runtime, non-commercial ADTOF weights (licence rule: optional download only), no tests today |
| **dsp/stretch** | stretch-abi 285, stretch-pv 788, stretch-wsola 537 (a copy of `dsp/pitch/wsola.rs`), stretch-host-tests (test) | Contract: time and pitch, capability bits (time, pitch, formant, stereo lock, transient-aware), `seek`, `render(l, r, ratio, semitones, source)`, latency. PV: phase-locked, Hann, onset threshold 0.35, `map::render` with anchors; declares latency 0 (primed by seek). WSOLA: grain 1024, tolerance 128 | now: 1 ignored. b79^: `features/dsp/stretch` 11 (`quality.rs` 7, `no_alloc.rs` 1, `map.rs` 3) | The 11 b79^ tests. Conformance suite on the contract run by every engine: ratio 1 = identity within 1e-6 after the declared latency; duration = input × ratio ± 1 block; no allocation. `stretch-hq` (plan) has no old code: **new**, and its check is to be written | ≈1,300 (ABI and libloading go; WSOLA copy removed: −537) | shared, `audio` | Medium: daw-standalone calls `map::render` directly |
| **engine/plugin-hosting** (plugin-shell part) | family-clap 501; plugin-core feed/editor/lib ≈380; the nice-plug glue in each wrapper (≈84 common lines per fts-model, ≈56 per fx plugin, measured) | Wraps any processor as CLAP + VST3 (no AU anywhere today; no standalone except eq-standalone). Exports behind `export` for models/fx; always for guide/nam/signal. Reports latency. Aux/sidechain stereo input (eq, gate). Note output (trigger). State = params + persist fields; family-clap adds `algorithm`/`algorithm_file`. Editor hosting (Dioxus/Blitz). Per-stage nested params (×8) | now: 0 for family-clap. Signal's 22 `#[ignore]` tests are the only bundle tests | **To write**, run on every bundle in fx-plugins: loads in a CLAP host (clap-validator or `xtask/clap-host`); the id list equals today's `bundler.toml`; latency reported equals the processor's; state save → load round trip is bit-identical; the sidechain bus exists where today's has one | ≈1,000 | `processor`, `param` | **High**: plugin-id collision (fts-model vs shells) must be settled before any saved project is promised to load |
| **apps/fx-plugins** (assembly) | 6 shells 48; level/limiter/meter/mic/modulation/pitch/trigger/tune/unison 2,277; fts-model-* 2,176; eq-standalone 463; `bundler.toml` | 15 bundles named in `bundler.toml` (FTS EQ, Comp, Reverb, Delay, Modulation, Level, Saturate, Gate, Limiter, Trigger, Meter, Pitch, Unison, Mic, Guide) + Tune (built, not in `bundler.toml`) | as above | Every effect has a bundle; the bundle list equals today's | ≈300 (one registration per effect) | all families, plugin-shell | Low once the shell exists |
| **project/fx-chain → fx-host registry** (engine-side effect registration) | signal-effects 6,851; plugin-processors 3,176 (shared with Signal) | Every built-in effect addressable by id (`signal.fx.*` from `factory.rs`, and the daw `BuiltinClap` path). In-process hosting of the plugins (`Embedded<P>`). C-only extras: Gain, Boost, Transient, Passthrough. `.styx` algorithm files (eq/channel, eq/ssl-e, reverb/plate, delay/tape) loaded by family-clap and Signal | now: signal-effects 0; plugin-processors 27 | plugin-processors' 27 tests by name. **To write**: every id that `factory.rs` and `BuiltinClap` accept today resolves in the new registry (the list comes from today's code) | ≈1,500 total (from ≈10,000) | fx-chain contract, each family | **High**: project files store these ids, and three registries disagree today |
| **ui/kit** (the part from this slice) | fts-audio-ui 9,540; plugin-core canvas 3,647 + meters 969 + ui 118; preset-browser 770 | Knob, sliders, XY pad, mod range, readout, segmented, toggle, dropdown; faceplate kit (knobs, buttons, VU, rack, levers); chrome; gesture layer; WGSL compositing; theme; preset library + panel | now: fts-audio-ui 3 (VU geometry), plugin-core 5. b79^: fts-audio-ui 118, preset-browser 41 | The b79^ fts-audio-ui and preset-browser tests whose behaviour survives, as pure gesture functions | ≈6,000 (−60%): duplicate theme (fts-audio-ui vs plugin-core canvas, ratio 0.98), duplicate meters/spectrum (0.69) and level (0.55), ≈600 lines of unused widgets, and the look moves to Frame | Frame (pinned tag) | Medium |
| **<family>-face, effect faces** (plugin-faces effect part) | plugin-faces effect faces 22,164 + shared 363 | Hardware-style vector faces written out as `.frame` + catalogs: compressors (FET, opto, VCA, tube, vari-mu, SC, lane faces), EQ units, delays, reverbs, saturators, modulation. Animated meters, reels, lamps. Bound to params and streams by namespaced address | now: 0. b79^: `comp_fet` 5, `comp_tube` 6, `comp_vca_eq` 4, `comp_lane` 2, `delay_saturate` 9, `reverb_modulation` 7, `verb_480` 4, `frame_assets` 2, `stable_ids` 2, `motion` 3 | (e). `a_second_regeneration_is_byte_identical`; `a_loaded_face_renders_like_the_one_in_memory` | ≈20,000 (−10% at most; section 4 shows it's not copy-paste) | Frame | Medium: art the owner presumably cares about |
| **instruments rig faces** (accounted here, owned by the instruments worker) | plugin-faces rig_* + suite_* 62,014 | Amp heads, cabs, pedals, rack units for the guitar rigs (suites: Blackout Gain, Boutique Clean, Djent Forge, Funk Rhythm, Modern Rhythm, Poly Clean, Studio Blues; rig Blues; rig time: reverbs 12,070, delays 6,309) | b79^: `suite_*` tests 7 files (≈38 tests), `suites_forge_rhythm_blackout` 7 | Same as (e) | ≈60,000 | Frame | Moved out of dsp. **The plan doesn't place it** |
| **project/editing-tools** (to add; from this slice) | editing 1,703; rhythm-editing 2,066 | Quantize (grid scan, lock in order/anchored, hold gestures), groove learn/rank, drum fills and moments, comping (similarity, splice), seams with crossfades, level; slip-vs-stretch hybrid planner, hit placement, the drum-edit plan, group render | now: rhythm-editing 38. b79^: editing 67 inline | The 38 + 67 tests | ≈3,700 | item, take, hits | Medium |
| **project/tempo → tempo-detect** (not in the plan) | tempo-map 3,547 | Onsets (librosa port), tempo estimate, beat tracking, snap to hits, backbeat phase, added/dropped beat repair, bar-1 candidates, meter guess, one point per bar, RPP TEMPOENVEX output, eval/compare, CLI | now: 49 (41 inline, `tests/synthetic.rs` 5, `tests/reference_set.rs` 3 skipped without private songs) | The 49 tests; `reference_set` runs in a CI job with the songs, and a skip there fails | ≈3,500 | tempo contract | Medium |
| **music/chart-analysis** (to add; music worker) | keyflow-daw-analysis 339 | Chord detection from MIDI and chart text, as an RPC | now: 0 | **To write**: a known MIDI progression yields the known chart | ≈150 | keyflow | Low |

Not ported, with evidence (also in section 1): stretch-wsola (a copy, users 0), stretch-host-tests, rhythm-daw-live (excluded), rhythm-bench (users 0), stem-separation (users 0), eq-standalone (users 0), frame-view and frame-editor (Frame's; users 0).

## 4. Repetition, measured

**Scripts:**
- `/Volumes/build-disk/development/wt/parity-dsp-scratch/rep/sim.py`: line normalisation, difflib ratio, and shared-line share.
- `/Volumes/build-disk/development/wt/parity-dsp-scratch/rep/fndup.py`: identical normalised function bodies.
- `/Volumes/build-disk/development/wt/parity-dsp-scratch/agent-ui/similarity.py`, `agent-plugins/similarity.py`.

They run on the worktree at `6985ad98f`.

**How lines are normalised:**
- **raw**: strip whitespace, drop blank and comment lines.
- **lit**: raw, plus every number becomes `N` and every string becomes `S`.
- The plugin and UI scripts also replace effect names in identifiers with `FX`.

**plugin-faces** (84,541 lines, 173 files):

| Measure | raw | lit |
|---|---|---|
| Distinct lines / all lines | 0.38 | 0.24 |
| Lines whose text occurs elsewhere in the crate | 0.70 | 0.83 |
| … excluding bracket-only lines | 0.54 | 0.67 |
| **Whole functions repeated verbatim** (≥4 lines) | 32 bodies, **440 redundant lines (0.5%)** | 38 bodies, 558 lines (0.7%) |
| Lines holding a numeric or string literal | 40% | |

Pairwise, on the files most likely to repeat:

| Pair | Lines | difflib ratio raw / lit | Shared lines raw / lit |
|---|---|---|---|
| suite_modern_rhythm/amps vs suite_boutique_clean/amps | 1,340 / 1,323 | 0.07 / 0.08 | 0.36 / 0.52 |
| modern_rhythm/amps vs studio_blues/amps | 1,340 / 1,311 | 0.08 / 0.09 | 0.32 / 0.45 |
| modern_rhythm/amps vs djent_forge/amps | 1,340 / 1,390 | 0.04 / 0.14 | 0.41 / 0.53 |
| modern_rhythm/cab vs studio_blues/cab | 867 / 812 | 0.13 / 0.17 | 0.48 / 0.64 |
| studio_blues/cab vs boutique_clean/cab | 812 / 557 | 0.06 / 0.11 | 0.37 / 0.55 |

**Reading the plugin-faces numbers:**
- The faces are **not the same code repeated per effect**. Each file draws a different piece of hardware procedurally: path strings, textures and coordinates. The sequence ratio between sibling files is 0.04–0.17.
- The 32–64% "shared lines" are idioms (`let mut n = draw::path(`, argument lines) that appear in many places with different values around them.
- Only 0.5–0.7% is copied functions.
- So the rewrite cannot claim plugin-faces gets much smaller by removing repetition. The honest levers are elsewhere:
  - **Where it lives.** 62,014 of its lines are rig/amp/pedal faces that belong to instruments, not dsp.
  - **What is source.** The generated `.frame` files (123 MB, regenerated by `just faces`, not in git) could become the asset and the generator a tool. That moves lines out of the Rust count without dropping behaviour, and it's an owner's decision.
  - **Dropping faces.** Not allowed by parity.

**plugin-ui editors** (agent measurement, `agent-ui/similarity.py`):

| Group | Pairwise ratio | Lines also in another file |
|---|---|---|
| `control_view.rs` (delay, reverb, saturate, modulation) | 0.53–0.73 | 56–72%; 103 lines in all four (sizing, `resize_hint`, shell, theme, context) |
| `faces.rs` (same four) | 0.17–0.29 | 21–31% |
| `viz.rs` (comp, delay, reverb, modulation) | 0.31–0.56 | 29–44% |
| `viz.wgsl` | 0.04–0.11 | 6–13% |

Near-copies:
- `comp/ui/preset_view.rs` vs `reverb/ui/preset_view.rs`: 0.80.
- `fts-audio-ui/src/theme.rs` vs `plugin-core/src/canvas/theme.rs`: 0.98 (356 / 346 lines).
- Four byte-identical 111 KB `tailwind.css` files pulled in with `include_str!` (not Rust lines).

**Plug-in wrappers** (agent measurement, `agent-plugins/similarity.py`):

| Pair | Lines | Ratio | Shared / min |
|---|---|---|---|
| fts-model comp vs saturate | 354 / 330 | 0.42 | 0.47 |
| fts-model comp vs reverb | 354 / 322 | 0.40 | 0.47 |
| fts-model saturate vs reverb | 330 / 322 | 0.41 | 0.49 |
| mean of 15 fts-model pairs | | 0.33 | 0.47 |
| limiter vs modulation plugin | 224 / 223 | 0.40 | 0.46 |
| limiter vs mic | 224 / 319 | 0.33 | 0.46 |
| mean of 28 fx-plugin pairs | | 0.38 | 0.46 |

- 84 substantive lines are common to all three of comp/saturate/reverb: the `Plugin`/`ClapPlugin`/`Vst3Plugin` constants, I/O layout, editor hookup, the `StagePool` loop over `MAX_STAGES`, latency reporting and exports.
- limiter/modulation/mic share 56.
- The six `family-clap` shells are already one macro call each (8 lines).

**What this supports:**

| Layer | Today | Estimate | Why |
|---|---|---|---|
| Algorithms (`dsp` 63,185, dsp-core 5,423, stretch 1,610, analysis libraries 11,160) | ≈81,400 | ≈80,800 | The plan's own rule; minus the WSOLA copy (537) |
| Effect wrappers + engine registration (fts-model-*, fx/*, family-clap, plugin-processors, signal-effects, plugin-core `fx/`) | ≈18,600 | ≈6,500 (−65%) | Four parallel layers over the same effects become one processor per family + one shell. About a third of each wrapper is measured boilerplate; the param trees (≈3,600) stay as contracts |
| Editors + widget kit (plugin-ui, fts-audio-ui, plugin-core canvas/meters/editor/ui, preset-browser) | ≈36,700 | ≈22,000 (−40%) | Measured scaffold repetition in control_view (0.53–0.73), a duplicate theme (0.98), duplicate meters (0.55–0.69), ≈600 lines of unused widgets, look into Frame. Less sure than the wrapper estimate: the visualisers are mostly unique (wgsl 0.04–0.11) |
| plugin-faces | 84,541 | ≈80,000, of which ≈60,000 go to instruments | Measured: not repetitive (0.5% copied functions) |

**Slice estimate:** ≈190,000 non-test lines, against 227,856 today (−17%). The not-ported crates (rhythm-bench, rhythm-daw-live, stem-separation, eq-standalone, frame-view, frame-editor: 4,704) and the Signal bundles and guide (1,795, rewritten by other workers) account for the rest. Of that, ≈120,000 stays in `dsp/`, `ui/kit` and `apps`. The rest is rig faces (≈60,000), analysis and editing moved to project, and Frame's crates. **The claim "far smaller" doesn't hold for this slice.** The algorithms and the art are three quarters of it and don't shrink. The wins are the wrapper layer (−65%) and the kit (−40%).

## 5. What the plan gets wrong or misses for this slice

1. **Families in the code that have no folder in the plan,** not even in "to add":
   - **metering** (meter-plugin, dsp-core `meter/` 886, plugin-core `meters/` 969; the plan's `meter` crate appears in the `studio-engine` assembly with no folder).
   - **tune/unison** (place under `dsp/pitch`).
   - **level** is `vocal-leveling`, but its stored lanes make it an item-kind concern too.
   - **stack** (the lane × stage topology every effect plugin uses, with gain compensation and latency) has no home; it belongs in `dsp/shared`.
   - **analyzer** (reverb character, null test, EQ distance) is a measuring kit, not a user feature; the plan's `dsp/analysis` holds only `hits` and `pitch-detect`.
2. **Crates the "Where today's code goes" table doesn't mention:**
   - plugin-processors (shared with Signal, so it touches the signal worker's slice)
   - stretch-abi, stretch-wsola, stretch-host-tests
   - every `analysis/*` crate: editing, rhythm-editing, rhythm-hits, tempo-map, pitch-core, keyflow-daw-analysis, onnx-env, stem-separation, rhythm-bench, rhythm-daw-live
   - fts-audio-ui, preset-browser, frame-view, frame-editor, eq-standalone
   - guide-plugin, nam-plugin, signal-sampler-clap
3. **`plugin-faces` → "one -face per effect" is wrong for 73% of it.** 62,014 of 84,541 lines are guitar-rig faces (amps, cabs, pedals, the rig's own reverbs and delays), which belong under instruments. Also, the faces are generated `.frame` assets read from disk by mixer-view and guitar-ui, not Dioxus panels. A `-face` crate in the plan's sense would hold the generator *and* bind the result to `-params`.
4. **The parameter contract has two sources today, and the plan assumes one.**
   - Ranges, defaults and units are in `plugin-core/src/fx/*.rs` (176 `Param::new` calls, nice-plug types).
   - The engine side has separate `ParamSpec` tables in `signal-effects` and `plugin-processors`, and the trigger's tree is in plugin-ui.
   - Each `<family>-params` must be reconciled from all of them, and the persisted ids and keys kept, because projects store them.
5. **Plug-in identity isn't in the plan.**
   - Two crates per effect claim the same CLAP/VST3 id.
   - The "nested × 8 stages" parameter layout defines what hosts see.
   - The plan's `plugin-shell` must fix ids, parameter ids and state format as a compatibility contract, with a test.
6. **Data dependencies the plan doesn't list:**
   - private mic models (`.micm`, not in `assets.txt`)
   - ONNX models (HuggingFace, sha in `rhythm-hits/models.json`, ADTOF non-commercial)
   - librubberband and world-sys (C libraries)
   - IR files for reverb
   - the private song set for tempo-map's `reference_set`
7. **Step 4's gate ("its old reference renders pass") assumes renders exist and are checked.** For reverb they are, partly: 3 live goldens plus 55 orphans. Modulation, pitch, level, trigger, align, mic (without private data), transient and multiband have no reference renders. They have to be recorded from the old code **before** it is ported.
8. **`stretch-hq` in the plan has no old code** (new). `stretch-wsola` exists in the code but not in the plan, and it duplicates `dsp/pitch/wsola.rs`.

## 6. Totals

```
$ python3 proposals/studio/count.py --total \
    crates/studio-engine/dsp crates/studio-engine/analysis \
    crates/studio-engine/plugins crates/studio-connect/plugin-ui
code    test   tests  total   path
82421   5613   245    119017  crates/studio-engine/dsp
13711   2662   91     20258   crates/studio-engine/analysis
13843   2427   28     21544   crates/studio-engine/plugins
117881  1716   49     142137  crates/studio-connect/plugin-ui
227856  12418  413    302956  TOTAL
```

Sum of the crate table's code column (52 crates, `count.py` per crate): **227,856**. That equals the `--total` code figure.

| | Code | Test lines | Tests |
|---|---|---|---|
| Today, this slice (`6985ad98f`) | 227,856 | 12,418 | 413 |
| The same code at `b79cf3475^` (`features/dsp/*` minus nam, `features/ui/{fts-audio-ui,plugin-faces,plugin-core}`, `features/preset-browser`, `features/editing`, `apps/plugins`) | 207,520 | 62,484 | 2,316 |
| Estimate after the rewrite (section 4) | ≈190,000 | ≥ 62,484 to restore, plus the new checks | |

### Could not determine

- Whether the 206 orphan goldens still match today's `dsp` output. The code has changed since 2026-10-24. Running the restored `golden.rs` tests needs a build, which this task forbids. The first port step must run them on the old code: any that fail there are re-recorded from the old code with a note, never from the new.
- NativeEq/NativeComp/… line counts inside the single 6,203-line `signal-effects/src/lib.rs` (estimates marked inferred).
- How pitch-core splits between detection and correction (≈800 / 800, inferred).
- Whether `fts-model-*` or the family-clap shells are what existing projects reference. The engine loads models through `Embedded`; bundles ship the shells.
