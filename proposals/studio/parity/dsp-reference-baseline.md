# DSP reference baseline: the old tests, run against the old code

**What this is.** The "before" for every DSP port. `parity/dsp.md` found that `b79cf3475` ("cut tests to core", 2026-10-24) deleted the effects' tests but kept their 206 golden reference renders, which no test reads. This page restores those tests against the old code as it is today (`FastTrackStudios/studio` `6985ad98f9e3d481be7f26eb446b625ecda7abb1`), runs them, and records the results. A port is gated on the same tests passing in the new place.

**Where it is.** Branch `ref/dsp-goldens` of `FastTrackStudios/studio`, head `2a7cf50eaa4632c49dfa84e5244a4280f8f650c3`: `6985ad98f` plus one commit that only adds the restored tests and their `[[test]]` entries. It is a reference branch, never merged.

Measured on airlock (M4 mini, aarch64 macOS, 16 GB), rustc 1.99.1, 2026-11-30.

## Result in one line

**All 50 golden tests pass, and all of them pass bit-exact.** Every one of the 206 golden files is read and checked: taking any one of them away fails its test. All 164 restored non-golden tests that compile pass. One restored file, 3 tests, doesn't compile against today's API (below). **No golden needs re-recording.**

## Per family

| Family | Goldens in tree | Golden tests restored / pass / fail | Goldens proven read | Bit-exact (`GOLDEN_EXACT=1`) | Non-golden files restored | Non-golden tests pass / fail / ignored / not built |
|---|---|---|---|---|---|---|
| eq | 37 | 13 / 13 / 0 | 37 of 37 | 13 of 13 tests | 6 (+ `support/allocator.rs`) | 43 / 0 / 0 / 0 |
| delay | 50 | 10 / 10 / 0 | 50 of 50 | 10 of 10 | 1 | 1 / 0 / 0 / 0 |
| reverb | 55 | 8 / 8 / 0 | 55 of 55 | 8 of 8 | 12 | 85 / 0 / 1 / 3 |
| comp | 16 | 9 / 9 / 0 | 16 of 16 | 9 of 9 | 3 | 12 / 0 / 0 / 0 |
| saturate | 48 | 10 / 10 / 0 | 48 of 48 | 10 of 10 | 5 | 23 / 0 / 1 / 0 |
| **Total** | **206** | **50 / 50 / 0** | **206 of 206** | **50 of 50** | **27** | **164 / 0 / 2 / 3** |

The rows are in the inventory's order of size (eq 454 old tests, delay 234, reverb 195, comp 188, saturate 122). Those old totals include the UI, plugin and screenshot tests and the inline tests deleted from `src/`. What this restores is listed under "What was not restored".

The `dsp` crate's own 26 tests (13 inline, 13 in `tests/it`, including the 3 live hall goldens) also pass in the same run, so the full run is 240 passed, 2 skipped.

## Commands and exit codes

Everything ran in `/Volumes/build-disk/development/wt/studio-ref-dsp-goldens`, which has its own `target`. The logs are in its `target/tmp/`. The build is scoped to `-p dsp`, which the brief allows because the point is the measurement. A `-p` build keys differently from a workspace build. kache still restored nearly everything.

| # | Command | Exit | Result | Time |
|---|---|---|---|---|
| 1 | `cargo nextest run -p dsp --no-fail-fast --test golden_comp --test golden_delay --test golden_eq --test golden_reverb --test golden_saturate` | 0 | 50 run, 50 passed | compile 51.7 s, tests 1.08 s, wall 58 s |
| 2 | `GOLDEN_EXACT=1` + the same command | 0 | 50 run, 50 passed | tests 1.07 s (no rebuild) |
| 3 | For each of the 206 golden files: run its family's test binary under `sandbox-exec -p '(version 1)(allow default)(deny file-read* (literal "<that file>"))' <binary> --test-threads 1` | non-zero 206 of 206 | each run fails a test whose output names the denied file. Control run with no deny: `ok. 9 passed` | ~1 min total |
| 4 | `cargo nextest run -p dsp --no-fail-fast` (all of `dsp`'s tests, with the 27 restored non-golden files) | 101 | did not compile: `reverb_pattern_lanes`, `E0609 no field sync_index on type TriggerEngine` (×2) | wall 30 s |
| 5 | The same, with `reverb_pattern_lanes`'s `[[test]]` entry removed | 0 | 240 run, 240 passed, 2 skipped | compile 3.5 s, tests 20.2 s, wall 30 s |

Disk on `/Volumes/build-disk`: 433 GiB free before, 432 GiB after. The worktree's `target` is 611 MB.

**Why run 3.** A golden test that passes doesn't prove it read the file. It would also pass if it computed a name that matched no file and skipped. The harness turns a missing file into a failure (`Mismatch::Missing`), and run 3 shows that for every file, one at a time. APFS doesn't update access times here, so access times couldn't show it.

**Why run 2 matters for the ports.** `GOLDEN_EXACT=1` turns the tolerance off, so a pass means the whole-buffer FNV hash matched. All 206 references were therefore recorded on aarch64 macOS, or on a platform whose libm matches it bit for bit, and the old code still produces them exactly. On x86_64 Linux, expect the tolerance path, `tol × peak` (1e-6 f64, 2.5e-4 f32). **That wasn't measured tonight** (airlock only).

## Failures and their causes

**No golden failed, so no golden needs re-recording.**

`git log b79cf3475^..6985ad98f` on the five families' code (all four paths it has had: `features/dsp/<f>/src`, `features/dsp/src/<f>`, `import/dsp/crates/dsp/src/<f>`, `crates/studio-engine/dsp/dsp/src/<f>`) shows these changes since the goldens were recorded:

| Commit | Date | Change | Effect on goldens |
|---|---|---|---|
| `18ea54fe8` | 2026-11-23 | "Initial pure-Rust DSP workspace extracted from fts-fx". This is the imported dsp repository's history. `d7de09470` (2026-11-25) replaced `features/dsp` with it | none: bit-exact |
| `32c4ea12a` | 2026-11-25 | perf(comp): no log10 under the threshold, "its reduction bit for bit" | none: bit-exact, so the claim holds |
| `7e7dbd273` | 2026-11-24 | feat(eq): a dynamic band driven from outside, "a null at rest" | none |
| `2ec3d6468` | 2026-11-25 | perf(eq): band by band over the block, "bit for bit" | none: bit-exact |
| `1cc24f0a4` | 2026-11-24 | fix(reverb): a reset chain sounds as a fresh one | none on the goldens (they render from a fresh chain) |
| `72292e117` | 2026-11-24 | feat(reverb): Non-Linear keyed by hits | none (new API; the goldens use the unkeyed path) |
| `1a4948fdf`, `a9c2d67e9` | 2026-11-25 | perf(reverb): cubic read, stage-at-a-time Room/Hall, "bit for bit" | none: bit-exact |

So every change to the sound since the goldens was output-preserving, as its commit claimed. The goldens are the right reference for the ports as they stand.

**The one restored file that doesn't compile: `reverb/tests/pattern_lanes.rs` (3 tests).** It sets `modulator.trigger.sync_index = …` (lines 38 and 130). At `b79cf3475^`, dsp-core's `TriggerEngine` had `pub sync_index: usize`, an index into `SYNC_TABLE`. Today's dsp-core, from the imported dsp repository (`18ea54fe8`), has `pub division: SyncDivision` instead. Making the test compile means changing what it sets, which is a body edit, not a path edit, so it was left out of the build: the file is restored, but its `[[test]]` entry is a comment that says why. Whoever ports the reverb's pattern lanes maps `sync_index` 9 → `SyncDivision::Beat(4.0)` (both are the "1/1 bar" default) and the test's `SYNC_2_BEATS` likewise, says so in the commit, and then sees the tests pass.

**Passes that test nothing.** Two restored tests pass without testing anything, and they did the same at `b79cf3475^`:
- `reverb_ir_samples` (2 tests) reads WAVs from `<crate>/../../ir_samples` and returns early with "skipping: no IRs" when the folder is missing. That folder doesn't exist at `b79cf3475^` or at `6985ad98f`, and there is no `scripts/fetch_irs.sh`. Separately, the four WAVs in `b79^:features/dsp/reverb/tests/irs/` (1.8 MB; `Cathedral 6s.wav` is 1.15 MB, over the repo's 1 MB asset rule) were deleted and no restored test reads them. **For the owner:** give these IRs an `assets.txt` entry and point the test at it, so a missing set fails instead of passing.
- The two `#[ignore]`d tests (`reverb_ir_metrics::probe_chamber` "temporary probe", `saturate_gain_comp::deviation_table`) were ignored in the originals too.

## Every edit made to a restored file

Each restored file is the `b79cf3475^` file with only these changes. That is checked mechanically: undoing the rename (`dsp::<family>::` → `<family>::`, `dsp::stack::` → `fx_stack::`) gives back every non-golden file byte for byte, and `eq/tests/support/allocator.rs` is byte-identical. The rustfmt pre-commit hook was skipped (`SKIP=rustfmt`) for this reason: it would have reordered imports and rewrapped lines.

1. **Crate paths.** The 19 effect crates were folded into one `dsp` crate (`35278ddd6`), so `comp::…`, `delay::…`, `eq::…`, `reverb::…` and `saturate::…` became `dsp::comp::…` and so on, in `use` lines, in fully qualified paths in bodies (for example `eq::Error::UnsupportedFilter`, `comp::CompChain::new()`) and in one doc link. `saturate/tests/gain_comp.rs`'s `fx_stack::` became `dsp::stack::` (the FX stack is now `dsp::stack`, the same `Stage` trait and `verify::FULL_RANGE_BOUND_DB`).
2. **The golden directory (the five `golden.rs` files only).** `use dsp_core::golden;` was replaced by a local macro of the same name:
   ```rust
   macro_rules! golden {
       () => {
           dsp_core::golden::Golden::new(concat!(env!("CARGO_MANIFEST_DIR"), "/<family>"))
       };
   }
   ```
   because `dsp_core::golden!()` resolves to `<manifest>/tests/golden`, which is `dsp/tests/golden` (the live goldens), while the family's references stayed at `dsp/<family>/tests/golden`. The call sites (`let g: Golden = golden!();`) are unchanged.
3. **`Cargo.toml`.** `dsp` has `autotests = false`, so each restored file got a `[[test]]` entry: `golden_<family>`, `<family>_<file>`, with `required-features = ["<family>"]` (`gain_comp`: `["saturate-profiles", "stack"]`). The dev-dependency on `dsp` with every feature, already there, satisfies them.

No assertion, tolerance or golden file was changed. The golden files and the harness (`dsp-core/src/golden/{golden,alloc,signal,mod}.rs`) are byte-identical between `b79cf3475^` and `6985ad98f` (`git diff --stat` empty).

## What was not restored

These tests import the families' UI, `nice_plug` plugin parameters, `dioxus`/`dioxus_test`, `plugin_core`, renderers, or are behind the removed `native` feature. `dsp` has none of these now. They belong to the faces and parameter ports (`plugin-ui`), not to the sound, and the inventory's checks (c)–(e) cover them.

| Family | Not restored (old test count) |
|---|---|
| eq | `gui_editor` 63, `gui_headless` 1, `gui_smoke` 3, `scene_snapshot` 7, `screenshots` 4, `param_round_trip` 1, `ui_overheads_preset` 5, `proq_presets` 9 (`#![cfg(feature = "native")]`) |
| delay | `families_differ` 1 (`delay::ui::viz`), `knob_readouts` 2, `tempo_sync` 7, `time_field` 14, `screenshots` 1, `param_round_trip` 1 |
| reverb | `families_differ` 1 (`reverb::ui::viz`), `ir_browser` 2, `knob_readouts` 3, `presets` 1, `screenshots` 2, `tempo_sync` 5, `param_round_trip` 1 |
| comp | `gui_editor` 30, `ui_limiter_gui_editor` 7, `screenshots` 12, `tempo_sync` 8, `param_round_trip` 1 |
| saturate | `emphasis_eq` 2 (dioxus), `sat_viz` 3, `knob_readouts` 2, `screenshots` 2, `param_round_trip` 1 |

The inline `#[cfg(test)]` modules that `b79cf3475` cut from the families' `src/` files weren't restored either. Restoring them means editing the old source files, and this branch adds only test files. A port should bring them from `b79^:features/dsp/<family>/src/**` together with the code.

## Per golden file

Every row: **pass, bit-exact** (run 1 passed and run 2 passed under `GOLDEN_EXACT=1`), and **proven read** (run 3: denying the file fails the test named). The test column is the test that failed when the file was denied.

### eq (37)

| Golden | Result | Test that reads it |
|---|---|---|
| `dynamics_compress` | pass, bit-exact | `the_dynamic_bands_hold_their_reference` |
| `dynamics_expand` | pass, bit-exact | `the_dynamic_bands_hold_their_reference` |
| `dynamics_spectral` | pass, bit-exact | `the_dynamic_bands_hold_their_reference` |
| `impulse_all_pass` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_band_pass` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_band_shelf` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_bell` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_flat_tilt` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_high_cut` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_high_shelf` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_low_cut` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_low_shelf` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_notch` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `impulse_tilt_shelf` | pass, bit-exact | `every_shape_holds_its_impulse_response` |
| `magnitude_all_pass` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_band_pass` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_band_shelf` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_bell` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_flat_tilt` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_high_cut` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_high_shelf` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_low_cut` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_low_shelf` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_notch` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `magnitude_tilt_shelf` | pass, bit-exact | `every_shape_holds_its_magnitude_curve` |
| `multiband_eight` | pass, bit-exact | `a_full_multiband_curve_holds_its_reference` |
| `placement_left` | pass, bit-exact | `every_placement_holds_its_reference` |
| `placement_mid` | pass, bit-exact | `every_placement_holds_its_reference` |
| `placement_right` | pass, bit-exact | `every_placement_holds_its_reference` |
| `placement_side` | pass, bit-exact | `every_placement_holds_its_reference` |
| `placement_stereo` | pass, bit-exact | `every_placement_holds_its_reference` |
| `slope_100` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |
| `slope_1200` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |
| `slope_1525` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |
| `slope_250` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |
| `slope_400` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |
| `slope_750` | pass, bit-exact | `the_continuous_slope_ladder_holds_its_reference` |

### delay (50)

| Golden | Result | Test that reads it |
|---|---|---|
| `chain_diffused` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_ducked` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_frozen` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_lr_offset` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_mono` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_pingpong` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_plain` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `chain_wide` | pass, bit-exact | `the_stereo_chain_holds_its_reference` |
| `engine_bbd` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_digital` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_drum` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_filter` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_lo-fi` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_multitap` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_oil_can` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_pitch` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_reverb` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_reverse` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_rhythm` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_shimmer` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_spectral` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `engine_tape` | pass, bit-exact | `every_delay_style_holds_its_reference` |
| `modulated_bbd` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_digital` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_drum` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_filter` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_lo-fi` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_multitap` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_oil_can` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_pitch` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_reverb` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_reverse` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_rhythm` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_shimmer` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_spectral` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `modulated_tape` | pass, bit-exact | `every_style_holds_its_reference_under_modulation` |
| `tick_at_bbd` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_digital` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_drum` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_filter` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_lo-fi` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_multitap` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_oil_can` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_pitch` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_reverb` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_reverse` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_rhythm` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_shimmer` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_spectral` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |
| `tick_at_tape` | pass, bit-exact | `the_time_modulation_entry_point_holds_its_reference` |

### reverb (55)

| Golden | Result | Test that reads it |
|---|---|---|
| `chain_frozen` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_narrow` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_plain` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_saturated` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_tilted` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_tremolo` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `chain_wide` | pass, bit-exact | `the_chain_controls_hold_their_references` |
| `ir_bloom_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_bloom_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_chorale_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_chorale_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_cloud_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_cloud_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_convolution_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_convolution_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_freeverb_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_freeverb_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_hall_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_hall_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_magneto_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_magneto_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_nonlinear_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_nonlinear_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_plate_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_plate_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_random_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_random_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_reflections_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_reflections_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_room_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_room_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_shimmer_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_shimmer_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_spring_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_spring_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_swell_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_swell_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_velvet_long` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `ir_velvet_short` | pass, bit-exact | `every_algorithm_holds_its_impulse_response` |
| `prog_bloom` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_chorale` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_cloud` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_convolution` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_freeverb` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_hall` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_magneto` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_nonlinear` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_plate` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_random` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_reflections` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_room` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_shimmer` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_spring` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_swell` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |
| `prog_velvet` | pass, bit-exact | `every_algorithm_holds_its_reference_on_programme` |

### comp (16)

| Golden | Result | Test that reads it |
|---|---|---|
| `chain_stereo_lookahead` | pass, bit-exact | `the_full_chain_holds_its_reference_in_stereo` |
| `curve_clean` | pass, bit-exact | `the_static_gain_curve_is_pinned_per_style` |
| `curve_fet` | pass, bit-exact | `the_static_gain_curve_is_pinned_per_style` |
| `curve_optical` | pass, bit-exact | `the_static_gain_curve_is_pinned_per_style` |
| `curve_reserved` | pass, bit-exact | `the_static_gain_curve_is_pinned_per_style` |
| `curve_vca` | pass, bit-exact | `the_static_gain_curve_is_pinned_per_style` |
| `extreme_gentle` | pass, bit-exact | `extreme_settings_hold_their_references` |
| `extreme_hard_knee` | pass, bit-exact | `extreme_settings_hold_their_references` |
| `extreme_limit` | pass, bit-exact | `extreme_settings_hold_their_references` |
| `gain_reduction_trajectory` | pass, bit-exact | `the_gain_reduction_trajectory_is_pinned_not_just_the_output` |
| `multiband` | pass, bit-exact | `the_multiband_split_holds_its_reference` |
| `style_clean` | pass, bit-exact | `every_style_holds_its_reference_on_program_material` |
| `style_fet` | pass, bit-exact | `every_style_holds_its_reference_on_program_material` |
| `style_optical` | pass, bit-exact | `every_style_holds_its_reference_on_program_material` |
| `style_reserved` | pass, bit-exact | `every_style_holds_its_reference_on_program_material` |
| `style_vca` | pass, bit-exact | `every_style_holds_its_reference_on_program_material` |

### saturate (48)

| Golden | Result | Test that reads it |
|---|---|---|
| `digital_b24.0_r1.0_d0.0` | pass, bit-exact | `the_digital_stage_holds_its_reference_across_word_and_rate` |
| `digital_b24.0_r6.0_d0.0` | pass, bit-exact | `the_digital_stage_holds_its_reference_across_word_and_rate` |
| `digital_b5.5_r3.7_d0.0` | pass, bit-exact | `the_digital_stage_holds_its_reference_across_word_and_rate` |
| `digital_b6.0_r1.0_d1.0` | pass, bit-exact | `the_digital_stage_holds_its_reference_across_word_and_rate` |
| `digital_b8.0_r1.0_d0.0` | pass, bit-exact | `the_digital_stage_holds_its_reference_across_word_and_rate` |
| `emphasis_pre` | pass, bit-exact | `the_emphasis_pair_holds_its_reference_and_stays_invertible` |
| `emphasis_round_trip` | pass, bit-exact | `the_emphasis_pair_holds_its_reference_and_stays_invertible` |
| `mix0_out+0db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix0_out+6db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix0_out-12db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix100_out+0db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix100_out+6db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix100_out-12db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix35_out+0db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix35_out+6db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `mix35_out-12db` | pass, bit-exact | `mix_and_output_trim_hold_their_references` |
| `preamp_clean` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `preamp_diode` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `preamp_hard` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `preamp_opamp` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `preamp_transformer` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `preamp_tube` | pass, bit-exact | `every_preamp_shaper_holds_its_reference_in_stereo` |
| `shaper_clean` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `shaper_diode` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `shaper_hard` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `shaper_opamp` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `shaper_transformer` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `shaper_tube` | pass, bit-exact | `the_preamps_static_transfer_is_pinned_per_shaper` |
| `sweep_hard_drive0` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_hard_drive100` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_hard_drive25` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_hard_drive50` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tanh_drive0` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tanh_drive100` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tanh_drive25` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tanh_drive50` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tape_drive0` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tape_drive100` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tape_drive25` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tape_drive50` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tube_drive0` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tube_drive100` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tube_drive25` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `sweep_tube_drive50` | pass, bit-exact | `every_curve_holds_its_reference_across_the_drive_range` |
| `transfer_hard` | pass, bit-exact | `the_transfer_curve_itself_is_pinned` |
| `transfer_tanh` | pass, bit-exact | `the_transfer_curve_itself_is_pinned` |
| `transfer_tape` | pass, bit-exact | `the_transfer_curve_itself_is_pinned` |
| `transfer_tube` | pass, bit-exact | `the_transfer_curve_itself_is_pinned` |


## The recipe a port follows

The same tests, in the new place, before the code:

1. **Take the files from the reference branch, not from `b79cf3475^`**: `git show origin/ref/dsp-goldens:crates/studio-engine/dsp/dsp/<family>/tests/golden.rs` and the non-golden files beside it. They already compile against today's names.
2. **Copy the references unchanged**: `crates/studio-engine/dsp/dsp/<family>/tests/golden/*.golden` into the new crate's `tests/golden/`. Then the local `golden!()` macro can go and `dsp_core::golden!()` (or its new-place equivalent) is used again. Copy the harness's comparison rule exactly: hash first, then 64 windows and 64 probes within `tol × peak`, `tol` 1e-6 for f64 and 2.5e-4 for f32.
3. **Change only paths**: `dsp::<family>::` → the new crate's path. Note every edit in the commit, and never touch an assertion, a tolerance or a `.golden` file. If an API was renamed (as with `pattern_lanes`'s `sync_index`), write the mapping in the commit.
4. **Watch them fail** against the empty or stubbed crate (`docs/content/testing/_index.md`, "Ports: the old tests come first").
5. **Port until they pass**, then run three checks:
   - `cargo nextest run <the new crate's golden test>`: all pass.
   - On aarch64 macOS: the same with `GOLDEN_EXACT=1`. **The old code passes it bit-exact for all 206**, so a port that claims to be a straight port of the algorithm must too. A port that passes only within tolerance has changed float operations. That may be fine (an iterator rewrite, fused multiply-add), but say which.
   - **Proven read**: deny each `.golden` file in turn and see its test fail. On macOS: `sandbox-exec -p '(version 1)(allow default)(deny file-read* (literal "<abs path>"))' <test binary> --test-threads 1`. On Linux, temporarily `chmod 000` a copy in a scratch checkout. The count must be the same as here (eq 37, delay 50, reverb 55, comp 16, saturate 48).
6. **The non-golden tests**: the same restored set must reach the same counts as the per-family table above (eq 43, delay 1, reverb 85 + 1 ignored, comp 12, saturate 23 + 1 ignored), and `pattern_lanes`' 3 once mapped.
7. **Never re-record a golden from the new code.** If one ever has to change, re-record it from `ref/dsp-goldens` (the old code), with the reason in the commit, and only with the owner's agreement.

## Could not determine

- **x86_64 Linux.** Whether the goldens pass there (by hash or within tolerance) wasn't measured: airlock only. The harness's comment says cross-platform drift was measured at about 1e-8 of peak (delay, f64) and 2e-5 (saturator, f32), inside tolerance. thebattleship should run the same command once.
- **That the restored non-golden tests fail when the code is broken.** The golden tests were proven to depend on their files. The 164 non-golden tests were only seen to pass, as the originals did. "Make it fail once" for them is the port's step 4.
