# The parity walk (2026-12-01, voyager)

Every row of [`PARITY.md`](../PARITY.md) table 1, and gate items G1, G4 and G6,
judged against `rewrite` at `d69c893d1`, on voyager (macOS, Apple Silicon,
Rust 1.99.1). One state per row:

- **done**: with evidence someone can run (crate and test name, or a generated
  table line). "Ran on voyager" means the walker ran `cargo test -p <crate>` in
  the rewrite for this walk and saw it pass.
- **partly**: what is there with its evidence, and exactly what is missing.
- **not started**.
- **not carried** / **rebuilt new**: by the owner's word, quoted from
  [`REPORT.md`](../REPORT.md).

Strict: where unsure, partly. No code was changed. "A test would close" lists
small gaps one test would settle.

## Rows 1 to 17 (project/transport to project/import conversion)

Rewrite at `d69c893d1` (`/Volumes/dev-drive/wt/studio-rw-editing-engine`). "ran on voyager" means `direnv exec . cargo test -q -p <crate>` was run on this Mac for this walk. ACTION-SERVED and ACTION-COVERAGE are `reference/6985ad98f/ACTION-SERVED.md` and `reference/6985ad98f/ACTION-COVERAGE.md` / `coverage.tsv`. Old Studio is `6985ad98f`.

<a id="row-1"></a>

### 1. `project/transport`

**State: partly**

- **Since the walk** (`rw/old-tests`, `dc4d9662`, `d8b0ec38`): the old `transport_engine` suite (21) is ported, each test to the crate that does the work now: `time` `tests/old_transport_clock.rs` 3 pass; `tempo-map` `tests/old_transport_tempo_map.rs` 7 pass, 1 ignored; `transport-engine` `tests/old_transport_engine.rs` 7 pass, 3 ignored. Ignored as not built: `varispeed_doubles_advance` and `static_map_varispeed` (no play rate on the transport), `cancel_disarms` (no taking back a sent seek), `soft_clock_recovery_unfreezes_playhead` (nothing keeps the playhead moving when the sound card stops calling back). `locate_pdc` (8) is ported in `studio-engine` `tests/old_locate_pdc.rs`: 2 pass, 6 ignored as not built (the locate declick; render-ahead); run with `--ignored`, the whole-render ones fail only at the click check (a cut of about 0.19 where the old engine faded), their alignment and no-stale checks pass. The check's loop scenario is in `transport-engine` `tests/process.rs`: as written (from 1.9 s, ten 128-frame blocks) it never reaches the loop's end; from 1.99 s it jumps back on the 96th frame of the fourth block, exact (both pass). All ran on voyager. Still missing: the cursor's old tests (`cursor` 17), the bar's tap-to-seek, `every_transport_press_runs_an_action` (the app maps the bar's presses inline in `apps/studio/src/screen.rs`, and its Forward button is wired to nothing), and the four features not built.
- **Since the walk** (`rw/engine-faults`, `916a2fa2`, `6563d908`): **a locate while playing is declicked**: the old place plays on 128 frames and is faded out at the master, the new faded in (old Studio's `declick.rs`); `SeekNow` (`transport.seek_now`) moves at once, for a set's hand-over. **CancelSeek** (`transport.cancel_seek`) takes back a seek that hasn't landed. Moved from ignored to passing: `old_locate_pdc.rs` the four whole-render declick tests, `old_transport_engine.rs: cancel_disarms`. Still ignored: varispeed (2), the soft clock, the two rendered-ahead locates. **Correction to the walk:** the cursor's 17 old tests are ported, under their old names, in `timeline-state` `src/cursor.rs` (the old and new name lists match exactly; `cargo test -p timeline-state` 22 passed on voyager). One difference from old Studio, decided and written in `old_locate_pdc.rs`: the splice is at the jump plus the latency plus the fade (old: plus the longer of the two), so the old place is heard, fading, up to 2.7 ms longer; the new place lands on the same frames.

- **Since the walk** (`rw/engine-faults`, `a7fbaef6`): the transport bar's presses are a value (`apps/studio/src/presses.rs`): **Forward is wired** (the next section, after the last the song's end; it did nothing) and Back is old Studio's (this section's start, within a second the one before; it went to 0). Ported: `every_transport_press_runs_an_action` (`studio --lib presses`, with three rule tests: 4 pass on voyager).

- Evidence:
  - `features/project/transport/transport`: per-action and refusal tests in the contract (`play_is_refused_while_playing`, `seek_is_refused_off_the_timeline`, `a_tempo_outside_the_range_is_refused`, `a_loop_range_too_short_or_off_the_timeline_is_refused`, `looping_on_is_refused_without_a_range`, `stop_returns_or_stays`) (ran on voyager: 28 passed).
  - `features/project/transport/transport-engine` `tests/process.rs`: `a_loop_jumps_back_on_the_frame_it_reaches_the_end` (loop 0.25 to 0.5 s, 512-frame block, jump on the exact frame), `a_short_loop_jumps_back_as_often_as_it_must`, `processing_allocates_nothing_while_the_transport_is_driven` (ran on voyager: 16 passed).
  - `features/project/transport/timeline-state` (`src/cursor.rs`): the old daw-timeline cursor rules re-made: `play_remembers_where_it_started_and_stop_returns_there`, `a_locate_while_playing_is_the_new_start`, `a_locate_while_stopped_remembers_nothing`, `the_cursor_glides_between_reports`, `a_silent_engine_does_not_run_away` (ran on voyager: 22 passed).
  - Bar: `features/project/transport/progress-view-model`: `a_tap_on_a_section_seeks_to_its_start`, `a_tap_on_a_bar_seeks_to_where_it_starts` (ran on voyager: 22 passed; progress-view 4 passed); the progress bar is mounted in the app (`apps/studio/src/screen.rs:1039`).
  - Heard: `apps/studio-engine/tests/engine.rs: it_plays_a_click_on_every_beat_from_where_it_was_sought_to` (named in ACTION-SERVED "the transport is heard too"); ACTION-SERVED: `transport.play/stop/seek/set_tempo/set_loop_range/set_looping/set_metronome` served by the engine; ACTION-COVERAGE: every old SESSION_* transport action covered.
- Missing:
  - The named old tests are not ported: `transport_engine` (21, among them `loop_wraps_when_block_overshoots_by_multiple_iterations`, `varispeed_doubles_advance`), `soft_clock_recovery_unfreezes_playhead`, `locate_pdc_tests` 8 (`a_locate_while_playing_is_declicked_rendered_{whole,ahead}`, `play_after_stop_hears_nothing_stale`), `every_transport_press_runs_an_action` (none found by name in the tree).
  - Varispeed / play rate: no `set_playrate` in the transport contract and no refusal test (set_playrate ≤ 0).
  - No soft clock that runs with no device and hands back after the device dies; no test.
  - No declick of a locate while playing; no test.
  - The check's own scenario (48 kHz, 128-frame blocks, loop 1.0 to 2.0 s, play from 1.9 s for 10 blocks, positions exact to the sample) is not written as such (the existing loop test is 0.25 to 0.5 s, one 512-frame block).
  - `features/project/transport/transport-bar`: 0 tests; nothing shows each control emits the same transport action.
  - REPORT: "about 1 in 20 transport actions sent to a fresh offline engine never apply"; not shown fixed here.
- A test would close: the check's loop scenario in `transport-engine/tests/process.rs` (128-frame blocks, 1.0 to 2.0 s, from 1.9 s, 10 blocks); one transport-bar test per button asserting the action it emits.

<a id="row-2"></a>

### 2. `project/tempo` (+ tempo-detect)

**State: partly**

- **Since the walk** (`rw/old-tests`, `dc4d9662`): old `transport_engine/tempo_map.rs` (8) ported to `tempo-map` `tests/old_transport_tempo_map.rs`: 7 pass on voyager (`TempoMap::from_points` is the old `build_dynamic_from_time_bpm`), `static_map_varispeed` ignored (no play rate).

- Evidence:
  - `features/project/tempo/tempo-map` `src/tests.rs`: `time_to_bars_to_time_round_trips_over_a_ramp_and_a_meter_change` (120 to 90 bpm linear ramp over 8 bars, then 7/8; 2,000 random times back within 1e-9 s, both through bars and through beats): the check's round trip, done. Old ones re-made: `integrates_linear_tempo_shape`, `integrates_hold_tempo_shape`, `build_from_time_bpm_handles_origin_point`, `build_from_time_bpm_takes_a_step_as_the_last_point_at_its_moment`; Bezier: `a_bezier_ramp_lands_where_its_tempo_says`; per-action refusals (`set_tempo_is_refused_out_of_range_or_before_the_start`, `add_is_refused_on_a_taken_time_or_for_a_bad_point`, `move_is_refused_…`, `point_setters_are_refused_…`) (ran on voyager: 27 passed).
  - `features/project/tempo/timebase` (ran on voyager: 15 passed); `features/project/document/project` `a_tempo_change_moves_a_beats_item_and_not_a_time_one`.
  - `features/project/tempo/tempo-detect`: 49 tests in TESTS.md (moved as is) (ran on voyager: 49 passed, the reference set skipping).
  - ACTION-SERVED: tempo 10 actions "document"; ACTION-COVERAGE: TEMPO_SET, TEMPO_MAP_SET, ARRANGE_TEMPO covered.
- Missing:
  - No test that the same map read from an RPP and from a session document gives identical points (`rpp-to-project` has no tempo test beyond a MIDI item's own tempo; `session-text` round-trips its own text only).
  - `tempo-detect/tests/reference_set.rs`: `last_christmas_is_the_accepted_map` and its siblings print "skipped" and pass when the private song set is absent; the row's check says the skip must fail.
  - Old session `time` 5, `tempo_plan` 3, tempo engine 2 and engine-core `a_reaper_projects_own_regions_are_its_sections` not found by name.
  - `bar_one` (SONGSTART / first non-intro section) not found as a tested rule.
- A test would close: open one RPP fixture with a tempo ramp and a meter change through `rpp-to-project`, write it with `session-text`, read it back, assert equal points; make `reference_set.rs` fail (not return) when `TEMPO_MAP_SONGS` is set but missing, or under a CI flag.

<a id="row-3"></a>

### 3. `project/tracks`

**State: partly**

- Evidence:
  - `features/project/tracks/track` `src/tests.rs`: per-action and refusal tests (`add_is_refused_for_a_taken_id_or_a_missing_folder`, `remove_is_refused_for_a_missing_track_or_a_full_folder`, `move_is_refused_off_the_end_into_itself_or_for_a_missing_track`), and `folders_stay_a_tree_whatever_moves_are_made` (exhaustive over 3 rounds of moves of 5 tracks) (ran on voyager: 11 passed; track-fader 6 passed).
  - `features/project/tracks/track-conformance` (`every_action_does_what_the_rule_says`, `a_refused_action_changes_nothing`); mute/solo/arm/monitor/polarity/colour live in `mixer` (row 5), groups in `features/project/groups/group` (27 tests).
  - REAPER folder depth read: `rpp-to-project` `folders_nest_by_the_depth_change_and_a_track_off_its_parent_is_noted`, `a_last_track_closes_as_many_folders_as_it_says`.
  - ACTION-SERVED: `track.add_track/remove_track/rename_track/move_track` "document, heard or seen" (`project.rs: a_folder_s_fader_applies_to_what_is_inside_it_and_a_parent_send_off_is_silent`).
- Not carried (owner): TRACK_ADD_INSTRUMENT, TRACK_DOUBLE, TRACK_ADD_ARRANGEMENT, TRACK_ADD_PART: "Studio has no fixed instruments" (REPORT, "Instruments, decided by you (2026-12-01)"); coverage.tsv marks them not carried.
- Missing:
  - The check's folder-depth property test (any tree → REAPER depths → tree is identity): the tree property exists, the depth encoding round trip does not (no writer of depths in the rewrite: the RPP writer is not built, row 14).
  - Old daw-proto track tests 23 (ext.rs folder depth 8, hierarchy_builder 5, hierarchy 3, lanes 2, `rpp_fields_follow_reapers_order`, `slots_span_all_128`) not ported by name; `instrument_tracks` 4 not carried with the instruments.
  - The track contract has 4 actions (11 tests) against the old 52-method service; set_visibility, set_tcp_height, set_num_channels have no action (TCP height is view state: `timeline`, not served, ACTION-SERVED "a window" 45).
- A test would close: a depth-list ↔ tree property test in `track` (needs the depth encoder the RPP writer will use).

<a id="row-4"></a>

### 4. `project/routing` (+ phones/IEM bus)

**State: partly**

- Evidence:
  - `features/project/routing/routing` `src/tests.rs`: add/remove/set per action with refusals (`add_send_is_refused_when_it_would_feed_back`, `…for_a_taken_id_a_missing_track_or_bad_values`), `set_channels_takes_and_lands_on_others`, `set_midi_carries_and_remaps_a_channel`, `the_graph_stays_acyclic_whatever_is_added` (ran on voyager: 17 passed).
  - Heard: `apps/studio-engine/tests/sends.rs`: `a_send_at_minus_6_db_into_a_bus_adds_exactly_that` (exact equality, post-fader), `pre_fx_pre_fader_and_post_fader_taps_take_the_track_where_they_say`, `a_bus_sums_two_sends` (1e-6), `a_muted_send_adds_nothing_and_a_panned_one_follows_the_balance_law`, `a_sent_copy_meets_the_direct_path_aligned_when_one_path_is_late` (old pdc `sends_into_a_bus_are_aligned…`) (ran on voyager: studio-engine, 11 test files together, 52 passed).
  - Solo semantics: `mixer` tests `a_soloed_bus_hears_what_feeds_it_and_only_through_itself`, `a_soloed_folder_plays_its_stems_through_their_buses`, `a_muted_send_is_not_a_route`.
  - ACTION-SERVED: routing 12 actions "document, heard or seen"; ACTION-COVERAGE: SENDS_LIST, SEND_ADD/SET/REMOVE covered.
- Missing:
  - **The phones/IEM bus**: not built. `routing/src/lib.rs:28` lists "the phones bus" under "Not here"; no PhonesBus type, no action, and it has no row in `coverage.tsv`. Old `audio_engine/routing` 4 (`phones_sum_*`, `mute_zeros_main_but_keeps_phones_sum`) not ported.
  - The check's "−6 dB pre-fader send exact to 1e-6 after the source fader moves": the −6 dB test is post-fader with the fader still; the pre-fader tap test moves the fader but asserts only that the copy differs from dry, not its level.
  - The check's "channel map 3/4 → 1/2 lands on the right channels" is not heard in a test (the contract test sets channels; `effects.rs: a_gate_keyed_by_a_send_into_its_tracks_channels_3_and_4_opens_on_the_key` goes 1/2 → 3/4).
  - Old `project_loader` `a_receive_lands_on_the_channels_it_names` not found by name.
  - The master's hardware outputs and a parent send's channel offset are "not here" (routing doc comment).
- A test would close: in `sends.rs`, a pre-fader send at −6 dB with the source fader moved to −12 dB, asserting the bus output equals dry × 0.501 to 1e-6; a send with source channels 3/4 and destination 1/2 asserting which output channels carry it.

<a id="row-5"></a>

### 5. `project/mixer` (+ fx-view)

**State: partly**

- **Since the walk** (`rw/engine-faults`, `e81f10e9`): **sidechain keys in the solo rule** (old `with_keys`, ported to `mixer`'s `solo.rs`): a track keying a passing track is Feed, so soloing a kick mic keeps the gate its trigger keys. `old_render_graph.rs: a_key_feeds_what_it_keys` moves from ignored to passing; new through the engine: `effects.rs: soloing_a_gated_track_keeps_the_key_that_opens_it`.

- Evidence:
  - `features/project/mixer/mixer` `src/tests.rs`: `the_pan_law_is_a_zero_db_balance`, `every_mode_is_exact_at_the_ends_and_the_centre`, `the_default_matrix_is_the_old_balance` (the pan law pinned: old Studio's balance law, REPORT "the sampler's pan law is right"), solo rules, `a_meter_holds_and_falls`, refusals (`volume_and_pan_are_refused_out_of_range_or_for_a_missing_track`) (ran on voyager: 35 passed).
  - Heard: ACTION-SERVED mixer 24 actions "document, heard or seen" (`project.rs: undoing_each_action_restores_the_render_from_before_it`).
  - The console mixer: `features/project/mixer/mixer-view` (8 tests, 2 ignored) and `mixer-view-model` (24: `pressing_mute_sets_the_opposite_of_what_it_shows`, `dragging_a_fader_up_its_whole_span_takes_it_to_the_top`, `a_fine_drag_moves_a_tenth_as_far`, `the_fader_taper_goes_both_ways`) (ran on voyager: mixer-view 8 passed, 2 ignored; mixer-view-model 24 passed).
  - Not carried by the owner: "the painted mixer is left for now (the console mixer is the mixer)" (REPORT, "What is not ported, and stays that way (you, 2026-12-02)"). So old `views/mixer/view` 55 tests and studio-mixer 6 are not owed; the console's own gesture tests are.
- Missing:
  - The console mixer's gestures are not checked one-for-one against App. B §1 (the inventory's "absent ones": no fine drag on strip faders, double-click reset only on racks). Note `mixer-view-model` has `a_fine_drag_moves_a_tenth_as_far`, the opposite of old Studio's strip ("`gesture::FINE` is defined and never used"): a behaviour change not recorded as a decision.
  - Old `metering` 3 and `mix_state` 2 not ported by name.
  - The FX view (fx-view) of the painted mixer: not carried with it; no other FX view counted here.
  - 2 ignored tests in `mixer-view` (TESTS.md); reasons not walked.
- A test would close: one view-model test per App. B §1 strip gesture, asserting the emitted contract action (most exist; the list needs a tick-off against App. B §1).

<a id="row-6"></a>

### 6. `project/mix-snapshots`

**State: partly**

- Evidence:
  - `features/project/mix-snapshots/mix-snapshot` (18 tests: `a_whole_snapshot_keeps_every_strip_send_and_effect_and_the_master`, `capture_change_recall_restores_exactly_what_was_kept`, `differences_name_each_thing_that_differs`) and `mix-variants` (28: `blind_shuffles_by_seed_and_hides_names_until_revealed`, `trims_bring_each_down_to_the_quietest`, `keep_puts_the_mix_before_back_silently_then_the_winner_as_a_step`, `a_kept_variant_and_the_mix_agree`) (ran on voyager: mix-snapshot 18 passed, mix-variants 28 passed).
  - `features/project/document/project`: `a_snapshot_recall_is_one_action_and_puts_the_mix_back`.
  - ACTION-SERVED: mix_snapshot 8 and mix_variants 12 actions "document"; ACTION-COVERAGE: every MIX_SNAPSHOT/RESTORE/DIFF/VARIANT* covered.
- Missing:
  - Old `switching_makes_no_undo_step_and_keeping_makes_one` is not upheld in the document: `project/src/lib.rs` applies a switch's silent changes in the same step, and `features/project/WIRING-remaining.md` says "every action is an ordinary undo step (a switch included); the store has no 'change without an undo step' yet".
  - Loudness-matched trims are only the arithmetic on given loudness; nothing in `apps/studio-engine/src` measures each variant's integrated LUFS from an offline render (old MIX_VARIANTS_MATCH); no engine test.
  - Nothing is heard: ACTION-SERVED lists both contracts as "document" only, no "heard or seen" test (a recall is mixer actions, which are heard, but no test drives a variant switch through the engine).
  - Old `mix_variants_match_tests` 1 not ported.
- A test would close: in `project-document` or `project`, a switch then undo asserting the undo goes back past the audition (once the store has a silent change); an engine test switching two variants and comparing the render to each mix.

<a id="row-7"></a>

### 7. `project/fx-chain` (+ fx-host registry)

**State: partly**

- Evidence:
  - `features/project/fx-chain/fx-chain` (13) and `effect-chains` (17: `slots_become_a_chain_of_one_layer_and_come_back_the_same`, `a_slot_whose_effect_id_isnt_one_is_refused`) (ran on voyager: fx-chain 13 passed, effect-chains 17 passed).
  - CLAP hosting against in-tree test plug-ins, none skipping: `features/engine/plugin-hosting/clap-host` (`a_saved_state_loaded_into_a_new_instance_plays_the_same`, `a_bundle_reloaded_while_its_sound_plays_takes_over_at_the_next_block_with_its_state` = old `a_rebuilt_clap_is_reloaded_under_its_instances_with_their_state`, `a_plugin_that_aborts_is_blocked_by_the_scan_and_the_scan_completes`) (ran on voyager: 37 passed); `apps/studio-engine/tests/plugins.rs` (`a_hosted_clap_effect_renders_to_what_it_computes_by_hand`, `the_graph_lines_everything_up_behind_a_hosted_plugins_latency`) (ran on voyager: studio-engine `--test sends automation recording plugins chains peaks streaming engine project media_pin served`: 52 passed).
  - `features/engine/plugin-hosting/plugin-host` (15: `only_studios_own_are_built_in`, `a_plugin_is_blocked_at_its_third_crash_and_stays_blocked`) (ran on voyager: 15 passed).
  - ACTION-SERVED: effects 46 actions "document, heard or seen" (`chains.rs: a_reverb_added_and_bypassed_as_a_chain_is_heard_and_then_not`); ACTION-COVERAGE: FX_LIST … FX_RELOAD covered.
  - Owner: "One system for all processing … `fx-chain` stays a thin slot list for now and is folded into the block system's contract later" (REPORT, "Instruments, decided by you (2026-12-01)"); the engine now plays `signal` chains (REPORT, `d69c893d1`).
- Missing:
  - The check's container test: two gain plug-ins at −6 dB each, serial = −12 dB and parallel = sum, to 1e-6. Not found (`signal-dsp/tests/core.rs: parallel_lanes_sum_in_line` uses a "late" block, not gains to 1e-6; no serial −12 dB test).
  - "Every `factory.rs` / `BuiltinClap` id resolves": no test over the old id list.
  - `plugin-processors` 27: not found by that name; `plugin-core` has 5 tests.
  - Old named tests not found: `fx.rs` 2 (`an_fx_chain_is_undone_on_the_engines_own_history`, `a_clap_s_state_chunk_is_the_plugin_s_own`), `plugin.rs` 5, `rpp_state` 5 (`real_melda_mutility_chunk_decodes_to_dawstate`), daw-proto `fx/tree` 14, `the_fx_views_commits_are_on_the_list`.
  - VST3 hosting: not built (REPORT "Waiting on you: VST3 and AU hosting").
- A test would close: a serial/parallel gain test in `apps/studio-engine/tests/chains.rs` with two `fts` gain blocks; one test that walks the old built-in id list (from `6985ad98f` `factory.rs`) and resolves each in the registry.

<a id="row-8"></a>

### 8. `project/automation`

**State: partly**

- Evidence:
  - `features/project/automation/automation` (36: shapes, `a_bezier_bends_by_its_tension`, add/set/remove with refusals, pools and automation items, `sections_are_picked_by_name_kind_or_content`) (ran on voyager: 36 passed).
  - Heard, sample-exact at every block size: `apps/studio-engine/tests/automation.rs` (`a_volume_ramp_to_minus_12_db_over_a_second_is_the_curve_sample_for_sample_at_every_block_size`, `a_step_lands_on_its_frame`, `an_item_s_volume_envelope_is_heard_sample_for_sample_at_every_block_size`); `plugins.rs: automating_a_hosted_plug_ins_gain_is_sample_accurate`; `features/engine/graph/strip-fader/tests/automation.rs` (5) (ran on voyager: studio-engine `--test sends automation recording plugins chains peaks streaming engine project media_pin served`: 52 passed).
  - No allocation: `apps/studio-engine/tests/no_allocation.rs: no_built_in_allocates_or_frees_on_the_audio_thread_while_every_parameter_moves_under_load`, `project.rs: rendering_allocates_nothing_while_another_thread_edits`.
  - ACTION-SERVED: automation 12, automation_items 9 "document" (not marked heard, though the engine tests above hear them); ACTION-COVERAGE: every AUTOMATION_* covered.
- Missing:
  - Old named tests not ported: `render/envelope` 8 (`where_events_fall_does_not_depend_on_the_block_size`, `scheduling_allocates_nothing`), `automation_tests` 6 (`a_clap_parameter_follows_its_envelope_within_a_twentieth_of_a_db_at_every_frame`, `an_offline_render_plays_automation_as_the_live_one_does`), daw-proto `play.rs` 6. Equivalents exist for most; no test that an offline render plays automation as the live one does.
  - Touch, latch, write while playing: the modes are stored (`mode_shown_armed_and_height`), nothing records a gesture into points while playing (WIRING lists "what touch/latch/write do while playing" as missing from the contracts).
  - The served table does not mark automation "heard or seen".
- A test would close: render one automated project offline and through the live (device-fake) path and compare sample for sample.

<a id="row-9"></a>

### 9. `project/markers` (+ POIs, per-track marks)

**State: partly**

- Evidence:
  - `features/project/markers/marker` (33): one test per marker/region action with refusals (`add_region_is_refused_without_length_or_for_a_taken_id`, `set_region_bounds…` refuses end < start, `remove_marker` → `NoSuchMarker`), ruler lanes, numbering; `src/points.rs` POI actions with refusals (`PointExists`, `NoSuchPoint`, `NotATime`); `src/track_marks.rs` per-track marks (10) (ran on voyager: 33 passed).
  - Survive save/reopen: `features/project/document/session-text` `a_random_project_round_trips` (its generator adds track regions, track markers and POIs, `src/tests.rs:442`), `the_rest_of_the_songs_state_is_edited_one_action_each` (track region note, POI done) (ran on voyager: 35 passed).
  - ACTION-SERVED: marker 15, track_marks 8, points_of_interest 6 "document"; ACTION-COVERAGE: SECTION_INSERT, MARKER_INSERT, POI_*, TRACK_MARK* covered.
- Missing:
  - Track-mark refusals have no test: `track_marks.rs` defines `TrackMarkExists` and `NotATime` but its tests assert no `Err` (a mark on a missing track is refused in `project`; also untested by name).
  - Save/reopen is shown through the text only; no `session-history` test reopens a saved session folder holding track marks and POIs.
  - `chart_at` 5 (engine-core) not found by name.
- A test would close: in `track_marks.rs`, add a taken id and a non-finite place and assert the two errors; in `session-history/tests`, save a project with one track region and one POI, reopen, assert equal.

<a id="row-10"></a>

### 10. `project/recording`

**State: partly**

- Evidence:
  - `features/project/recording/recording` (34): the old `recording.rs` rules ported by name: `lowest_free_takes_the_first_lane_empty_over_the_range`, `a_comp_lane_is_never_a_take_lane`, `take_files_are_numbered_past_what_is_there`; plus pre-roll, punch, loop passes, refusals (ran on voyager: 34 passed).
  - `features/project/recording/recorder` (16): `a_take_is_what_its_input_heard_from_where_recording_started_shifted_by_the_compensation`, `a_writer_running_late_loses_nothing_until_the_ring_is_full_then_counts_what_has_no_room`, `a_block_allocates_nothing_while_recording_with_every_core_busy` (ran on voyager: 16 passed).
  - Engine: `apps/studio-engine/tests/recording.rs: a_recorded_click_lines_up_with_the_click_that_was_played_to_the_sample` (1 s, one armed track, bit-equal file of 48,000 frames), `loop_recording_through_the_engine_goes_round_and_leaves_a_take_a_pass`, `the_transports_stop_ends_a_recording_with_its_takes_in` (ran on voyager: studio-engine `--test sends automation recording plugins chains peaks streaming engine project media_pin served`: 52 passed).
  - ACTION-SERVED: recording 7 "document", recorder 3 "engine".
- Missing:
  - The check's test: 2 s of a 1 kHz input on 2 armed tracks → 2 files of exactly 96,000 frames that null against the input. Today's engine test is 1 s, one track, a click.
  - Old `the_header_describes_a_mono_float_wav` not ported (the recorder writes `hound::SampleFormat::Float`, `recorder/src/lib.rs:331`, untested as a header).
  - Take rating / TAKES_RANK and RecordControl (restart, monitor toggles) not checked here.
  - "A take recorded in one window appears in the other" (plan step 7): no test.
- A test would close: the check's 2-track, 2 s, 1 kHz recording in `apps/studio-engine/tests/recording.rs`.

<a id="row-11"></a>

### 11. `project/media` (+ sample-stream)

**State: partly**

- Evidence:
  - `features/project/media/audio-files` (36; the old fts-sample tests by name: `bulk_wav_matches_hound_bit_for_bit`, `a_broadcast_wav_with_chunks_before_its_data_maps_as_it_decodes`, `an_extensible_24_bit_stereo_wav_maps_as_it_decodes`, `a_float_wav_maps_as_it_decodes`, sparse) (ran on voyager: 36 passed, 1 ignored).
  - `features/project/media/media-store` (22: flac, aiff, ogg, mp3, aac, `wav_at_24_bit_and_as_float_decodes_within_their_quantization`, `a_broadcast_wav_with_a_bext_chunk_reads_as_its_plain_twin`) (ran on voyager: 22 passed); `media` (15: the ring and the `.reapeaks` ladder) (ran on voyager: 15 passed); `peak-store` (4) (ran on voyager: 6 passed).
  - Engine: `apps/studio-engine/tests/peaks.rs: an_audio_items_media_has_its_peaks_built_and_cached` (`Media/Peaks/<name>.sessionpeaks`), `media_pin.rs` (ran on voyager: studio-engine `--test sends automation recording plugins chains peaks streaming engine project media_pin served`: 52 passed).
- Missing:
  - Peaks equal to old `.sessionpeaks` bytes for the same input: no reference file from the old engine, no test (the row's "Needs").
  - The check's three-way decode (24-bit BWF with `bext`, float WAV and 16-bit FLAC of one signal decode to identical f32 within 1/2^23): each is tested against a tone, not against each other at that bound.
  - Old `source_cache` 6, `streamed` 5 (`a_jump_decodes_its_own_chunk_first_and_evicts_what_is_behind`), `materialize` 3+1, `media_bay/resolver` 3, `song_prep` 4, `song_files` 1: not found by name (the ring tests in `media` cover some of streamed's behaviour).
  - `features/project/media/media/src/lib.rs` "Not here yet": the preload budget, the Media Bay (usage counts, replace, rename), audio accessors, serving song files to a peer.
- A test would close: in `media-store`, write one signal three ways and assert the decodes agree within 1/2^23.

<a id="row-12"></a>

### 12. `project/media-streaming`

**State: partly**

- Evidence:
  - `features/project/media/media-streaming` (7), `streaming-store` (7: `a_songs_media_gets_its_proxies_and_peaks_then_keeps_them`, `a_song_arriving_byte_by_byte_becomes_local`), `media-streaming-fake` (ran on voyager: media-streaming 7 passed, streaming-store 7 passed); sparse reads: `audio-files` `what_has_arrived_reads_and_what_has_not_would_block`, `a_view_is_the_header_then_the_file_from_a_page`.
  - Engine: `apps/studio-engine/tests/streaming.rs: the_streaming_actions_are_served` (quality, streams, multitracks, prepare: `Media/Proxies/Keys.ogg` and peaks made) (ran on voyager: studio-engine `--test sends automation recording plugins chains peaks streaming engine project media_pin served`: 52 passed). ACTION-SERVED: streaming 5 "engine".
  - SETLIST_DOWNLOAD{keep} and SETLIST_DOWNLOADING: coverage.tsv "not carried: file sync is Drive's, Studio reads the file system", on the owner's word: "setlists and songs are plain files in folders … Studio depends on no `drive-*` crate, works on any file system" (REPORT, "Setlists, songs and accounts, decided by you (2026-12-01, late)").
- Missing:
  - Reference-capped listening: old `capped_at_reference_opening_a_song_fetches_no_stem` not ported; `streaming-store` tracks `by_reference` but no test opens a capped song and asserts no stem is fetched.
  - The reference mix in prepare: `streaming-store` answers "rendering it needs the engine" (`src/lib.rs:153`); no test makes one.
  - Share links (`https://<node>/s/<code>/`) and fetching from another engine: no code found.
  - Old engine-runtime `song_stream` 9, `link` 4, `listen` 3 not found by name.
- A test would close: open a song with quality "reference" over the fake and assert only `Reference.ogg` is fetched.

<a id="row-13"></a>

### 13. `project/document` (+ ext state, checkpoints, old .session reads)

**State: partly**

- Evidence:
  - Convergence with loss: `features/project/document/project-document/tests/collaboration.rs: a_hundred_copies_converge_over_a_lossy_network` (100 copies, 600 edits, one message in five lost = 20 %, all identical at the end): the check's convergence test, present (ran on voyager: 24 passed).
  - `features/project/document/session-history` (checkpoints, backups, history restore, named steps: `a_checkpoint_outlives_a_prune_and_the_steps_before_it_do_not`, `a_backup_is_a_session_of_plain_files_that_opens_as_the_song`, `going_back_to_a_mark_is_one_new_step_that_one_undo_takes_back`, `a_long_history_opens_from_its_snapshot_and_what_came_after`) (ran on voyager: 42 passed, 1 ignored); `session-text` (ran on voyager: 35 passed); `project` (ran on voyager: 54 passed); `loro-project` (ran on voyager: 6 passed).
  - ACTION-COVERAGE: SESSION_SAVE, UNDO/REDO, CHECKPOINT, BACKUP, HISTORY*, VERSIONS, CHANGES, AGENT_STEP_* covered; ACTION-SERVED: project_file 7, project_history 5 "engine".
  - The owner's design: "A session is a folder. The CRDT history … is the source of truth … Saving writes a readable, scriptable `.session` text file" (REPORT, "The project on disk, decided by you (2026-11-30, evening)").
- Missing:
  - **No reader of any old on-disk format**: the one-file Turso `.session` (schema 1 parts), the `.session` + `.fts-session` pair, ARCHDOC, the Styx `.session/` folder, `.dawtemplate`, and `sniff`. Nothing in `features/` names them; `project/src/lib.rs:37` lists "migrating the old `.session` formats" as not here.
  - The format tests "unchanged against the new reader" (session-format `store` 11, `parts` 8, `oplog` 12, `compact` 10, ARCHDOC framing, sniff): not in the tree.
  - **The migration test** (old fixture sessions after `SESSION_SAVE`, and Unbreakable read-only, open with equal counts and digest): not written.
  - Ext state (global/project/track key-value) not here (`project/src/lib.rs:37`); song state moved to typed document state instead (WIRING-remaining.md), without an owner's decision quoted.
  - Autosave every 2 s, `Song.session.log`, the engine drift check: "not here yet".
  - Old engine-sync 11, song-file 10 (`convert`, `new`, `inspect`), session_new 19 not found by name.
- A test would close: none small; the migration test needs the old-format readers first.

<a id="row-14"></a>

### 14. `project/import` (rpp; + RPP export)

**State: partly**

- **Since the walk** (`rw/joiner`, `75893ae4`): **an RPP writer, first part**: `features/project/export/project-to-rpp`, the project as REAPER project text, each line as the import reads it back. Writes the tempo and meter, markers and regions (numbers, names, colours, lanes), every track in its folder (`ISBUS`) with its strip (`VOLPAN`, `MUTESOLO`, `IPHASE`) and parent send (`MAINSEND`), and audio items (position, length, file and offset, gain, fades, mute, snap offset, loop, colour). Lists what it can't (`NotWritten`, as the import's `NotCarried`): tempo changes, effects, envelopes, sends, the master's strip, MIDI and video items, takes, lanes and comps, groups, item rate and pitch, a folder out of order. `project_export.export_project` (MIX_EXPORT) is served: `<song> (Studio).RPP` beside the session's file, the answer listing what wasn't written. Ran on voyager: `project-to-rpp` `round_trip.rs` 3 (every session fixture in `rpp/tests/fixtures/sessions` read, written, read again is the same project with nothing listed, and written again the same text; what it can't write listed), `studio-engine` `export.rs` 1. Still missing: the rest of what the import carries, and the `template.rpp` and Unbreakable byte-identical saves (they need the writer to keep what the reader keeps raw).

- **Since the walk** (`rw/old-tests`, `7738b9e1`): the 3 `rpp` tests that read a personal `.RPL` from `~/Downloads` (and wrote into `~/Music`) run on the tree's own setlist (`tests/fixtures/setlist`) every time, in a temp folder; the real-setlist runs are `#[ignore = "needs RPP_REAL_RPL…"]` and fail, saying why, when asked without one. The fixture found an old fault, fixed: a setlist gap fell back to 4/4 instead of the project's meter (`6985ad98f` setlist_rpp.rs:122). Ran on voyager: `cargo test -p rpp` 352 passed, 0 failed, 6 ignored (was 3 failing here).

- Evidence:
  - `features/project/import/rpp` (351 in TESTS.md, 3 ignored): `tests/chunk_tree_fidelity.rs: a_real_project_survives_byte_for_byte`, `untouched_lines_keep_their_original_text`; `tests/corpus.rs: every_fixture_reads_back_the_same_after_the_typed_writer`; `tests/fixed_lanes.rs` 4; `tests/tempo_map_advanced.rs` (one ignored: the calibration TSV was never committed) (ran on voyager: 349 passed, 3 FAILED, 3 ignored with --no-fail-fast; see Missing).
  - `features/project/import/rpp-to-project` (42): RPP read into the project (`folders_nest_by_the_depth_change…`, `a_track_s_mix_and_routing_are_carried`, `effects_are_carried_as_their_id_and_raw_state_with_their_envelopes`, `fixed_lanes_and_their_comps_are_carried_with_ids_for_indices`, `the_reference_sessions_carry_everything_but_what_is_listed`) (ran on voyager: 42 passed). REPORT: plain reference set 7 of 7 null (the file read and played).
  - `features/project/export/project-export` (7): the MIX_EXPORT request, file-name rule and refusals (`it_never_writes_over_the_song`, `it_never_writes_out_of_the_songs_folder`) (ran on voyager: 7 passed).
- Missing:
  - **3 `rpp` tests fail on voyager**: `tests/combine_rpl.rs: combine_rpl_produces_valid_rpp`, `combine_rpl_with_gap` (`IoError NotFound`) and `tests/setlist_real_rpl.rs: combine_battle_sp26_rpl` (line 58). They read a hard-coded personal file, `/Users/codywright/Downloads/Battle SP26 JF Tracks.RPL`, which exists here, but its songs' files do not; elsewhere they skip and pass silently. Move the fixture into the crate (or into studio-assets with a visible skip) and make the test fail when it is missing.
  - **MIX_EXPORT writes no RPP**: ACTION-SERVED "not served: an .RPP writer" (`project_export.export_project`).
  - The patched export (`<stem>.fts-edit.rpp`, only edited lines rewritten) from the project: not built.
  - `template.rpp` (golden, 748 KB) and `unbreakable.comped.RPP` saving byte-identical: no such test; `template.rpp` is not in the rewrite's tree.
  - Old session-format `rpp_roundtrip` 15 (`an_untouched_project_exports_back_byte_for_byte`, `an_edit_rewrites_only_what_it_touched`, `importing_twice_yields_the_same_ids`…) and `session_roundtrip` 15 (`sends_drawn_in_the_document_reach_the_exported_rpp`, `an_unedited_session_still_exports_byte_for_byte_after_a_reopen`…): not ported (they need the writer). `composite_envelope` 4, old `fixed_lanes` 5 (`lanes_and_comps_survive_the_patch_path`), `project_loader` 6, `rpp_state` 5, `prepare` 7, `session_new` 19, `mix_export` 3: not found by name.
  - `prepare` CLI (`prepare <Song.RPP> [Song.kf]`): coverage shows SESSION_NEW → `project_file.new_session`; the RPP-as-is-once and folder-of-stems tests are not found.
- A test would close: none small; the RPP writer is the gap.

<a id="row-15"></a>

### 15. `project/import` (dawproject, aaf)

**State: partly**

- Evidence:
  - `features/project/import/interchange` (43 in TESTS.md), with the `b79cf3475` suites restored: `tests/dawproject_parse_fixtures.rs` (`all_dawproject_fixtures_parse`, `fixtures_round_trip_through_serializer`), `tests/dawproject_round_trip.rs` 2, `tests/integration.rs` (`all_fixtures_parse_ok` over the AAF fixtures, per-fixture checks for markers, fades, levels, timecodes), `tests/aaf_fixture_summary.rs` (ran on voyager: 43 passed). Fixtures in the crate: 20 `.dawproject`, 21 `.aaf`.
  - `features/project/import/project-conversion/tests/interchange_to_rpp.rs: every_interchange_fixture_converts_to_the_same_tracks_and_items`.
- Missing:
  - The check's 16 named tests at `6985ad98f`: `interchange/tests/dawproject_bridge.rs` 7, `dawproject_overlap.rs` 5, `composite_envelope.rs` 4: not in the tree (they bridge DAWproject ↔ `.session`, and their documented drops, `markers_not_carried`, are not asserted).
  - "Every AAF fixture parses with the track and clip counts its file declares": every fixture parses, and some are checked, but `aaf_fixture_summary.rs: dump_all_aaf_fixtures` only prints counts; no assertion of declared counts for all.
  - The row says 24 AAF fixtures; 21 are in the tree (as at `6985ad98f`); `lord-of-the-fight.aaf` lives in studio-assets.
  - No DAWproject or AAF → project path (only → RPP text; see row 17).
- A test would close: assert each AAF fixture's track and clip counts from a table (the summary already computes them).

<a id="row-16"></a>

### 16. `project/import` (ableton, protools, logic; + show split)

**State: partly**

- **Since the walk** (`rw/old-tests`, `7738b9e1`): `project-conversion`'s `ptx_to_rpp_to_ptx_via_converter` states its precondition (`#[ignore = "needs the PT Reaper Converter, a third-party macOS program…"]`, fails without it when asked) and tests one thing (the PTX read back has the RPP's tracks, by name) in a folder of its own. Open: the 10-for-5 track count seen on voyager, not looked into (a third-party program isn't run unattended).

- Evidence:
  - `features/project/import/ableton` (44, 3 ignored), with `b79cf3475^` `tests/ableton_parse_fixtures.rs` and `ableton_fixture_summary.rs` restored; two ignored as asserting a design dropped before the cut (`farmhouse_tempo_automation`, `lucid_dreaming_tempo_automation`, TESTS.md) (ran on voyager: 44 passed, 3 ignored).
  - `features/project/import/pro-tools` (61, 13 ignored), restored `parse_fixtures.rs`, `round_trip.rs`, `round_trip_full.rs`, `folder_hierarchy.rs`, `fixture_summary.rs` (ran on voyager: 61 passed, 13 ignored).
  - `features/project/import/logic` (20, 10 ignored), restored `parse_fixture.rs`, `logic_fixture_summary.rs` (ran on voyager: 20 passed, 10 ignored).
  - `project-conversion/tests`: `als_rpp_roundtrip.rs` (`als_to_rpp_to_als_lucid_dreaming`, `als_to_rpp_to_als_farmhouse`), `convert.rs` (`ptx_to_rpp`, `unsupported_output_errors`, `rpp_output_is_valid_reaper_project`), `pt_rpp_roundtrip.rs`, `pt_playlists_to_lanes.rs` (ran on voyager: 17 passed, 1 FAILED, 2 ignored with --no-fail-fast; see row 16).
- Missing:
  - **`project-conversion/tests/pt_rpp_roundtrip.rs: ptx_to_rpp_to_ptx_via_converter` fails on voyager**: the PT Reaper Converter is installed here, so it runs; "track count differs after ptx→rpp→ptx→parsed (rpp 5, ptx 10)". It skips (passes) wherever the converter is absent, so on Linux it never runs.
  - 26 ignored tests need private fixtures: 10 Logic tests need `Fire.logicx/Alternatives/000/ProjectData`; 13 Pro Tools and 2 project-conversion need `worship-session.ptx` / `choir-session.ptx` (studio-assets, `docs/imported/studio-adapters/assets.txt`); the 15 assets are not linked here. Not passing on this machine.
  - 2 Ableton tempo tests ignored for a dropped design: rewrite or remove (import's call).
  - The show split (`show-split`, SESSION_NEW from `.als`): not found in the rewrite.
  - No golden from the old binary for HeyLady.ptx and the two ALS sets importing to the same tracks, items, fades and tempo.
- A test would close: link the 15 studio-assets entries and run the 26 ignored tests.

<a id="row-17"></a>

### 17. `project/import` (conversion to a project, out of daw-reaper)

**State: partly**

- Evidence:
  - `features/project/import/project-conversion`: `daw-reaper/src/project_import.rs` moved out of the REAPER crate (its doc comment: "This was `daw-reaper/src/project_import.rs` without the part that talks to REAPER"), with tests `interchange_to_rpp.rs`, `convert.rs`, `als_rpp_roundtrip.rs`, `pt_rpp_roundtrip.rs`, `pt_playlists_to_lanes.rs` (ran on voyager: 17 passed, 1 FAILED, 2 ignored with --no-fail-fast; see row 16).
- Missing:
  - It converts ALS, PT, AAF and DAWproject to **RPP text**, not to a project: no test goes file → `rpp-to-project` → project, and nothing in `apps/` depends on `project-conversion` (so the app cannot open these files).
  - Pro Tools plug-in state conversion (`plugin_bridge::convert`) stays behind as a caller's parameter; not ported (REPORT, "Open from the merged work").
  - The ignored PT round trips need studio-assets, and `ptx_to_rpp_to_ptx_via_converter` fails here (row 16).
- A test would close: `.als` (LucidDreaming) → `project_conversion::file::convert` → `rpp_to_project` → assert track, item and tempo counts.

Tally: done 0, partly 17, not started 0, not carried 0, rebuilt new 0

## Rows 18 to 34

Rewrite at `d69c893d1` (`/Volumes/dev-drive/wt/studio-rw-editing-engine`). Every test named "ran on voyager" was run there with `direnv exec . cargo test -p <crate>` and passed.

<a id="row-18"></a>

### 18. `project/track-templates`

**State: partly**

- Evidence:
  - `features/project/track-templates/golden-template`: the whole golden template as data (`golden.styx`, 1,483 lines, generated from old Studio's `default_config()`). `src/tests.rs: its_counts_are_old_studios`, `it_writes_back_what_it_read`, `its_template_has_every_group_and_bus_routed`, `every_effect_maps_or_says_why_not` (ran on voyager: 21 passed).
  - `features/project/track-templates/track-template` rebuilds monarchy's matching and organize: `src/tests.rs: a_name_lands_at_its_deepest_match`, `organizing_again_changes_nothing`, `the_outermost_placed_track_feeds_its_bus_and_the_bus_is_made` (ran on voyager: 34 passed).
  - `apps/studio-engine/tests/prepare.rs` (ran on voyager: 3 passed).
  - REPORT.md (2026-12-01): the prepared reference set nulls 4 of 7.
  - REPORT.md (2026-12-02) lists "the full golden template" under "Wanted from the old code", so the row is carried.
- Missing:
  - None of the golden files exists or is regenerated: `template.rpp`, `vocal-fx.rpp`, `template.kf`, the 36 `.rows`, the 14 `.png` scene renders. Nothing writes RPP: ACTION-SERVED.md says "an .RPP writer: not served".
  - `multitrack_examples` is not restored. The old `dynamic-template/tests/multitrack_examples.rs` had about 75 song cases and 4 insta snapshots.
  - `b79^` `dynamic-template/tests/01…09_*.rs` and `scene_rows.rs` are not restored.
  - The old suites are not ported: monarchy 50, music-catalog 12, color-palette 13. Only `words.rs` carries monarchy's `contains_word` checks.
  - The crate README's "Not ported" items are still open: hiding tracks, `SESSION_MARK_KINDS`, the REFERENCES/REHEARSAL folders, drum colour shades, field sub-folders and prefixes, collapsing a group of one.
  - No `session.prepare` action in the dispatch (WIRING.md). Prepare is reachable only through `open --prepare`.
  - The prepared reference set nulls 4 of 7, not 7 of 7.
- A test would close: a scene test that regenerates the 36 `.rows` from the golden template and compares each byte for byte with old `fixtures/golden/scenes`.

<a id="row-19"></a>

### 19. `project/timeline`

**State: rebuilt new: partly**

- **Since the walk** (`rw/joiner`, `e031d77f`, `b5ae9b06`, `133685a6`): **gap 8 decided and served.** `TimelineAction::is_presence` splits the 18 `timeline.*` actions: 9 are a person's presence (edit cursor, time selection, loop range, select tracks, items and marks, clear selection, razor and clear razor), 9 a window's view (zoom, zoom around, scroll, scroll tracks, fold, height, lanes shown, snap, follow); `arrangement.set_item_style` and `set_page` are a window's own; none is document state. Presence: windows send it (as before), and the engine now serves it for a front end with no window (an agent, the command line), kept per author and sent to everyone as that person's presence; someone not in the session is refused. A window's own: the engine refuses with `ActionError::WindowsOwn`, and ACTION-SERVED.md counts 36 "a window's own (never leaves it)" (with workspace, dock, windows and `read.resolve_span`), the window holds `arrangement.*` (nothing draws its style or page yet). Ran on voyager: `timeline` `a_presence_action_changes_only_presence_and_a_view_action_only_the_view`; `studio-engine` `session.rs: an_agent_s_selection_and_razor_reach_the_others_and_its_zoom_is_a_window_s_own`; `studio` `together.rs: a_second_window_sees_the_others_presence_and_nothing_of_their_view`; all passed.

- Evidence:
  - The owner, REPORT.md (2026-12-02): "the arrangement view's old support code is to be rewritten, not moved ("much of that is outdated and bad")". The same day: "most of the screens and tools still in old Studio are not ported: a better version gets built instead."
  - `features/project/timeline/{timeline, timeline-view-model, timeline-view}`, all ran on voyager:
    - `timeline`: 26 passed.
    - `timeline-view-model`: 56 passed.
    - `timeline-view/tests/gestures.rs`: 21 passed, among them `a_plain_drag_from_empty_space_selects_the_items_inside`, `ctrl_drag_makes_a_razor_area_and_dragging_it_moves_whats_inside`, `a_drag_on_a_shown_lane_swipes_that_lane_into_the_comp`, `undo_after_a_move_puts_the_item_back`.
    - `timeline-view`: `render.rs` 4, `themes.rs` 1, `waveforms.rs` 4 passed.
  - `docs/showcase/interactions/README.md`: 27 of 27 gestures done, one clip each.
  - Clipboard: `features/project/transport/timeline-state/src/clipboard.rs`.
- Missing:
  - The check asks for one pure test per mouse-map row (41) and per gesture (40). There are 21 gesture tests. The README lists 128 profile bindings, "the rest are gaps": stretch-marker add, crossfade editor, jog, hand scroll, and others.
  - 18 `timeline.*` and 2 `arrangement.*` actions are "not served: a window" (ACTION-SERVED.md lines 335–352 and 650–651). Among them: set_edit_cursor, set_time_selection, select_items, set_razor, set_zoom, set_snap.
  - No test that every built-in key maps to the same action as before. Nothing tests the 3 menus or the 12 toolbar toggles.
  - The showcase scripts still have failing steps (REPORT.md: `everything` 15, `three-clients` 6):
    - no track colours
    - no chord lane
    - no file drag-in
    - the record key is bound to redo
    - clicking a track's panel doesn't select the track
  - No test that the golden template draws the same scene description. It needs row 18's goldens first.
  - These old gestures have no clip and no test: the refused-edit snap-back (160 ms), edge autoscroll, middle-drag pan, touch gestures, tempo-lane edits, kit hit flags in the lane.
- A test would close: one pure `timeline-view-model` test per remaining arrangement row of `fasttrackstudio/mouse-profile.styx`.

<a id="row-20"></a>

### 20. `project/editing-tools`

**State: partly**

- Evidence:
  - `features/project/editing-tools/*`, all ran on voyager:
    - `editing`: 56 passed.
    - `editing-engine`: `comps.rs` 3, `conformance.rs` 3, `workflow.rs` 17, `written.rs` 9.
    - `edit-plan-dsp` 26, `event-dsp` 32, `placement-dsp` 25 (5 ignored), `quantize-dsp` 58, `slicing-dsp` 9, `slip-dsp` 21 (1 ignored), `edit-classes-dsp` 8.
  - The old suites are present by test name:
    - all of drum_apply (19), trigger_from_mics (7) and edit_reads (6)
    - drum_plan, edit_revert, hit_place, hit_flags, drum_map_set and hits_midi (19 together)
    - hits (3)
    - daw-edit's 2 (`editing/src/tests.rs: a_02_request_and_answer_still_read`, `a_030_fill_and_its_report_still_read`)
    - rhythm-editing (38)
    - 66 of the 67 `b79^` `features/editing` tests
  - The 250 ms wall-clock test is ignored with a reason. `slip-dsp/src/tests.rs: a_whole_song_solves_in_linear_work` replaces it as the bound.
  - `ACTIONS.md` maps all 45 old DRUMS_* actions and the 4 EDIT_* actions to `editing` actions.
- Missing:
  - `b79^` `features/editing/src/scope.rs: the_tracks_pick_the_profile` is neither ported nor deleted with a reason.
  - 5 tests in `placement-dsp/src/placement/earlier.rs` are ignored as "superseded by daw.edit 0.3". Either the owner accepts that, or they are rewritten to the crossfaded seams.
  - `edit.stretch` is "not served: a player of items at a rate other than 1" (ACTION-SERVED.md:306). Item stretch has merged since, so either the table is stale or the action is still not wired.
  - `EditOutcome.notes` waits on the MIDI item contract and `levels` waits on a take volume envelope (WIRING.md). No test that DRUMS_LEVEL's level changes are heard.
  - The settings moved from per-machine `<config>/fts/drum-edit.json` into the document. That changes behaviour, and no one has agreed to it.
- A test would close: an engine test that `edit.stretch` on an item at a rate other than 1 is served and heard.

<a id="row-21"></a>

### 21. `project/stretch-markers`

**State: partly**

- Evidence:
  - The old `daw-proto stretch_marker/types.rs: source_position_follows_the_marker_map` is ported with the same assertions as `features/items/audio/audio-item-player/src/warp.rs: old_studio_s_marker_map_with_no_slope`.
  - `features/items/shared/item/src/tests.rs` (ran on voyager: 38 passed):
    - `stretch_markers_stay_in_order_and_follow_trims_splits_and_slips` covers add, set and remove, the StretchMarkersOutOfOrder refusal, and markers following a trim, split and slip.
    - Lines 703–706 cover NoSuchStretchMarker on set and on remove.
  - Heard: `audio-item-player/tests/play.rs: stretch_markers_with_kept_pitch_land_each_marker_where_it_says` and `stretch_markers_without_kept_pitch_play_the_warp_s_frames` (ran on voyager: 26 passed). Import: `rpp-to-project/src/tests.rs: stretch_markers_are_carried`.
  - ACTION-SERVED.md lines 75–77: `item.add_stretch_marker`, `set_stretch_marker` and `remove_stretch_marker` are "document, heard or seen".
- Missing:
  - No stretch-marker gesture in the arrangement: the mouse map's "Add stretch marker" and "Reset stretch marker rate" are uncovered (see row 19). Everything else the check asks for is met.
- A test would close: a `timeline-view` gesture test that ctrl+alt+click adds a stretch marker.

<a id="row-22"></a>

### 22. `project/groups`

**State: partly**

- Evidence:
  - `features/project/groups/group` (ran on voyager: 27 passed). Among them: `create_a_group_linking_every_family_but_the_vca`, `reversed_followers_move_the_other_way`, `buttons_and_width_gang_and_results_stay_in_range`, `a_vca_leads_level_and_pan_reach_its_followers_and_not_their_controls`, `nested_vcas_multiply`, `groups_round_trip_through_reapers_flags`, `a_grouped_edit_touches_exactly_the_members_that_follow_what_it_moves`, and the property test `no_accepted_action_ever_makes_a_vca_loop`.
  - `features/project/document/project/src/tests.rs: a_grouped_gesture_moves_the_followers_and_a_plain_one_doesnt`.
  - ACTION-SERVED.md lines 191–203: the 13 `group.*` actions are "document" only, not heard.
- Missing:
  - No test names the `AutomationMode` family. None checks that a grouped automation-mode change moves the followers.
  - No test drives `MediaEdit` by name. Only the property test reaches it, through the gang set.
  - No engine test that a VCA lead's fader or mute is heard on its followers. No VCA appears in `apps/studio-engine`, and no group action is "heard or seen".
  - `VcaPreFx` is stored and toggled, but nothing shows it acting before effects in the graph.
- A test would close: an engine render in which a VCA lead at −6 dB lowers a follower's output by 6 dB and leaves the follower's fader alone.

<a id="row-23"></a>

### 23. `project/render` (+ listen, measure, render worker)

**State: partly**

- **Since the walk** (`rw/old-tests`, `4ef6daa6`): found by the graph port: **a render or a listen plays hosted plug-ins dry** (the mixdown's copy of the song is started with no plug-in host, `apps/studio-engine/src/mixdown.rs:179`); `old_pdc.rs: an_offline_render_runs_copies_and_leaves_the_live_plugins_alone` and `old_parallel.rs: a_realtime_render_is_the_offline_render_sample_for_sample` fail on it. Also: `Engine::render_song_wav`'s job never sets its total, so the jobs board reads 0 of 0 throughout.
- **Since the walk** (`rw/engine-faults`, `909974d0`, `ab2a58c8`): **renders and listens host their own plug-in instances**: the mixdown's copy shares the live engine's host and loads each copy with the live instance's state (`Mix::plugin_states`, `Engine::load_plugin_states`), so a render hears what playback hears and the live plug-ins play on untouched. `old_pdc.rs: an_offline_render_runs_copies_and_leaves_the_live_plugins_alone` and `old_parallel.rs: a_realtime_render_is_the_offline_render_sample_for_sample` pass (were failing); new `render_copies.rs: a_render_hears_a_value_set_on_the_live_plug_in_itself_and_leaves_it_alone` (fails with the state load taken out). `render_samples` now sets its job's size: `render-engine` `tests/files.rs: rendering_samples_reports_its_progress_out_of_its_size`. Ran on voyager.

- Evidence:
  - `features/project/render/render`: 38 passed. `render-fake`: 5 passed.
  - `render-engine` `tests/files.rs` (7 passed): `stems_of_each_region_are_named_as_asked_and_sum_to_the_master`, `a_region_render_is_that_span_of_the_whole_song_render`, `a_render_stopped_part_way_leaves_no_file_and_one_left_to_run_finishes_its_job`, `a_listen_is_kept_until_the_song_changes_and_the_same_render_twice_nulls`, `a_piece_s_hits_say_each_mic_s_offset_and_its_alignment_puts_it_right`. Also `conformance.rs` 4 and 3 unit tests, among them `a_minus_23_dbfs_1_khz_sine_is_minus_23_lufs`.
  - `apps/studio-engine`: `tests/render.rs` 9 passed and 1 ignored (a speed bench); `tests/live_taps.rs` 3 passed.
  - All of the above ran on voyager.
  - ACTION-SERVED.md lines 603–617 and 673–674: `listen.*` and `jobs.*` are served by the engine.
  - ACTION-COVERAGE.md: MIX_RENDER, MIX_MEASURE, LISTEN*, SESSION_JOBS and SESSION_JOB_CANCEL are covered.
- Missing:
  - None of the 54 old `engine-listen` tests (render_worker's among them) is in the tree by name. Port at least:
    - `tracks_of_different_plugin_latency_stay_sample_aligned_at_their_folder`
    - `a_measure_after_a_change_renders_only_what_changed_and_reads_as_a_whole_render`
    - `a_cancelled_measure_stops_and_says_so`
    - `sends_reach_their_bus_at_their_level_pre_or_post_fader`
    - `mix_render_with_nothing_given_renders_the_song_beside_its_file`
    - the align tests and `every_picture_is_an_svg_resvg_reads`
  - No render worker process, so no test that a worker render equals the in-process render bit for bit. coverage.tsv marks RENDER_WORKER "not carried", but that is the table's judgement; REPORT.md has no owner sentence saying so.
  - No crash attribution to a plug-in bundle (`plugin_crashed`, `worker_timeout`). No routing of agent renders apart from the app's.
  - `listen.measure_sections` is not served (ACTION-SERVED.md:607), and neither is `analysis.analyze_block` (line 585).
  - Nothing tests that an incremental render equals a whole render.
  - No SVG or PNG plots, and no `reference` bin (the mix minus the guide → `Media/Reference.wav`).
  - MIX_RENDER of the fixture sessions as opened: 0 of 7 null (REPORT.md).
- A test would close: port `a_measure_after_a_change_renders_only_what_changed_and_reads_as_a_whole_render` against `render-engine` (whole against incremental within 1e-6).

<a id="row-24"></a>

### 24. `project/key`

**State: partly**

- Evidence:
  - `features/music/key/song-key` `src/tests.rs`, including `change_song_key_moves_every_change_and_keeps_each_mode` and `the_plan_leaves_percussion_click_guide_and_markup_alone` (ran on voyager: 13 passed).
  - `features/project/document/project/src/tests.rs: the_rest::a_change_of_key_pitches_the_pitched_tracks_items_in_the_same_step` (ran on voyager: passed).
  - ACTION-SERVED.md lines 514–516: `song_key.set_key_change`, `remove_key_change` and `change_song_key` are "document" (not heard). ACTION-COVERAGE.md lines 275 and 403: SONG_KEY and STUDIO_SET_SONG_KEY are covered.
  - The old `engine-edit/src/key_change.rs` had no tests at all.
- Missing:
  - A key change does not write the chart. `ProjectState::apply` for `SongKey::ChangeSongKey` (`features/project/document/project/src/lib.rs:752-766`) pitches items only and never calls `song_chart.set_chart`, though ACTION-COVERAGE says SONG_KEY is `change_song_key` + `item.set_pitch` + `song_chart.set_chart` as one step.
  - No test that the chart is transposed.
  - No test that a key change is heard: the served table lists it as "document" only.
  - No refusal test per action at the engine/dispatch level; the refusals are tested only inside the crate.
- A test would close: in `apps/studio-engine/tests/chart.rs`, `change_song_key` on a song with a chart: the chart text moves by the interval and a pitched item renders shifted.

<a id="row-25"></a>

### 25. `engine/graph`

**State: partly**

- **Since the walk** (`rw/old-tests`, `4ef6daa6`): the old graph suites are ported to `studio-engine` (91 tests, each under its old name): `old_render.rs` (render/mod 24: 17 pass, 1 fail, 6 ignored), `old_render_graph.rs` (graph 7, part 5, snapshot 2, schedule 1, print 1: 8 pass, 8 ignored), `old_pdc.rs` (pdc_tests 10, pdc 3: 10 pass, 1 fail, 2 ignored), `old_parallel.rs` (parallel 6: 2 pass, 1 fail, 3 ignored), `old_sleep.rs` (sleep 4, plugin_sleep 6: 10 ignored), `old_ahead.rs` (ahead 20: 20 ignored), `old_perf.rs` (perf, first_audio: 1 pass, 1 ignored); with `locate_pdc` (row 1) 99 in all. Ran on voyager: 38 pass, 3 fail, 50 ignored as not built (render-ahead, several threads, a plug-in sleeping, a fed track, first-audio timing, keys under solo, a render bypassing one effect for itself), each run once with `--ignored` and stopping at its reason. **Failing, the new engine wrong:** (1) `render_survives_poisoned_plugin_instances`: a panic while building a plug-in's node leaves the graph out of step and every later edit panics (`lib.rs:1176`); (2) `an_offline_render_runs_copies_and_leaves_the_live_plugins_alone` and `a_realtime_render_is_the_offline_render_sample_for_sample`: renders and listens play a copy of the song with no plug-in host (`mixdown.rs:179`: `crate::start` is `start_hosting(config, None)`), so every hosted plug-in renders dry there.

- **Since the walk** (`rw/old-tests`, `d8b0ec38`): `locate_pdc` (8) ported in `studio-engine` `tests/old_locate_pdc.rs`: a latency that changes while playing moves its compensating delays without a click and the tracks meet again (pass); nothing stale after a stop (pass); the declicked locates and render-ahead ignored as not built (see row 1).
- **Since the walk** (`rw/engine-faults`, `4b57b607`): **a plug-in that panics while its node is made** is `Unmade::Panicked`, put in the graph as the typed unavailable pass-through, reported, and the change goes through whole (`effects::make_caught`): `old_render.rs: render_survives_poisoned_plugin_instances` passes (its first assertion corrected: it expected the panic out of the edit; quoted in its docs). With step 1, the graph's three failing tests pass: studio-engine 243 passed, 0 failed on voyager.
- **Since the walk** (`rw/render-ahead`, `5b18cda1`, `477258a0`, `b305ed59`):
  - **A plug-in sleeps** (old `plugin_sleep.rs`): after each block a processor says what it needs (`processor::sleep::Status`: continue, continue if not quiet, a tail, sleep; CLAP's process status for a hosted one); its slot stops calling it on silent input with no events once its output is quiet under −150 dBFS and its tail plus latency are past, and wakes it on input, a note, a parameter change or its automation (`effect_slot`, `FTS_PLUGIN_SLEEP=0` off). `old_sleep.rs` 10 of 10 pass (were 10 ignored).
  - **The graph renders on several threads**: each schedule cut into depths (`graph_engine::depths_of`), each depth's processors on a pool of parked workers (`graph_with_workers`; the engine's `Config::workers`, from the machine, at most 7); every claim one compare-and-swap on a word of generation, step count and next step; no allocation or lock on the real-time side; each processor's inputs merged in link order, so the output is one thread's bit for bit. `old_parallel.rs` 2 more pass (the many-thread null at 1, 3 and 7 workers; the five-worker render against one thread), the bench takes worker counts; `old_render_graph.rs: a_track_is_one_deeper_than_the_deepest_track_feeding_it` passes; the cells test's promise is `graph-engine` `tests/workers.rs` (3 pass: bit-identical at 1, 2, 3, 7 workers, each processor once a block on one thread at a time, no allocation). A race the first pool had (a late worker claiming a step of the next depth) showed in the bench's prints and is fixed (the count in the claim word); the null test is sized to catch it.
  - **Measured on voyager (M1 Max, 8+2 cores)**: the kit bench (6 kits, 48 effect stages a leaf, blocks of 1,024, 21.3 ms) 22.6, 12.5, 10.2, 9.9 ms a block on 1, 2, 4, 8 threads, every print the same; the golden multitrack (`view_fixtures::golden`, 12 tracks, blocks of 512, 10.7 ms) 98 to 147 µs a block on every count (about 1% of the block: too light for threads to show), every print the same (`apps/studio` `tests/threads.rs`, by hand).
  - **Render-ahead, its plan and player** (`render-ahead-player`): old Studio's course foreseen across a loop, place rewound by an edit, aim, chunk sizes, and the real-time player (runs, editions and their crossfade, the old edition played while the new is late, chunks given back, no allocation). `old_ahead.rs`'s 11 unit tests are that crate's and pass (with `a_block_allocates_nothing`).
  - Old graph suites in `studio-engine` now: 61 pass, 0 fail, 26 ignored; 12 moved to the crate that does the work and pass there (`graph-engine` 1, `render-ahead-player` 11).
- **Since the walk** (`rw/render-ahead-2`, `4f0a3f81`, `8d6ae1d3`):
  - **The workers are real-time** (`realtime-thread`): on macOS the time-constraint policy for the device's block, then the default output device's IO workgroup (`kAudioDevicePropertyIOThreadOSWorkgroup`, `os_workgroup_join`); on Linux `SCHED_FIFO` 59, else `SCHED_RR`, else normal with why; on Linux a sound card's callback thread promotes itself (`SCHED_FIFO` 60) on its first block (old Studio's `realtime.rs` did Linux only). A live engine asks (`Config::realtime_workers`; offline not). The audio health says it: `workers`, `worker_priority` ("time-constraint ×7", "normal (why) ×3"), `audio_priority`, `worker_waits` (blocks the real-time thread waited for a worker) and `worker_wait_max_ms`. Tests: `realtime-thread` 3 (a thread joins the device's workgroup on voyager), `graph-engine` `tests/workers.rs` 2 more, `engine-readings` 1, `studio-engine` `readings.rs` 1.
  - **Kit bench with priority on** (voyager, M1 Max; 6 kits, 48 stages a leaf, blocks of 1,024 = 21.3 ms; every print the same): 1/2/4/8 threads 22.3, 11.8, 7.9, 6.1 ms a block, the real-time thread's longest wait for a worker 1.6 to 3.2 ms; at normal priority 22.3, 12.0, 9.6, 9.9 ms, longest wait 28 to 78 ms (whole blocks: dropouts on a live machine).
  - **Render-ahead's parts** (`render-ahead-player`): old `part.rs`' `Feed` whole (master, each live track's bus and sidechain lane, peaks by the 64-frame grain; no allocation in a window), the live set (`live_set`, `live_print`, `Side`), and the thread that renders ahead (`AheadThread` over the engine's `Ahead`; editions on an edit; fill, aim, frames and load counted); `Player::ready` for an engine playing as fast as it can. `old_render_graph.rs` 5 more pass (15 of 15).
  - Old graph suites in `studio-engine` now: 66 pass, 0 fail, 21 ignored; 12 pass in their crates.

- Evidence:
  - `features/engine/graph/graph`: 12 passed.
  - `graph-engine`: 9 unit, `conformance.rs` 6, `controller.rs` 10, and `latency_change.rs: two_paths_stay_aligned_when_a_lookahead_changes_while_playing`.
  - `project-graph`: 38 passed, e.g. `a_folder_hears_its_tracks_and_the_master_hears_the_folder`.
  - `live-tap`: 6 passed.
  - `apps/studio-engine`:
    - `tests/graph/main.rs`: 16 passed, 1 ignored (overhead, a speed). Among them: `the_graph_never_allocates_or_frees_while_it_is_being_rebuilt`, `an_impulse_through_two_paths_of_different_latency_arrives_once_to_the_sample`, `every_toy_processor_s_measured_latency_is_its_declared_latency`.
    - `tests/no_allocation.rs`: 1 passed.
    - `tests/hosted_latency.rs: a_hosted_plug_ins_new_latency_is_compensated_while_it_plays`: passed.
  - All of the above ran on voyager.
- Missing:
  - None of the old engine tests is ported, and all must run with the allocator counting:
    - `render/mod` 24, `ahead` 20, `pdc_tests` 10, `locate_pdc_tests` 8
    - `graph` 7, `part` 5
    - `parallel_tests` 4 + `parallel` 2
    - `sleep_tests` 4, `plugin_sleep` 6
    - `snapshot` 2, `schedule` 1, `print` 1, `perf` 1, `first_audio` 1
    - `rg` finds none of the named ones, e.g. `soloing_folder_keeps_children_audible`, `render_survives_poisoned_plugin_instances`, `ahead_and_live_together_are_the_whole_song`.
  - Render-ahead in the engine is not built: nothing implements `Ahead` over a copy of the song, the live graph isn't split to take the player's window, and `audio_health`'s `ahead_*` stay 0. Ignored for it: `old_ahead.rs` 9 (the song played ahead), `old_locate_pdc.rs` 1.
  - No EBU Tech 3341 loudness test (`rg 3341` finds nothing).
  - No `render_bench` on drum-kit at 128 frames with p99 ≤ old × 1.1.
  - Reference sets (REPORT.md): plain 7/7, prepared 4/7, as opened 0/7.
- A test would close: port `pdc_tests.rs: a_plugin_is_told_the_song_time_of_the_audio_it_is_handed` against a `test-plugins` CLAP.

<a id="row-26"></a>

### 26. `engine/devices` (+ settings view, MIDI monitor)

**State: partly**

- **Since the walk** (`rw/two-processes`, `0489f8ca`): **a null device that plays in real time**: `features/engine/devices/null-device`, the engine's `Output::Null` (`studio --null`). A clock thread of its own calls the engine block after block as time passes, and keeps the frames played and the loudest sample handed to it (`Engine::device_heard`); allocates nothing once open; a block woken more than a block late counts as an xrun. Ran on voyager: `null-device` the audio-device conformance suite (1) and `what_it_is_handed_is_heard_and_its_clock_follows_time` (a tenth of a second of frames takes a tenth of a second), 2 passed. Still missing from the check: the 2 s run asserting no xruns, and the old `only_the_name_null_chooses_it` (the choice is a flag and `Output::Null`, not a device name).
- **Since** (`rw/joiner`, `e0f5a26e`): **the 2 s run with no dropout**: `null-device` `it_asks_for_blocks_at_real_time_not_as_fast_as_it_can` (old `null_output.rs`'s name: two seconds of 256-frame blocks take between 1.99 and 2.5 s, no xrun) and `studio-engine` `device.rs: the_engine_plays_two_seconds_to_the_null_device_with_no_dropout` (the whole engine, no xrun, the playhead at 1.9 s or more). Ran on voyager, passed. Still missing: `only_the_name_null_chooses_it`.

- Evidence (all ran on voyager and passed):
  - `features/engine/devices/midi-device` `src/tests.rs`: 12, including `a_selector_matches_names_as_the_old_backends_did` and the hot-plug test `a_port_appears_and_disappears_and_its_settings_wait_for_it`.
  - `midi-ports`: 22 unit, `conformance.rs` 9, `ports.rs` 6 (among them `a_note_in_reaches_the_audio_thread_at_the_frame_the_rule_gives` and `on_alsa_an_id_is_client_and_port_name`).
  - `offline-device`: 3, plus conformance 1.
  - `device-settings-file` `tests/file.rs`: 9.
  - `apps/studio-engine`: `tests/device.rs` 3; `tests/midi_in.rs` 2.
  - ACTION-SERVED.md lines 441–446 (`midi_device.*`) and 676 (`audio_output.choose_output`) are served by the engine.
- Missing:
  - No test that the null device runs at real time for 2 s with no xruns. `offline-device` renders as fast as it can, and `sound-card` conformance is ignored ("opens the real sound card"). The old `null_output.rs: it_asks_for_blocks_at_real_time_not_as_fast_as_it_can` and `only_the_name_null_chooses_it` are not ported.
  - No property test that a MIDI event encodes and decodes unchanged (no proptest in `foundation/midi` or `midi-ports`).
  - No selector test against names exactly as `pw-link` prints them; only an ALSA id test.
  - The old `routing` 4 device tests are not ported.
  - The built-in-mic refusal (`FTS_ALLOW_BUILTIN_MIC`) is not found, and neither is the PipeWire tuning (`force_quantum`/`force_rate`, `pw-link` auto-link).
  - No audio settings view (old audio-settings had 5 tests) and no MIDI monitor view.
  - The manual smoke test per backend (Linux, macOS, iOS) has not been run or recorded.
- A test would close: a proptest in `midi-ports` that any MIDI event round-trips through bytes unchanged.

<a id="row-27"></a>

### 27. `engine/plugin-hosting` (+ plugin-shell, VST3, FTS CLAP extensions)

**State: partly**

- Evidence (all ran on voyager and passed):
  - `features/engine/plugin-hosting/clap-extensions`: 7 unit, `roundtrip.rs` 4, `timeline_roundtrip.rs` 3, `automation_roundtrip.rs` 2. That makes 16, the old clap-ext 16 in the same file split.
  - `clap-host`: `tests/host.rs` 33 and `tests/restart.rs` 3, all on in-test CLAPs from `test-plugins`, none skipped. Among them: `an_impulse_comes_out_exactly_its_declared_latency_late_with_its_tail`, `a_saved_state_loaded_into_a_new_instance_plays_the_same`, `a_block_allocates_nothing_while_another_thread_sends_values`, `a_plugin_that_aborts_is_blocked_by_the_scan_and_the_scan_completes`.
  - `plugin-host`: 15.
  - `apps/studio-engine` `tests/plugins.rs`: 7, e.g. `a_hosted_clap_effect_renders_to_what_it_computes_by_hand` and `automating_a_hosted_plug_ins_gain_is_sample_accurate`.
  - ACTION-COVERAGE.md line 102: FX_RELOAD is covered.
- Missing:
  - The host does not serve the FTS CLAP extensions. No crate depends on `clap-extensions`, and `clap-host/src/handlers.rs` declares only `clack_extensions`. A plug-in asking for `com.fasttrackstudio.host-actions/1`, `host-automation/1` or `host-timeline/1` gets nothing.
  - No test pins the extension id strings (`clap-extensions/src/sys.rs:13-16,163,175`).
  - VST3 hosting is not built. It waits on the owner (REPORT.md: "VST3 and AU hosting: which VST3 binding to use").
  - No `bundler.toml` and no plug-in shells, so nothing tests "every bundle loads, ids = `bundler.toml`, state round-trip bit-identical". The id choice is still table 4.
  - No test that the built-in FTS processors register as CLAPs (`register_builtin_clap`).
  - `fx_render` is not kept as a manual reference tool.
- A test would close: in `clap-extensions`, a test that each `FTS_EXT_*` constant equals the old string byte for byte.

<a id="row-28"></a>

### 28. `engine/set-playback`

**State: partly**

- Evidence:
  - `features/engine/set-playback/set-playback` `src/tests.rs` (ran on voyager: 13 passed), including `the_next_song_starts_on_the_frame_the_first_ends_not_when_its_noticed`, `the_hand_over_falls_on_its_sample_inside_a_block`, `a_stop_before_the_moment_calls_the_hand_over_off`.
  - `set-playback-fake` conformance (ran on voyager: 3 passed).
  - `apps/studio-engine` `tests/setlist.rs` (ran on voyager: 3 passed), including `a_setlist_plays_song_1_into_song_2_on_the_sample_then_goes_to_song_3`.
  - ACTION-SERVED.md lines 451–454: `set_playback.*` served by the engine.
  - ACTION-COVERAGE.md line 207: SESSION_LIVE covered.
- Missing:
  - The old `set_audio/tests.rs` 4 are not ported: `two_playing_songs_sound_as_their_sum`, `a_handoff_starts_the_next_song_on_its_frame` (its behaviour is covered by the new tests), `removing_a_voice_silences_it_and_frees_its_transport`, `a_stopped_voice_only_opens_its_block`.
  - Nothing shows two songs sounding at once on one output.
  - No test of the 0.5 s LEAD roll-on (`schedule_handoff`).
  - The setlist hand-over is still table 4. REPORT.md decision 9 is only a default.
- A test would close: port `two_playing_songs_sound_as_their_sum` onto the new set player.

<a id="row-29"></a>

### 29. `items/shared`

**State: partly**

- Evidence:
  - `features/items/shared/item` `src/tests.rs` exercises all 33 `item.*` actions (ran on voyager: 38 passed). The tests include `each_action_changes_its_field`, `each_new_action_sets_its_field`, `each_refusal_says_why`, `the_new_actions_refuse_what_they_cant_hold`, `split_is_refused_outside_the_item_inside_a_fade_or_onto_a_taken_id`, and `a_locked_item_cant_be_moved_reshaped_or_retimed_…`.
  - The split null: `features/items/audio/audio-item-player/tests/play.rs: a_split_item_plays_exactly_what_it_played_whole` (ran on voyager: 26 passed). It takes a 4 s item with 0.5 s and 0.75 s fades, splits it 1.5 s in, and the render is sample-equal to the whole item.
  - The old `lanes` 2: `features/project/import/rpp/src/facade.rs: comps_are_the_lanes_areas_point_at_plus_the_comping_lanes` and `a_fresh_comp_with_no_areas_is_still_listed_by_its_number` (ran on voyager: 2 passed).
  - ACTION-SERVED.md: all 33 `item.*` are "document, heard or seen".
- Missing:
  - The old `standalone/src/item_ops.rs: a_list_of_ops_is_applied_in_order_under_one_lock` has no port, and nothing tests a batch of item edits as one step.
  - The old `daw-view/src/arrange_actions.rs: every_arrangement_edit_comes_back_as_it_went` and `a_gesture_survives_its_trip_as_json` have no new equivalent. That code is "rewritten, not moved" (REPORT, 2026-12-02), so the new code owes the equivalent tests.
  - The split null runs on the item player directly, not through `studio-engine`'s `Engine::run` and the graph.
- A test would close: in `apps/studio-engine/tests/project.rs`, `item.split_item` on a 4 s faded item at 1.5 s, with the render identical before and after.

<a id="row-30"></a>

### 30. `items/audio`

**State: partly**

- Evidence:
  - `features/items/audio/audio-item-player` (ran on voyager, all passed: lib 7, conformance 3, no_alloc 2, play 26, streaming 10). Among them: `offset_gain_and_fades_land_on_the_frames_worked_out_by_hand`, `a_looped_item_starts_its_media_again_where_it_runs_out`, `the_vocoder_adds_no_latency_a_burst_is_where_it_was`.
  - The old `a_drawn_out_tail_keeps_its_pitch` is at `features/dsp/stretch/stretch-dsp/src/map.rs:330`.
  - `audio-item` (ran on voyager: 11 passed).
  - ACTION-SERVED.md: `audio_item.*` are "document, heard or seen".
  - R1: REPORT.md says the plain set nulls 7 of 7 (run by the orchestrator on Linux, not here).
- Missing:
  - No declick on jumps. `audio-item-player/src/lib.rs:57` says "Not yet: declicking when the playhead jumps into an item."
  - The old declick 3 are not ported: `playing_on_and_a_loop_wrap_are_not_jumps`, `a_jump_with_little_latency_plays_the_old_place_on_to_fade_it`, `a_jump_with_latency_enough_fades_where_it_is_heard`.
  - Two old stretch_render tests are not ported: `a_tail_drawn_out_to_a_quarter_does_not_buzz` and `a_take_played_at_speed_is_not_rendered`.
  - R1 as table 3 defines it (≤ −120 dBFS, LUFS within 0.01 LU) was not run here.
- A test would close: the three declick tests, once declick is built.

<a id="row-31"></a>

### 31. `items/midi` (+ midi-editor)

**State: partly** (by the owner's word, the editor part is rebuilt new)

- Evidence:
  - The owner, REPORT.md (2026-12-02): "the MIDI editor is to be made new and better". So the editor's 1,041 old tests are not owed.
  - `features/items/midi/midi-item` (ran on voyager: 43 passed), including `quantize_pulls_towards_the_grid_by_its_strength` and `transposing_there_and_back`.
  - `midi-item-player` (ran on voyager: conformance 3, no_alloc 1, play 11), including `play.rs: a_note_at_one_second_lands_on_frame_48000_in_any_block_size`.
  - ACTION-SERVED.md: all 36 `midi_item.*` are "document, heard or seen", by `instruments.rs: an_edit_to_a_note_is_heard_from_the_next_block`.
  - The new editor: `docs/showcase/interactions/midi-editor/README.md` says 34 of 34 gestures done. `midi-editor-view-model` (ran on voyager: 7 passed).
- Missing:
  - No SMF (`.mid`) reader or writer for MIDI items, so the byte-identical round trip of the 4 keyflow `.mid` files has no code and no test.
  - The old host-timeline claim is not ported: `timeline.rs` 4, e.g. `a_claimed_track_delivers_no_item_midi_to_its_chain`.
  - In the editor, Delete with a note selected deletes the whole item (REPORT.md). No test pins the fix.
  - Nobody has checked the 34 gesture clips one by one against App. A §1.4.
- A test would close: read and write back the 4 `keyflow-lang/tests/fixtures/*.mid` byte-equal, once a codec exists. Then a test that Delete in the editor removes only the selected notes.

<a id="row-32"></a>

### 32. `items/chord-charts`

**State: partly**

- Evidence:
  - The owner, REPORT.md (2026-12-01): "Chord charts, the guide and the click are not item kinds: they are MIDI, with chart-specific information stored in the session as data."
  - `features/music/chord-charts/chart-apply` `tests/apply.rs` (ran on voyager: 20 passed, 1 ignored "needs the owner's setlists"). Its `the_chart_replaces_the_song_s_sections_and_tempo_and_leaves_the_rest` and `a_meter_change_lands_on_its_bar_after_the_opening_meter` show CHART_APPLY rebuilding tempo, meters and sections.
  - Also ran on voyager: `song-chart` 5, `chart-midi` 8, `chart-reader` 9.
  - `apps/studio-engine/tests/chart.rs` (ran on voyager: 9 passed), including `a_written_chart_is_shown_and_followed_where_the_transport_is`.
  - ACTION-COVERAGE.md: CHART_APPLY, SESSION_CHART and SESSION_CHART_AT are covered.
- Missing:
  - The old `keyflow-session` 40 are not in the tree and have no named equivalents. Among them: `two_people_editing_one_chord_both_land`, `a_peers_edit_tells_the_view_and_its_own_does_not`, `a_bar_inserted_keeps_every_items_identity`, `a_chart_session_architect_wrote_still_opens`, `the_import_is_one_named_undo_step`.
  - ACTION-SERVED.md marks `song_chart.*` "document" only, not "heard or seen", although chart.rs exists.
- A test would close: two clients edit one chord of the chart over the session, and both edits land.

<a id="row-33"></a>

### 33. `items/guide`

**State: partly**

- Evidence:
  - The owner, REPORT.md (2026-12-01): "Chord charts, the guide and the click are not item kinds: they are MIDI".
  - The old midi guide 45 are in `features/music/keyflow/keyflow-lang/src/midi/guide/*` (ran on voyager, `cargo test -p keyflow-lang --lib midi::guide`: 45 passed).
  - The proto guide 4 are replaced by `features/items/midi/midi-conventions`, e.g. `every_cue_has_its_old_note_and_name` (ran on voyager: 6 passed).
  - `features/items/midi/guide` (ran on voyager: lib 10, `frames.rs` 6, `guide.rs` 9), including `by_default_every_click_accent_count_and_cue_is_on_its_own_frame` and `the_same_song_gives_the_same_guide`.
  - Also ran on voyager: `guide-instrument` 10, `click-instrument` 6.
  - Without a chart: `apps/studio-engine/tests/guide.rs` (ran on voyager: 6 passed), including `the_click_lands_on_the_frames_worked_out_by_hand_through_a_tempo_and_meter_change` and `the_cues_are_a_bar_before_each_section_and_the_ending_two_before_the_end`.
  - With a chart: `chart.rs: the_chart_beside_a_song_lays_its_sections_and_the_guide_covers_them`.
- Missing:
  - No spoken cues: no TTS (chatterbox/cbx over ONNX) and no WAV cache keyed by SHA-256.
  - No test that a seek mid-bar gives no stray click.
  - The engine guide test does not vary the block size (64, 256, 1,024).
- A test would close: render the guide through the engine at blocks of 64, 256 and 1,024, and assert the same click frames each time.

<a id="row-34"></a>

### 34. `items/lighting-cues`

**State: partly**

- Evidence:
  - The owner, REPORT.md (2026-12-02): "I don't want to have to bake the entire lighting performance; it should be in real time." And (2026-12-01): "Lighting is an item kind, in the manner of myDMX 5's timeline".
  - `features/items/lighting-cues/lighting-item` (ran on voyager: 16 passed), including `a_cue_list_becomes_a_lane_of_cue_clips` and `a_tempo_change_moves_every_clip_with_the_music`.
  - `lighting-item-player` (ran on voyager: conformance 3, no_alloc 1, play 2, tracks 1).
  - `features/lighting/shows/show-player/src/tests.rs: every_dmx_frame_is_made_once_and_one_holds_the_downbeat` (ran on voyager: 4 passed). It covers bar 9 at 120 bpm = frame 768,000, at 30, 40 and 44 Hz, with blocks of 64, 256 and 1,024.
  - `features/lighting/shows/show-engine/tests` (ran on voyager, all passed):
    - downbeat 3, e.g. `a_cue_fires_on_the_frame_of_its_downbeat_at_120_bpm`
    - play 4, e.g. `the_live_show_plays_the_old_runtimes_frames_exactly`
    - hand 3, edit 1, no_alloc 1, cost 2, conformance 3
  - `apps/studio-engine/tests/lighting.rs` (ran on voyager: 2 passed): `a_lighting_item_reaches_the_lighting_outlet_as_its_contributions_predict` and `the_lighting_reaches_the_dmx_output_a_universe_is_patched_to`.
- Missing:
  - `apps/studio-engine` does not depend on `show-engine`, so no served action steps a cue list by hand (GO) through the engine.
  - ACTION-SERVED.md marks `lighting_item.*` and `show.*` "document" only, not "heard or seen".
  - The check is not tested at the engine's level. The engine's `lighting.rs` does not put a cue at bar 9 or vary the block size or the DMX rate.
  - The old `ignition-session` 6 have no equivalents, e.g. `ignition_and_keyflow_keep_their_own_data_in_one_session` and `the_songs_bar_one_goes_into_the_session_and_comes_back_as_a_bar`.
  - The old `studio_clock` 7 (the cross-process follower) are not ported. The live design makes them moot, but no owner sentence marks them not carried.
- A test would close: in `apps/studio-engine/tests/lighting.rs`, a lighting item with a clip at bar 9 at 120 bpm, run at blocks of 64, 256 and 1,024 and at 30, 40 and 44 Hz. The first DMX frame spanning 768,000 carries the cue, and the frame before does not.

Tally: done 0, partly 16, not started 0, not carried 0, rebuilt new 1

## Rows 35 to 53 (dsp/shared through apps/fx-plugins)

Walked on voyager (macOS, aarch64), 2026-12-01, rewrite at `d69c893d1` (`/Volumes/dev-drive/wt/studio-rw-editing-engine`).
Every "ran on voyager" count below comes from `direnv exec . cargo test -p <crates> --no-fail-fast` in that tree. The `-view` crates' tests only build with a non-default feature (`[[test]] required-features`), so they were run as
`cargo test -p <x>-view --features <x>-native` (`mic-ui` for mic, `reverb-native,reverb-ui` for reverb). **A plain `cargo test`, `just ci` or `TESTS.md` never runs them.** TESTS.md lists every `-view` at 0 tests, which is why.

Old test names were compared with `git grep -A3 '#[test]' b79cf3475^ -- features/dsp/<family>` against every `#[test]` name under the rewrite's `features/dsp`.

**The five checks of dsp.md §3, across every effect family:**
- (a) b79^ golden restored: **met** for eq, dynamics (comp), delay, reverb, saturation. No family has a golden that fails on this Mac. Families with no old golden (modulation, pitch, mic, trigger, level) still have none recorded.
- (b) processor test (no allocation after prepare, latency by impulse): **met** by every `-engine` crate's `tests/play.rs` (`processing_allocates_nothing_while_another_thread_changes_…`, `its_declared_latency_is_what_an_impulse_measures…`). There is **no engine** for vocal-leveling or tune, and none for the pitch shifters outside PSOLA, WSOLA, granular and spectral.
- (c) params round trip: **all 27 old `param_round_trip` tests are carried** (eq 6, delay 6, reverb 7, saturation 6, comp 1, mic 1) and pass. Modulation, trigger, pitch, unison, transient, limiter and gate have no parse-what-it-prints test.
- (d) plug-in bundle loads in a CLAP host, nulls against the engine to 1e-6, and has today's ids: **not met for any family.** There is no `apps/fx-plugins`, no `bundler.toml`, and no CLAP export of any FTS effect (`rg 'export_clap|clap_entry|nice_plug'` finds only parameter tests). `clap:com.fasttrackstudio.eq` appears only as a test string in `plugin-host` and `mixer-view-model`.
- (e) faces: **not met.** `features/ui/kit/plugin-faces` was moved but has 0 tests. None of the 15 b79^ `features/ui/plugin-faces/tests/*.rs` files was restored (71 tests: lint, binding, namespacing, `a_second_regeneration_is_byte_identical`, no brand name). Only reverb has face tests (`reverb-view/tests/faces.rs`, 3). drum-trigger-view uses no face at all.

---

<a id="row-35"></a>

### 35. `dsp/shared` (+ stack, test support)

**State: partly**

- Evidence:
  - `features/dsp/shared/dsp-core`: 152 inline, `tests/loudness.rs` 19 and `tests/oversampling.rs` 12 (ran on voyager: 183 passed). Every one of 6985's 184 dsp-core test names is present.
  - The golden harness and counting allocator are in `dsp-core/src/golden/{golden,alloc}.rs` (`install_counting_allocator!`, `measure_alloc`).
  - `features/dsp/shared/effect-stack`: ran on voyager, 14 passed. These include 6985's 4 `stack/pool` tests (`single_stage_is_the_stage`, `order_swaps_a_lane_serial_chain`, `pan_places_each_lane_mono_on_one_side`, `dry_once_counts_the_dry_once`) and 10 of b79^'s 15 stack tests.
  - The null helper `align_by_latency` is in `analysis-dsp/src/null.rs` (`latency_alignment_restores_a_null`).
- Missing:
  - Port 5 of b79^ `features/dsp/stack/src/{lib,pool}.rs`'s tests: `an_empty_pool_is_a_wire`, `lane_gain_mute_and_solo`, `removing_a_stage_from_the_topology_does_not_leak_state`, `serial_within_a_lane_parallel_across_lanes`, `slot_zero_alone_is_the_plain_plugin`.
  - No test that `stack::verify` gain compensation holds for 1, 2 and 8 lanes. `coherent_parallel_lanes_are_as_loud_as_one` and `power_sum_normalizes_by_sqrt_n` are near it but don't sweep the lane counts.
- A test would close: a gain-compensation test for 1/2/8 lanes in `effect-stack/src/verify.rs`.

<a id="row-36"></a>

### 36. `dsp/eq`

**State: partly**

- **Since the walk** (`rw/old-tests`, `7f0cfb4e`): the effects' `-view` parameter tests (behind `required-features`) run in `just test-gated`, in `just ci`, and in TESTS.md (`scripts/tests-md.py` reads every gated target from the manifests). Ran on voyager: eq-view 8 passed. Rows 37-45 the same (dynamics-view 4, delay-view 7, reverb-view 11, saturation-view 7, modulation-view 1, mic-modeling-view 2, drum-trigger-view 1).

- Evidence (ran on voyager: eq + eq-dsp + eq-engine 314 passed, 5 ignored; eq-view with `eq-native` 8 passed, 1 ignored):
  - (a) `eq-dsp/tests/golden.rs`, 13 passed, reading 37 goldens. The named tests are all there and pass: `a_bypassed_band_is_bit_transparent`, `block_size_does_not_change_the_output`, `unstable_designs_retain_the_previous_stable_cascade`, `excessive_host_slopes_saturate_at_brickwall`, `unsupported_bandpass_variant_is_rejected`.
  - The 43 restored non-golden tests are in `tests/{api 14, bandpass 2, engine 16, model 8, overheads_preset 2, shelf_probe 1}`.
  - 5 inherited ignored design tests, explained and measured in `tests/old_studio_tolerances.rs` (5 passed).
  - (b) `eq-engine/tests/play.rs`: `processing_allocates_nothing_while_another_thread_changes_its_parameters_and_model`, `its_declared_latency_is_what_an_impulse_measures`, `a_spectral_band_from_the_start_declares_its_stft_and_the_impulse_lands_there`. Also `eq-engine/tests/golden.rs`, 5 goldens through the engine.
  - (c) `eq-view/tests/param_round_trip.rs`, 6 passed, including `stage_one_keeps_the_pre_stack_persist_keys`.
- Missing:
  - (d) no FTS EQ bundle, no CLAP-host load test, no null of bundle against engine, no id check against `bundler.toml`.
  - (e) no EQ face tests. Port the eq part of b79^ `plugin-faces/tests/comp_vca_eq.rs`, and add a test that the face's control set equals the `eq` contract.
  - `proq_presets` (9 b79^ tests, `#![cfg(feature = "native")]`) not ported.
  - The GUI and screenshot suites have not been rewritten as face-state tests (`gui_editor` 63, `gui_headless`, `gui_smoke`, `scene_snapshot` 7, `screenshots`).
  - The golden runs here were within tolerance; bit-exactness (`GOLDEN_EXACT=1`) was not run.

<a id="row-37"></a>

### 37. `dsp/dynamics`

**State: partly**

- **Since the walk** (`rw/old-tests`): parameter tests now in the default gate (`just test-gated`): dynamics-view 4 passed on voyager.

- Evidence (ran on voyager: comp, dynamics-dsp, comp-engine, gate, gate-engine, limiter and limiter-engine together, 150 passed; dynamics-view with `comp-native` 4 passed):
  - (a) `dynamics-dsp/tests/golden.rs`, 9 passed (16 goldens).
  - The 12 restored tests: `gain_law` 2, `capture_release` 1 (`captured_release_including_makeup_and_residual_compression` against `la2a_release.csv`) and `model` 9. The gate's 10 engine tests are in `tests/gate_engine.rs` (10 passed).
  - Limiter ceiling: `dynamics-dsp/src/limiter.rs: no_sample_exceeds_the_ceiling_at_any_character`.
  - Gate keying: `gate-engine/tests/play.rs: keyed_by_the_sidechain_it_opens_on_the_key_and_stays_shut_without_one`.
  - Lookahead declared as latency: `gate-engine: its_declared_latency_is_what_an_impulse_measures_in_every_mode` and `comp-engine: its_declared_latency_is_what_an_impulse_measures`.
  - (b) every engine's `play.rs` has the no-allocation test.
  - (c) `dynamics-view/tests/param_round_trip.rs`, 1 (the old count).
- Missing:
  - (d) no Comp, Gate or Limiter bundle, and no load, null or id test.
  - (e) no comp face tests. Port b79^ `plugin-faces/tests/{comp_fet 5, comp_tube 6, comp_vca_eq 4, comp_lane 2}`.
  - b79^ `tempo_sync` (8), `gui_editor` (30), `ui_limiter_gui_editor` (7) and `screenshots` (12) are not ported or rewritten as face-state tests.
  - The limiter-ceiling test is not the one dsp.md asks for: that wants a full-scale sweep measured after a 4× true-peak estimate. Check `no_sample_exceeds_the_ceiling_at_any_character` against that, or add it.

<a id="row-38"></a>

### 38. `dsp/delay`

**State: partly**

- **Since the walk** (`rw/old-tests`): parameter tests now in the default gate (`just test-gated`): delay-view 7 passed on voyager.

- Evidence (ran on voyager: delay + delay-dsp + delay-engine 199 passed; delay-view with `delay-native` 7 passed):
  - (a) `delay-dsp/tests/golden.rs`, 11 passed (50 goldens), including `block_size_does_not_change_the_output`, `reset_must_precede_update` and `no_style_blows_up_at_maximum_feedback`. The 1 restored `shifter_quality` passes.
  - (b) `delay-engine/tests/play.rs` covers no allocation and latency by impulse. `tests/tempo.rs` (4) covers synced time at 120/60 bpm and a mid-block tempo change.
  - (c) `delay-view/tests/param_round_trip.rs`, 6 passed (`stage_one_keeps_its_persist_keys`).
- Missing:
  - (d) no Delay bundle or test.
  - (e) no delay face tests. Port the delay part of b79^ `plugin-faces/tests/delay_saturate.rs`.
  - Named in the check but absent: `families_differ` (b79^, 1, a viz test), `tempo_sync` (7, plugin params) and `time_field`. The engine's `tempo.rs` covers the behaviour, not those tests.

<a id="row-39"></a>

### 39. `dsp/reverb`

**State: partly**

- **Since the walk** (`rw/old-tests`, `cada69bf`, `ecb3fa38`): `in_place.rs` no longer fails on macOS: the cause is libm (macOS against glibc, last bit, carried by the feedback network), not a fault; the old code's hashes are checked on x86_64 Linux, and each of the 91 renders is compared everywhere with a golden reference within 1e-6 of peak (recorded on voyager; a Linux run checks those references against the old code's renders). `ir_samples.rs` (2) no longer passes doing nothing: `#[ignore = "needs a folder of IR WAVs (FTS_IR_SAMPLES…)"]`, the IR set named in the new `assets.txt` (its source, the old reverb repository's `fetch_irs.sh`, found nowhere). reverb-view's tests in `just test-gated`: 11 passed on voyager.

- Evidence (ran on voyager: reverb + reverb-dsp + reverb-engine 216 passed, **1 failed**, 1 ignored; reverb-view with `reverb-native,reverb-ui` 11 passed):
  - (a) `reverb-dsp/tests/golden.rs`, 8 passed (55 orphan goldens plus the 3 live halls, `no_algorithm_runs_away_at_maximum_decay`).
  - Restored: `pattern_lanes` 3 passed. Its fix is done (`trigger.division`, not `sync_index`).
  - Also restored and passing: `true_stereo` 3, `ir_metrics` 2 (+1 ignored, as old), `stability` 34, `conv_mod` 9, `impulse_params` 11, `engine_params` 8, `generator_params` 7, `voice_params` 8, `cloud_character` 2, and the 9 old `tests/it` (`reverb` 3, `reverb_block` 3, `reverb_keyed` 2, `reverb_reset` 1).
  - (b) `reverb-engine/tests/play.rs`, 9 passed, including `sweeping_every_parameter_of_every_profile_while_it_plays_allocates_nothing` and latency by impulse.
  - (c) `reverb-view/tests/param_round_trip.rs`, 7 passed (`a_pre_stack_session_loads_into_stage_one`).
  - (e) partly: `reverb-view/tests/faces.rs`, 3 passed.
- Missing:
  - **Fails on voyager:** `reverb-dsp/tests/in_place.rs: a_fresh_chain_at_each_setting_plays_what_it_played_before_the_change`. Every hall/room hash in `tests/golden/in_place.txt` differs (exact FNV hashes, presumably recorded on x86_64 Linux). Give it the harness's tolerance, or record it per platform.
  - `ir_samples` (2) still passes vacuously: there is no `ir_samples/` folder, so it prints "skipping" and returns. Give the IRs an `assets.txt` entry and make a missing set fail.
  - (d) no Reverb bundle or test.
  - (e) port b79^ `plugin-faces/tests/{reverb_modulation 7 (reverb part), verb_480 4}`. Add the face lint, binding and byte-identical regeneration tests.
  - Not ported: b79^ `families_differ` 1, `tempo_sync` 5 (4 names missing), `presets` 1, `knob_readouts` 3, `ir_browser` 2, `screenshots`.

<a id="row-40"></a>

### 40. `dsp/saturation`

**State: partly**

- **Since the walk** (`rw/old-tests`): parameter tests now in the default gate (`just test-gated`): saturation-view 7 passed on voyager.

- Evidence (ran on voyager: saturation + saturation-dsp + saturation-engine 90 passed, 1 ignored as old; saturation-view with `saturate-native` 7 passed):
  - (a) `saturation-dsp/tests/golden.rs`, 10 passed (48 goldens), including `the_emphasis_pair_holds_its_reference_and_stays_invertible`.
  - The 23 restored: `bluebox` 12, `bluebox_no_alloc` 1, `deluxe` 6, `gain_comp` 2 (+`deviation_table` ignored, as old), `shaper_contract` 2.
  - (b) `saturation-engine/tests/play.rs: its_declared_latency_is_what_an_impulse_measures_on_every_profile` and the no-allocation tests.
  - (c) `saturation-view/tests/param_round_trip.rs`, 6 passed.
- Missing:
  - (d) no Saturate bundle or test.
  - (e) port the saturate part of b79^ `plugin-faces/tests/delay_saturate.rs`. Add the face lint and regeneration tests.
  - Not ported: b79^ `emphasis_eq` 2 (dioxus), `sat_viz` 3, `knob_readouts` 2, `screenshots`.

<a id="row-41"></a>

### 41. `dsp/modulation`

**State: partly**

- **Since the walk** (`rw/old-tests`): parameter tests now in the default gate (`just test-gated`): modulation-view 1 passed on voyager.

- Evidence (ran on voyager: modulation + modulation-dsp + modulation-engine 100 passed; modulation-view with `modulation-native` 1 passed):
  - `modulation-dsp` 76 inline, including `engines_sound_different` and `different_engines_produce_different_output`.
  - (b) `modulation-engine/tests/play.rs` (8: no allocation, latency by impulse). `tests/tempo.rs` 4.
- Missing:
  - Golden renders per engine × effect type (9 engines × chorus/flanger/vibrato, plus trem and wah), recorded from the old code first: none exist.
  - 41 of b79^'s 117 modulation test names are absent. These are b79^ `src/profiles/mod.rs`'s ~20 profile tests (e.g. `every_chorus_engine_is_reachable`, `every_flanger_is_fed_back`, `vibrato_is_the_only_wet_only_circuit`, `no_knob_position_puts_a_chain_out_of_range`, `switching_profiles_does_not_inherit_the_last_ones_feedback`) and the ui/faces/viz/pattern/params tests. Port the profile ones.
  - `tests/engines_differ.rs` (4, viz) not ported.
  - (c) no parse-what-it-prints round-trip test (modulation-view has only `parameters.rs`).
  - (d) no Modulation bundle or test.
  - (e) no face tests (b79^ `reverb_modulation.rs`, the modulation part).

<a id="row-42"></a>

### 42. `dsp/pitch` (+ tune, unison)

**State: partly**

- Evidence (ran on voyager: pitch + pitch-dsp + pitch-engine + unison + unison-engine 119 passed, 3 ignored):
  - All 70 of b79^ pitch's test names are present: `comparison` 7 (+2 ignored listening aids), `psola_accuracy` 1 (+1 ignored report), 86 inline.
  - (b) `pitch-engine/tests/play.rs: its_declared_latency_is_what_an_impulse_measures_for_every_engine`, `psola_follows_a_falling_voice_without_allocating`. `unison-engine/tests/play.rs` 5.
  - Tune's detection: `pitch-detection-dsp` `tests/{detect 6, dna 3, tracker 2}` + 5 inline pass.
- Missing:
  - Latency by impulse only covers the engine's 4 shifters (PSOLA, WSOLA, granular, spectral). Divider, PLL, Rubber Band, allpass shift and PolyOctave have no measured-latency test.
  - The `rubberband` feature has no test that fails CI when the library is expected and missing.
  - Tune: no `tune` engine (no `fts:tune`) and no processor test. WORLD `render` is behind the `render` feature and was not run.
  - b79^ `basic_pitch_probe.rs: dump_model_io` not ported.
  - (c) no parse-what-it-prints test for pitch, unison or tune.
  - (d) no Pitch, Unison or Tune bundles.

<a id="row-43"></a>

### 43. `dsp/vocal-leveling` (+ editing lanes)

**State: partly**

- Evidence (ran on voyager): `vocal-leveling-dsp` 15 inline + `tests/envelope.rs` 40 + `tests/pipeline.rs` 3 = the 58 b79^ tests, all names present. `vocal-leveling` contract 14 passed (actions, refusals, `the_parameters_keep_their_rule_and_start_where_a_request_does`). ACTION-SERVED.md lines 519-523: `vocal_leveling.*` applied to the document.
- Missing:
  - (b) no `vocal-leveling-engine`: no real-time processor, so no no-allocation or latency test for the rider, gate, de-esser and de-breather.
  - `level::stored` JSON round trip with today's format: no test (`vocal-leveling-dsp/src/stored.rs` has none).
  - (d) no Level bundle.
- A test would close: the stored round trip, an old project's stored-lanes JSON parsed and re-serialised byte-equal.

<a id="row-44"></a>

### 44. `dsp/mic-modeling`

**State: partly**

- **Since the walk** (`rw/old-tests`, `cada69bf`): the two LD-47K goldens (`mic-modeling-dsp` `tests/mic.rs: ld47k_renders_as_recorded`, `mic-modeling-engine` `tests/golden.rs: ld47k_renders_as_recorded_through_the_engine`) no longer pass by returning early: `#[ignore = "needs the private mic models…"]`, failing when asked without them; the models are named in the new `assets.txt`. Ran on voyager with `--ignored` (the models are installed there): both passed. mic-modeling-view's tests in `just test-gated`: 2 passed.

- Evidence (ran on voyager, with the private models present at `~/.local/share/fts/mic-models/48000/LD-47K.micm`):
  - `mic-modeling-dsp` `tests/mic.rs` 4 (the 4 current, including `ld47k_renders_as_recorded`), `divide` 1, `engine` 6.
  - `mic-modeling-engine` `play.rs` 8 (no allocation, latency by impulse, `with_no_model_there_is_no_mic_and_a_missing_one_plays_as_the_default`) and `golden.rs` 1 (`ld47k_renders_as_recorded_through_the_engine`).
  - (c) `mic-modeling-view` (`mic-ui`): `param_round_trip` 1 + `parameters` 1.
- Missing:
  - **The golden still returns, not fails, when the models are missing** (`mic-modeling-dsp/tests/mic.rs:88-90`, `mic-modeling-engine/tests/golden.rs:23-25`).
  - No `assets.txt` entry for the `.micm` set.
  - (d) no Mic bundle.
  - (e) no mic face test (b79^ `gui_editor` not rewritten).

<a id="row-45"></a>

### 45. `dsp/drum-trigger`

**State: partly**

- **Since the walk** (`rw/old-tests`): parameter tests now in the default gate (`just test-gated`): drum-trigger-view 1 passed on voyager.

- Evidence (ran on voyager): `drum-trigger-dsp` 30 inline + `trigger` 21 + `greenfield_compat` 7. `drum_material` has 6 tests, all ignored because they need the private RomanStyx_SevenFeel WAVs. 63 of b79^'s 68 names are present; the 5 absent are `ui/trigger_waveform_svg.rs` drawing tests.
  - (b) and the latency check: `drum-trigger-engine/tests/play.rs` (8), `it_finds_what_the_dsp_finds_called_directly_and_its_sound_passes_through_late_by_its_latency` and `its_declared_latency_is_what_an_impulse_measures`.
  - drum-trigger-view (`trigger-native`): `parameters` 1.
- Missing:
  - No test that the MIDI note lands at the onset sample ± detector latency on the engine's `midi` out. The engine test compares hits with the dsp and does not check the note's frame.
  - `drum_material` (6) only runs with private WAVs on one person's Downloads folder: give them an asset entry or mark them as unverified.
  - (c) no parse-what-it-prints test.
  - (d) no Trigger bundle.
  - (e) drum-trigger-view has no face, and the b79^ waveform tests (5) and `gui_editor` are not ported.

<a id="row-46"></a>

### 46. `dsp/alignment`

**State: done**

- Evidence: `features/dsp/alignment/alignment-dsp`, `tests/align.rs` (21 tests, all 20 b79^ `tests/align.rs` names present). Ran on voyager: alignment-dsp 21 passed, alignment 2 passed.

<a id="row-47"></a>

### 47. `dsp/multiband`

**State: partly**

- Evidence: `features/dsp/multiband/multiband-dsp` has b79^'s 5 tests (`identity_processing_sums_flat`, `bands_isolate_their_ranges`, `single_band_is_directly_processed`, `solo_and_gain_apply_per_band`, `per_band_processing_stays_in_its_lane`). Ran on voyager: 5 passed. `multiband` contract 2 passed.
- Missing:
  - The new check is not written: an N-band split of white noise summing to the input within 1e-9. `identity_processing_sums_flat` uses sines at 6 frequencies with a 0.1 dB tolerance.
- A test would close: that noise-sum test in `multiband-dsp`.

<a id="row-48"></a>

### 48. `dsp/transient`

**State: done**

- Evidence (ran on voyager):
  - `transient-dsp`'s 3 inline tests, 6985's `at_zero_it_is_a_null`, `attack_and_sustain_shape_their_own_part_at_any_level` and `keyed_it_shapes_only_after_its_hits` (3 passed), plus `tests/contract.rs` 1.
  - (b) `transient-engine/tests/play.rs` 8 passed: `its_declared_latency_is_what_an_impulse_measures`, `processing_allocates_nothing_while_another_thread_changes_its_parameters`, `no_parameter_allocates_on_the_audio_thread`, `at_its_defaults_it_is_a_null`.

<a id="row-49"></a>

### 49. `dsp/spectrum-analyzer`

**State: partly**

- Evidence: the analyser moved inside `eq-dsp/src/analyzer/` (its inline tests are part of eq-dsp's 223 passed on voyager).
  - `analyzer.rs: sine_shows_peak_at_its_bin` checks that a 1 kHz sine's loudest bin is within 50 Hz.
  - `sharing.rs: publish_then_read_across_handles` checks that what A publishes, B reads.
- Missing:
  - The check's level part: the peak within 0.5 dB of the sine's level. No test asserts level.
  - Sharing is tested on the registry, not analyser instance A delivering to analyser instance B.
  - Not merged into one implementation: the spectrum code is in four places (`eq-dsp/src/analyzer`, `dsp-core/src/meter`, `plugin-core/src/meters`, `fts-audio-ui/src/meters`).
- A test would close: the sine at f within 0.5 dB, at several f, plus two `Analyzer`s sharing one id.

<a id="row-50"></a>

### 50. `dsp/analysis` (hits, pitch-detect, analyzer kit)

**State: partly**

- Evidence (ran on voyager: analysis + analysis-dsp + hits-dsp + pitch-detection-dsp 103 passed, 1 ignored):
  - `analysis-dsp` 70: all 70 b79^ analyzer names. The null tests are `analysis-dsp/src/null.rs` (`identical_signals_null_perfectly`, `latency_alignment_restores_a_null`, `a_silent_reference_with_a_noisy_candidate_fails_rather_than_passing`, …).
  - `hits-dsp`: 12 inline + `settings` 1. `unbreakable.rs: against_the_triggers` is ignored and needs Unbreakable's media.
  - `pitch-detection-dsp`: detect 6, dna 3, tracker 2, inline 5.
- Missing:
  - hits: 6 b79^ names are absent (`finds_hits_where_they_were_put`, `silence_produces_nothing`, `dynamics_follow_the_arrangement`, …). They test b79^ `hits/src/detect/mod.rs`, which was gone before 6985. The row's "hits 19" can't all be met, so the owner should restate it against 6985's hits.
  - The ignored Unbreakable test needs a run with the media.
  - tune: `basic_pitch_probe.rs: dump_model_io` not ported.
  - ONNX: no test behind an `onnx` feature with sha-checked models, and no job that has them.
  - The rhythm-bench onset F-measure (20/50 ms) is not recorded as a bench with a bound.

<a id="row-51"></a>

### 51. `dsp/metering` *

**State: partly**

- Evidence:
  - `dsp-core/tests/loudness.rs`, 19 passed on voyager (kept).
  - The dsp-core meters (`src/meter/`) are in its 152 inline tests.
  - An engine-side meter exists, `features/engine/graph/strip-meter` (`tests/meter.rs`: `a_sine_at_minus_6_db_reads_its_peak_and_rms`, …; not run by me). It is a strip peak/RMS meter, not the meter plug-in's LUFS/K/phase set.
- Missing:
  - (b) no processor for the meter plug-in's meters (LUFS, K, phase, true peak) with a no-allocation and latency test.
  - (d) no Meter bundle, so "meter plugin bundle loads" can't be checked.

<a id="row-52"></a>

### 52. `dsp/stretch`

**State: partly**

- Evidence: `features/dsp/stretch/stretch-dsp` holds all 11 b79^ names: `quality.rs` 8 (`unstretched_it_is_the_input_from_the_first_sample`, `the_output_does_not_depend_on_block_size`, …), `no_alloc.rs` 1 (`seeking_and_rendering_allocate_nothing`), 3 inline from `map.rs`. Ran on voyager: 12 passed.
- Missing:
  - There is no `stretch` contract crate, so there is no conformance suite on it. The checks it would hold: ratio 1 = identity ≤1e-6 after declared latency; duration = input × ratio ± 1 block; no allocation, run by every engine.
  - `stretch-wsola`'s duplicate is gone: confirmed absent.

<a id="row-53"></a>

### 53. `apps/fx-plugins`

**State: not started**

- Evidence: there is no `apps/fx-plugins` (`ls apps`: engine, keyflow-lsp, kf, showcase, studio, studio-assembly, studio-engine, view-bench, view-bench-join), and no `bundler.toml` anywhere in the tree.
  - No FTS effect is exported as CLAP or VST3. The only CLAP bundles built are the host's test plug-ins (`features/engine/plugin-hosting/test-plugins/plugins/{gain_delay,latency,synth,crash}.rs`).
  - Effects exist only in-process as `fts:<family>` ids (`apps/studio-engine/src/effects.rs`).
  - The plug-in id choice (REPORT.md "Which plug-in id wins") is still open.
- Missing:
  - A bundle per effect, and a test that the bundle list equals today's `bundler.toml` (15 + Tune).
  - The plug-in shell itself. `features/engine/plugin-hosting/plugin-core` and `plugin-editor` exist, but nothing builds a bundle.

Tally: done 2, partly 16, not started 1, not carried 0, rebuilt new 0

## Rows 54 to 77 (instruments, music, lighting)

Rewrite at `d69c893d1` (`/Volumes/dev-drive/wt/studio-rw-editing-engine`). The tests were run on voyager with `direnv exec . cargo test -p <crates>` in three runs (lighting, music, instruments and signal); the counts below are what those runs printed, doc tests included. Old code is from `6985ad98f`, and the cut tests are from `b79cf3475^`.

<a id="row-54"></a>

### 54. `instruments/shared` (rig, rig-view, rig-engine, FTS Signal CLAP)

**State: partly**

- **Since the walk** (`rw/old-tests`, `ecb3fa38`): the 5 `signal-dsp` old-render hash tests (`legacy_eq.rs` 4, `legacy_nam.rs` 1) no longer fail on macOS: libm, not a fault; the old engine's hashes are checked on x86_64 Linux, golden references (within 2.5e-4 of peak, `f32`) everywhere. Ran on voyager: signal-dsp + reverb-dsp 264 passed, 0 failed, 5 ignored.

- Evidence:
  - `features/signal/chain/signal-dsp` has all 67 of signal-core's tests by file: `tests/core.rs` 17, `ports.rs` 11, `offline.rs` 10, `block_ports.rs` 3, `keyed_reverb.rs` 2, `keyed_dyn_eq.rs` 1, `rescue_eq.rs` 1, `transient.rs` 1. The crate also adds `legacy_eq` 6, `legacy_nam` 1 and `wet_and_off` 3. On voyager, `signal-dsp` ran with **75 passed, 5 failed** and 2 ignored. The 5 failures are `tests/legacy_eq.rs` (`an_old_parametric_block_renders_as_before`, `the_faces_render_as_before`, `the_kits_band_pass_renders_as_before`, `a_macro_on_an_old_id_renders_as_before`) and `tests/legacy_nam.rs: an_old_nam_blocks_trims_play_as_before`. Each compares a render hash against a constant "taken with the old engine … at `d5479c0e5`" (commit `8ade2972`); on this Mac the hashes differ. These are the old-chain render checks, so they belong to this row.
  - `features/signal/macros/macro-modulation`: On voyager it ran with 144 passed and 1 ignored (the check asks for 140).
  - Old states load: `features/signal/chain/signal/tests/old_data.rs: every_old_state_loads_keeps_its_rule_and_writes_back_the_same`, `an_old_state_reads_as_the_chain_it_was`. Its four fixtures were written by `SignalState::to_blob` at `740348db8`. On voyager, `signal` ran with 42 passed and `signal-model` with 248 passed and 3 ignored.
  - rig-engine is now `signal-engine` (`tests/play.rs`, `no_alloc.rs`, `slot.rs`, `conformance.rs`). On voyager: 11 passed.
  - The rig view was rebuilt as `signal-view`. `tests/editor.rs` has 10 gesture tests (add from the browser, drag a block within and across lanes, a face control sets its parameter, block presets, and others). On voyager: 14 passed.
  - The CLAP extension `com.fasttrackstudio.signal/1` is in `features/engine/plugin-hosting/clap-extensions` (`tests/roundtrip.rs`).
- Missing:
  - signal-clap's 13 tests are not in the tree. No function of the same name exists: `a_block_set_reaches_params_past_the_slots_and_the_comps_makeup`, `signal_revisions_are_the_chains_without_the_chain`, the 5 sleep tests (`quiet_is_under_minus_150_dbfs_on_every_channel` and the rest), `labels_read_by_phase_and_block`, `a_chain_reads_as_strips`, and others.
  - signal-fx's 9 tests and rig-host's `tests/book.rs` 10 are not there. All 19 names from `rigs/fx`, `rigs/host` and `rigs/perform-store` are absent, for example `a_desktops_state_comes_back_as_it_went_in` and `two_devices_change_different_fields_of_one_entry_and_both_land`. REPORT says "The rig book needs the session store, which has no home yet."
  - There are no perform-rule tests: the "Default" profile seeded with one stack per preset, `Preset · Variation` names, and duplicate names repaired as "name 2". These wait on the owner's open "rig songs and setlists" decision.
  - No CLAP state blob corpus has been captured from the old plug-in, and no old state is rendered and nulled at ≤ −100 dBFS. `old_data.rs` checks load and write-back only.
  - Make `tests/legacy_eq.rs` (4) and `tests/legacy_nam.rs` (1) pass on macOS, or find out whether the hashes are platform-dependent. They failed on voyager, and they are the only old-render checks in this row.
  - The FTS Signal CLAP bundle itself (256 stable parameter slots, `FTS Signal Rig`/`FTS Bass Rig`/`FTS Kit Mic` ids) is not in the tree.
- A test would close: rendering each `signal/tests/fixtures/*.json` state through `signal-engine` and comparing against a WAV rendered by the old `signal-core`, at ≤ −100 dBFS.

<a id="row-55"></a>

### 55. `instruments/sampler`

**State: partly**

- Evidence:
  - `features/instruments/sampler/{sampler,sampler-bank,sampler-dsp,sampler-engine}`: On voyager: `sampler` 4, `sampler-bank` 34 passed and 0 failed (the pan test that failed in TESTS.md now passes), `sampler-dsp` 179 passed with 22 ignored, `sampler-engine` 18 passed.
  - `sampler-bank/tests/document_player.rs` (6, the old integration file).
  - `sampler-engine/tests/no_alloc.rs` and `real_time.rs: a_storm_of_notes_neither_allocates_nor_frees_on_the_audio_thread` count allocations, which is check item 4.
  - `real_time.rs: the_fixed_render_is_what_it_was_to_the_bit` pins a hash recorded at `d5479c0e5`. That hash comes from the new code, not the old.
  - `sampler-bank/tests/annotation_parity.rs` exists but only builds with `--features keyflow-orchestra`, and the orchestra is not carried.
  - TESTS.md lists 17 `sampler-dsp` tests ignored because they need AudioHaven libraries.
- Missing:
  - Port `b79^` `features/sampler/tests/rt_safety.rs` (4 tests: `playing_a_note_does_not_allocate`, …). `no_alloc.rs` covers the same ground but is not the same test.
  - Port `b79^` `apps/plugins/sampler/tests/host_sim.rs` (4: `realtime_walk_matches_offline_render_bit_exactly`, `any_start_position_is_the_full_render_sliced_at_p`, `seek_mid_piece_is_the_full_render_slice`, `stop_relocates_cleanly_and_restores_strict_live`).
  - Port `b79^` `features/sampler/tests/live_params.rs` (3).
  - `mirror_parity`: no file of that name exists at `b79^`. The check needs correcting.
  - There is no old-vs-new render null (≤ −100 dBFS) for any committed spec. The check's tests for each steal policy, RR mode, CC58 token map, loop mode, starvation counter, SFZ opcode table and `.signalpack` header round trip are not identified as written.
- A test would close: a render of `sampler-dsp/tests/fixtures/cinematic-strings.styx`-style spec through the old sampler, stored as a golden, then nulled against `sampler-engine`.

<a id="row-56"></a>

### 56. `instruments/amp-sim` (+ guitar/bass rigs, rig faces)

**State: partly** (the fixed guitar rig is not carried, on the owner's word: "Row 56 settled (you, 2026-12-01): the amp, cab and pedal models stay, as processors inside the generic system but kept apart from it … Only the fixed guitar rig (its screen and fixed chain) is not carried.")

- Evidence: `features/instruments/amp-sim/{amp-sim,amp-sim-dsp,amp-sim-engine}`. On voyager: `amp-sim` 2, `amp-sim-dsp` 24 and `amp-sim-engine` 14 passed. Named tests include `amp-sim-dsp: the_two_amps_run_in_parallel_and_blend`, `matches_direct_convolution`, `input_calibration_matches_nam_convention` and `amp-sim-engine/tests/play.rs: it_plays_what_the_amp_then_the_cabinet_play_called_directly_through_trim_changes_and_a_new_rig`, plus `no_alloc.rs`.
- Missing:
  - `blues-chains.txt` has no reader anywhere in the tree. That check was the fixed rig's chain builder and falls with the fixed rig. The row's check needs restating for the models alone.
  - There is no old-vs-new render of the models on the 3 DI clips with `rig-models` captures at ≤ −100 dBFS. The DI clips are not in the tree.
  - No patch-switch test (no gap, tails ring) has been written for a chain switch in the block system.
  - No per-processor faces exist for the amp, cab or pedal models (`amp-sim-view` and the like). The old central guitar-rig faces (62,014 lines) are split per processor by decision, but nothing for these models is built yet.
  - The two old tests (library moves into its book; missing phones mixer reported once) are not ported. Both belong to the fixed rig.
- A test would close: one `.nam` from the frozen Cores in the tree on one DI clip, through `amp-sim-engine` against the old `valverig` render.

<a id="row-57"></a>

### 57. `instruments/neural-amps`

**State: partly**

- Evidence: `features/instruments/neural-amps/{nam,nam-engine,nam-library,valverig-nam}`. On voyager: `nam` 2, `nam-engine` 14, `nam-library` 30 passed (1 ignored, a tool), `valverig-nam` 0. `nam-engine/tests/{play,no_alloc,conformance}.rs`.
- Missing:
  - valverig's 138 tests are compiled off (`valverig-nam/Cargo.toml` `[lib] test = false`). Its `assets/` vectors were never vendored (`FTS-PATCH.md`), so 0 of 138 run.
  - There is no NAM parity test against C++ over the 9 example models.
  - The TONE3000 client (32 tests) is not in the tree. Only provenance fields remain in `nam-library`.
  - No test checks that the 8 frozen Cores and every `rig-models` capture load and render bit-exact against the old build.
  - signal-nam's new tests (catalogue round trip, chunk rewrite): `nam-library` has a catalogue. Whether its 30 tests cover both is unconfirmed, so count it as open.

<a id="row-58"></a>

### 58. `instruments/synth`

**State: partly**

- Evidence: `features/instruments/synth/{synth,synth-dsp,synth-engine}`. On voyager: `synth` 5, `synth-dsp` 56 and `synth-engine` 14 passed. The native DSP moved (`synth-dsp/src/native/*`). There are pure tests of the cutoff law (`synth: the_cutoff_travels_the_filters_exponential_scale`) and the engine `tests/{play,no_alloc,parameters,conformance}.rs`.
- Missing:
  - The Omnisphere import (`.prt_omn`/`.mlt_omn`) is not in the tree, so the parse of all 37,006 factory patches cannot run. It also needs the library.
  - There is no old-vs-new render of 20 patches at ≤ −100 dBFS.
  - The Gig Performer `.gig` reader is not in the tree, and neither is the `gig_extract` test.
  - No LFO-shape pure test is identified by name.

<a id="row-59"></a>

### 59. `instruments/keys`

**State: not carried**

- Evidence: REPORT.md, "Instruments, decided by you (2026-12-01)": "Studio has no fixed instruments. It has a **sampler**, a **synth**, **processors**, and the **block engine** … So the keys, orchestra, fretted, drum-rig and guitar-rig code is **not carried** (PARITY rows 59, 60, 61 and the orchestra part of 62 …)."

<a id="row-60"></a>

### 60. `instruments/drums`

**State: not carried**

- Evidence: the same REPORT.md sentence (2026-12-01): "the keys, orchestra, fretted, drum-rig and guitar-rig code is **not carried** (PARITY rows 59, 60, 61 …)". Note that `features/instruments/drums/cradle-mix` (the Cradle mix reader, 1 test: `parses_mixer_strips_and_cables`) is still in the tree. REPORT says "it stays until you say".

<a id="row-61"></a>

### 61. `instruments/fretted`

**State: not carried**

- Evidence: REPORT.md (2026-12-01): "the keys, orchestra, fretted, drum-rig and guitar-rig code is **not carried** (PARITY rows 59, 60, 61 and the orchestra part of 62)".

<a id="row-62"></a>

### 62. `instruments/sample-libraries` (+ orchestra)

**State: not started; orchestra part not carried**

- Evidence: the orchestra part is not carried per REPORT.md (2026-12-01): "the keys, orchestra, fretted, drum-rig and guitar-rig code is **not carried** (PARITY rows 59, 60, 61 and the orchestra part of 62)".
  - For the rest, nothing is in the tree. `velocity_zones_match_the_script`, `kontakt_match`, `render_css_live`, `null_suite` and `strict_db` occur nowhere in it. None of the 21 committed library specs are there either: there is only one test fixture, `sampler-dsp/tests/fixtures/cinematic-strings.styx`.
  - The 5 library-gated tests, which must fail rather than skip, have no equivalent. The `sampler-dsp` tests that read libraries are `#[ignore]` with a reason (TESTS.md), so they skip.
- Missing: decide what of this row is left once the orchestra is gone. The library specs (CSS, MOJO) are data for the sampler. If the owner keeps them, they need committing and `velocity_zones_match_the_script` needs porting.

<a id="row-63"></a>

### 63. `instruments/rig-browser`

**State: partly**

- Evidence: `features/instruments/rig-browser/sound-space`. On voyager: 2 passed. Tests: `engine/mod.rs: classify_and_similar_on_synthetic_hits`, `store_round_trip`.
- Missing:
  - There is no golden feature vector of a fixed WAV taken from the old build.
  - No test reads an old `.space` folder (for example GGD `Space/pieces.space`, which is on airlock and not in the tree).
  - No test checks a deterministic build with a fixed seed.
  - The pack-header browser (signal-browser, 1,274 lines: footer scan of `.signalpack`/`.signalblock`/… with filters) has no identified port. `preset-browser` and `signal-grid` mention packs, but no test of a footer scan was found.
- A test would close: build a space twice from `sampler-dsp/tests/fixtures` WAVs with a fixed seed and assert the same `features.bin`.

<a id="row-64"></a>

### 64. `music/keyflow`

**State: partly**

- Evidence: `features/music/keyflow/keyflow-lang` ran on voyager with 681 passed, 0 failed and 24 ignored (ignores listed with reasons in TESTS.md), and `chord-chart` with 884 passed and 9 ignored. The facade's end-to-end tests moved: every `#[test]` name in the old `crates/studio-core/music/keyflow/tests` (287 distinct names) exists in `features/music` except the 5 in `026_rpp_import.rs`. `golden_round_trip.rs` is there with its `KNOWN_GAPS` list.
- Missing:
  - Port `6985ad98f:crates/studio-core/music/keyflow/tests/026_rpp_import.rs` (5 tests: `test_parse_vienna_rpp`, `test_vienna_rpp_to_chart_text`, `test_vienna_rpp_to_midi_file`, `test_vienna_rpp_to_pdf`, `test_chord_detection_voicings`). It waits on the REAPER reader in `project/import`.
  - There are no tests over the guide and appendix examples (each `kf` block in `docs/imported/keyflow/docs` parses with no diagnostics). Nothing in `features/music` reads them.
  - The chordsheet-compat corpus is an `#[ignore]` diagnostic (`chordsheet_corpus.rs`: "3 of 204 charts do not round-trip yet"). It is not held as a passing bound.
  - Nobody has diffed `KNOWN_GAPS` against the old list to confirm "no additions".
- A test would close: `KNOWN_GAPS` compared against the old file's list, which is one assertion.

<a id="row-65"></a>

### 65. `music/chord-charts` (+ chord-chart-view)

**State: partly**

- Evidence:
  - `chord-chart` ran on voyager with 884 passed and 9 ignored (proto chart and chord tests).
  - `keyflow-lang/tests/edit_vault.rs` is there (the old 29-fixture vault suite) and passed in the 681.
  - `chord-chart-view` ran with 26 passed and 1 ignored. It is the editor's `.kf` fences, highlighting and diagnostics.
  - `chart-apply`, `chart-reader`, `chart-midi` and `song-chart` are new: the chart as MIDI and as document state. `CHARTS.md` records 15 of 15 of the owner's charts round-tripping.
  - The actions `song_chart.set_chart`/`clear_chart` and `read.get_chart`/`get_chart_at` are in ACTION-SERVED.md (lines 517-518, 684-685). coverage.tsv has `CHART_APPLY`, `SESSION_CHART` and `SESSION_CHART_AT` covered.
- Missing:
  - The view's 100 tests: only the editor part has counterparts (26 against `editor-keyflow`'s 41). The chart on screen (`keyflow-ui` 23 tests) and the extension (31 tests) have no counterpart. The owner put "the chart and chart editing" next in the showcase order, so the view is still to be built.
  - `OP_ACTIONS` does not exist in the tree.
  - None of the 32 `KEYFLOW_*` action ids are in the action table or coverage.tsv (`grep -c KEYFLOW_ coverage.tsv` = 0).
  - Not confirmed: that `edit_vault` writes every unchanged bar back byte-identical, and that each edit action has a per-refusal test.

<a id="row-66"></a>

### 66. `music/engraving`

**State: partly**

- Evidence: `features/music/engraving/engraver` ran on voyager with 945 passed, 0 failed and 40 ignored. The 5 PNG goldens are in `tests/golden/{chart_theme,playback_cursor}` and passed (`chart_theme.rs`, `playback_cursor.rs`). The 11 corpus tests are ignored for the commercial corpus, with reasons in TESTS.md.
- Missing:
  - The SVG goldens (one per `keyflow-lang/tests/fixtures` chart, rendered by the old engraver and compared as text with ids stripped) are not made. REPORT says so too.
  - There is no PDF page count and size check per fixture.
  - The 40 ignored tests against the old run's 17 ignored are not reconciled. Part of the difference may be the diagnostics and benchmarks counted differently; that is unconfirmed.

<a id="row-67"></a>

### 67. `music/finale-import` (+ score, pdfscore)

**State: partly**

- Evidence: `features/music/finale-import/finale-import` ran on voyager with 39 passed and 1 ignored (`lord_of_the_fight_inventory_round_trips`, which needs the commercial corpus).
- Missing:
  - No real `.musx` and no `.mxl` files are committed, and none are in `assets.txt` (table 4 #2). The old `kf parts` PDF/SVG renders of them do not exist, so the "same system breaks per page" check cannot run.
  - Tests that pass silently when `$HOME/.fts-scratch/...` files are missing must be made to fail. None was identified as changed.

<a id="row-68"></a>

### 68. `music/lyrics` (+ lyrics-view)

**State: partly**

- Evidence:
  - All ran on voyager: `lyric-alignment` 30 passed (sync 30), `lyrics` 8 passed (`tests/lyrics.rs`: `from_lrc_places_lines_at_the_offset_and_holds_the_last_to_the_end`, `slides_take_lines_per_slide_and_never_cross_a_section`, …), `lyrics-view` 4 passed (lyrics-ui 4).
  - `keyflow-lang/tests/lrc_lyric_lane.rs` is there (lrc_lyric_lane 10).
  - `chord-chart/tests/lrc.rs` has 5 `#[test]`.
- Missing:
  - lrc has 5 tests where the check says 6. Find the sixth, or correct the count.
  - The new layer tests built from `lanterns.lrc` (line count, section split, slides of `SLIDE_LINES`) do not exist. `lyrics.rs` uses lines written inline and never reads `lanterns.lrc`.
  - The ignored alignment test on a fixed short WAV, with words within 50 ms, does not exist.

<a id="row-69"></a>

### 69. `music/chart-analysis`

**State: partly**

- Evidence: the MIDI import is inside `keyflow-lang`. `tests/021_midi_import_thriller.rs`, `022_midi_import_thriller_v3.rs` and `024_midi_import_movin_out.rs` pass in the 681. The `.mid` fixtures are in `keyflow-lang/tests/fixtures`. There was never a `023` (not in old `6985ad98f` either).
- Missing:
  - The produced `.kf` text is not checked byte-equal to the old output. No golden written by the old build exists.
  - Not confirmed: whether all 32 midi tests (6 ignored in old) are present.
  - `keyflow-daw-analysis` (339 lines, chord detection over the daw client) has no port.

<a id="row-70"></a>

### 70. `lighting/fixtures` (+ light-beams maths)

**State: partly**

- Evidence, all from the lighting run on voyager:
  - `features/lighting/fixtures/light-fixture`: 27 unit tests plus `tests/library_covers_the_venues.rs` 3 (`every_document_yields_a_channel_map`, `every_venue_fixture_resolves_to_a_fixture_type`) = 30, which is fixture 30.
  - `light-beams`: 20 passed, which is `math.rs`'s 20.
  - `fixture` (the contract): 9 passed.
- Missing:
  - There is no golden of each `data/fixtures` file's channel map from the old code. The test checks that a map is produced, not that it equals the old one. REPORT records one deliberate change, the mini gobo head's DMX byte 71, which must be an expected difference in that golden.
  - Of beams' 51 tests, 20 are here. `beam.rs` 4, `gobo.rs` 5, `quality.rs` 7, `render.rs` 2, `tests/wesl_matches_rust.rs` 4 and the truss example's 9 are the render side and belong with stage-viz (row 77), which has not started.
- A test would close: dump each of the 19 `data/fixtures/*.json` channel maps from the old `ignition-fixture` into a golden and compare.

<a id="row-71"></a>

### 71. `lighting/fixture-profiles`

**State: partly**

- Evidence: `features/lighting/fixture-profiles/gdtf` (vendored). It ran on voyager with 6 passed plus 1 doc test (3 doc tests ignored).
- Missing:
  - No `.gdtf` file is in the tree. `lighting-data/data/gdtf` holds only `aliases.json`, where the old tree had 32 files (8.8 MB), plus `viz/assets/gdtf-samples`. They probably belong in `studio-assets`/`assets.txt` because of their size.
  - There is no test that every `.gdtf` loads, and none that each DMX mode gives the old channel map.
  - The viz-side importers `gdtf_import.rs` and `ofl_import.rs` have no port.

<a id="row-72"></a>

### 72. `lighting/patch`

**State: partly**

- Evidence: `features/lighting/patch/light-patch` ran on voyager with 56 passed (rig 56). `patch` (the contract) ran with 18 passed. Its actions (`patch.*`, 19 names) are applied to the document (ACTION-SERVED.md lines 239-257).
- Missing:
  - There is no venue round-trip test. The old one was viz `venue_round_trip`, and no test loads and writes back `data/venues/{norco,riverside,room138-cbu}`.
  - The 9 unverified `patch.md` requirements have no tests. The spec files (`patch.md` and the rest) are not in the rewrite.
  - 13 `patch.*` `r[verify]` ids from the old code are absent in the rewrite: `patch.address`, `conflict`, `derived-groups`, `insert`, `multipatch`, `new-venue`, `occupancy`, `orientation-is-whole`, `pick`, `unpatched`, `venue-layer`, `venue-layer.optional`, `writes-the-venue`.
  - `show.set_library` and `patch.set_bindings` are specified in `features/lighting/WIRING.md` but not wired.

<a id="row-73"></a>

### 73. `lighting/effects` (colour, effects)

**State: partly**

- Evidence: on voyager, `light-colour` 19 passed and `light-effects` 48 + `tests/across_layers.rs` 1 = 49 passed. No `color.*` or `effects.*` `r[verify]` id from the old code is missing in the rewrite (compared below under row 74).
- Missing:
  - The frame golden from the detail's check does not exist: all 139 effects and 12 bundles, cooked on Norco at 120 bpm and sampled at 40 Hz for 8 bars by the old code, compared byte for byte.
- A test would close: the per-effect golden above. The real-time evaluator (`show_cook::live::Lights`) can produce the new side.

<a id="row-74"></a>

### 74. `lighting/shows` (+ programmer, authoring)

**State: partly**

- Evidence, from the lighting run on voyager:
  - `light-show`: 343 + 1 = 344 passed, which covers show 342.
  - `light-playback`: 24 + 1 = 25 passed (playback 25).
  - The old core's 20 tests are in `light-show-authoring/tests/{portability 8, profile_binding 4, show_cue_list 2, show_is_portable 3, show_triggers 3}`, all passed. `profile_binding` now reads `lighting_data::root()/data/venues`, which exists, so the path bug is gone.
  - `light-show-authoring` src: 15 passed, 1 ignored (needs a private `.RPP`). `song-map`: 10 passed.
  - The player is new and evaluates in real time, as the owner decided (REPORT, 2026-12-02: "I don't want to have to bake the entire lighting performance; it should be in real time."). It is merged as `3e25f8de`/`ff349c68` ("nothing cooked"):
    - `show-engine/tests/play.rs: the_live_show_plays_the_old_runtimes_frames_exactly` (800 frames of Bye Bye Bye at Norco, at block 256, inline and ticked);
    - `a_seek_lands_on_the_played_frame_and_a_stop_holds_it`;
    - `edit.rs: an_edit_near_the_playhead_is_in_the_next_frame_evaluated`;
    - `no_alloc.rs: the_evaluator_allocates_nothing_while_the_show_is_edited_and_played_by_hand`;
    - `show-cook/tests/live.rs: every_frame_evaluated_live_is_the_old_runtimes` (3,600 frames) and `a_frame_out_of_order_is_the_played_frame`.
    - Altogether `show-engine` had 19 integration tests pass, `show-cook` 8, `show-player` 4 and `show` 14.
- Missing:
  - The spec-id parity is not met. Old `r[verify]` ids (460 distinct in `crates/studio-engine/lighting` and `views/lighting`) are compared against the rewrite's `features`/`apps` (516 distinct). 81 are missing:
    - song 16 (`song.chart*`, `song.map.*`, `song.transport.follow`, `song.transport.position-per-frame`, `song.camera-cuts`, `song.hits.detection-is-a-draft`);
    - files 5 (`files.venue*`, `files.vocabulary`);
    - triggers 2 (`triggers.from-the-chart`, `triggers.transient-class`);
    - playback 1 (`playback.clamp-at-output`);
    - studio 20 (screens), viz 23 and canvas 1 (stage-viz, row 77), patch 13 (row 72).
    - `tools/spec_coverage.py` and the spec `.md` files are not in the rewrite.
  - The golden over whole shows is not there. The "old runtime" in the tests above is the moved cook (`ListPlayer`) kept as an oracle, on Bye Bye Bye only. `jt-recital.ig-show` and `sunday.ig-show` are not played through every song against frames from the old build. `lighting-data/data/songs` holds only Bye Bye Bye; the old tree had 23 song files, including `jt-recital/*`.
  - Of daw's 60 tests, about 20 are here (`light-show-authoring` src 16, `song-map` 10, some overlap). `authorshow` (14), `reaper.rs` (5), `ableton.rs` (3) and the clock decoders (now `session/transport-link`, another row) are not counted here.
  - `show.set_library` and `patch.set_bindings` are not wired (`features/lighting/WIRING.md` §1). ACTION-SERVED.md marks the `show.*` actions (lines 258-288) as "changes, document" with no "heard or seen" test listed.
  - live-ui 69: not kept. It is a screen, and most old screens are rebuilt rather than ported (REPORT, 2026-12-02).

<a id="row-75"></a>

### 75. `lighting/dmx-out`

**State: done**

- Evidence:
  - `features/lighting/dmx-out/dmx-artnet` ran on voyager with 18 passed (dmx 18) plus `tests/conformance.rs` 7. Among them:
    - `sacn.rs: data_packet_is_byte_exact_against_the_spec_layout`, `terminate_packet_sets_the_stream_terminated_bit`;
    - `artnet.rs: art_dmx_is_byte_exact_against_the_spec_layout`;
    - `lib.rs: rate_limiter_caps_at_44_hz_and_keeps_alive_at_1_hz` and `a_change_that_arrived_too_soon_is_not_lost_when_the_frame_reverts`, both on explicit timestamps (no wall clock);
    - `what_is_sent_on_loopback_is_what_the_receiver_parses_and_what_the_sink_saw`.
  - The packet code is the old encoder: `diff` of `6985ad98f:crates/studio-engine/lighting/dmx/src/{sacn,artnet}.rs` against the rewrite's differs only in formatting (line wrapping).
  - Also ran: `dmx-encode` 5 + 19 (`the_norco_venue_encodes_as_it_does_today`, `real_fixtures_encode_as_they_do_today`), `dmx-out` 7, `dmx-outlet` 6.
- A test would close (to harden it, not to finish it): a stored byte golden from the old build for one fixed frame, instead of relying on the code being unchanged.

<a id="row-76"></a>

### 76. `lighting/daslight`

**State: done**

- Evidence: `features/lighting/daslight/daslight` ran on voyager with 31 + `tests/roundtrip.rs` 4 = 35 passed (old: 32). `roundtrip.rs` runs on `tests/data/mobile-lighting.dvc`:
  - `reads_the_mobile_rig` (read);
  - `an_unchanged_patch_writes_back_the_same`, `the_whole_file_round_trips` (write);
  - `scene_data_matches_the_desk`.

<a id="row-77"></a>

### 77. `apps/stage-viz`

**State: not started**

- Evidence: there is no viz, pane, Bevy or `bevy_pbr` crate (`rg -il bevy -g Cargo.toml` finds nothing) and no `IGNITION_*` action id in the tree. The sACN/Art-Net receive side exists in `dmx-artnet` (its parser and loopback), but nothing renders it. REPORT's "most of the screens … not ported: a better version gets built instead" (2026-12-02) does not name the stage.
- Missing: everything in the check: viz 267, pane 12, bevy_pbr 4, ignition 37, the 68 `IGNITION_*` ids, receiving Art-Net/sACN only, and beams' render-side 31 tests (row 70).

Tally: done 2, partly 17, not started 2, not carried 3, rebuilt new 0

## Rows 78 to 94 (session, control, ui, apps), and G1, G4, G6

Walked on voyager against the rewrite at `d69c893d1` (`/Volumes/dev-drive/wt/studio-rw-editing-engine`), old Studio at `6985ad98f` (and `b79cf3475^`). Every "ran on voyager" below is `direnv exec . cargo test -p <crates>` in the rewrite on 2026-12-01, cargo 1.99.1, all green. "0/N by name" means: of the N `#[test]` function names in the old crate, none has a function of the same name anywhere in the rewrite's `features/` or `apps/` (`git grep` on the old side, `rg "fn <name>\b"` on the new). A renamed port would show as missing in that count, so I read the new tests too; where a new test covers the same behaviour under another name I say so.

None of these rows is covered by an owner's "not carried" or "rebuilt new" sentence in REPORT.md, except possibly row 89 (see there). The `not carried` verdicts inside `reference/6985ad98f/coverage.tsv` are the coverage worker's judgments, not the owner's word, so they don't make a row "not carried" here.

<a id="row-78"></a>

### 78. `session/sync`

**State: partly**

- **Since the walk** (`rw/old-tests`, `5dd9d2b1`): `live-doc` (15) and `session-sync` (28) are ported, each test under its old name in the crate that does the job now (`sync`, `session-link`, `session`, `loro-project`, `project-document`, `session-text`; the two-person ones in `apps/studio` over the loopback carrier). Ran on voyager: live-doc 6 pass, 1 fail, 8 ignored; session-sync 17 pass, 1 fail, 10 ignored. **Failing, the new engine wrong (one fault):** a shallow copy can't seed a newcomer: a copy made from `LoroProject::shallow_snapshot()` hands back, asked for everything, an update `receive` accepts that carries none of the song (`project-document` `old_live_doc.rs: a_shallow_host_seeds_a_joiner_and_takes_its_edits`, `old_session_sync.rs: a_shallow_song_seeds_a_live_doc_of_its_lineage`). Ignored as not built (18): a message over 8 MiB in parts (the loopback carrier refuses it and only logs the refusal: a 20 MiB seed never arrives), the presence throttle, pointer trails and interpolation, one host serving several documents by id, the session's shared clock, the lineage check, crop (5), the project digest (2), reading old schema-4 `project.ext` whole, naming the steps a copy gained.
- **Since the walk** (`rw/engine-faults`, `28fc5771`, `f671a004`): **a shallow copy seeds a newcomer**: `LoroProject::updates_since` sends its shallow snapshot to a copy that hasn't reached its fold (as old Studio did); `project-document` `old_live_doc.rs: a_shallow_host_seeds_a_joiner_and_takes_its_edits` and `old_session_sync.rs: a_shallow_song_seeds_a_live_doc_of_its_lineage` pass (were failing). **No two people share a colour**: `Session::hue_of` by place among the people here, a golden angle apart (was the id modulo 360; 1 and 361 the same, 1, 2, 3 a degree apart); `session` `hue_tests` (2).

- Evidence:
  - `features/session/sync/{sync,sync-conformance,sync-fake,session-link}`, `features/session/session/{session,session-host}`, `features/project/document/project-document`. Ran on voyager: sync 4, sync-fake 1 + conformance 6, session-link 2, session 16, session-host 9, project-document `tests/collaboration.rs` 12 + `tests/sync.rs` 6 + `tests/conformance.rs` 6, all passed.
  - The guide's convergence test exists at the check's size: `project-document/tests/collaboration.rs: a_hundred_copies_converge_over_a_lossy_network` (100 copies, 600 edits, one message in five lost, ring repair until a round brings nothing new). The contract-level `sync-conformance: many_copies_converge_over_a_lossy_network` is smaller (40 copies, 240 edits, 20 % loss).
  - The same behaviours under new names: `undo_takes_back_your_own_step_and_leaves_theirs` (old `undo_takes_back_my_extension_edit_and_not_yours`), `a_newcomer_gets_everything_from_nothing` and `updates_since_sends_what_is_missing_then_nothing` (seeding and reconnect), `locking_holds_both_ways_and_unlocking_hands_them_over` (hold), `session-host: locked_nothing_goes_out_and_what_arrives_waits_then_unlocking_hands_both_over`.
  - ACTION-SERVED.md lines 413-424: `session.join/leave/set_presence/follow/set_role/rename/set_together`, `sync.lock/unlock`, `connection.share/connect/disconnect` all served by the engine. coverage.tsv: every SESSION_TOGETHER_* covered.
- Missing:
  - The named old tests aren't there: `live-doc` 0/15 by name (e.g. `a_seed_over_a_frame_comes_in_pieces_and_imports_whole`, `a_replica_that_edited_while_away_sends_it_on_reconnect`, `presence_goes_both_ways_and_a_peer_reads_the_hosts_clock`), `session-sync` 0/28 by name (relay, hold, drift, align: e.g. `a_relay_keeps_both_in_step_and_holds_while_locked`, `a_hosted_set_holds_both_ways_while_locked`). Port them or map each to its new test in a table.
  - Frame limits: no test that a seed larger than one frame goes in parts and imports whole (old MAX_FRAME 16 MiB; relay FRAME 8 MiB). `session-link/src/frame.rs` has only a round trip and a garbage-drop test.
  - Relay same-lineage check: no test that a document of another lineage is refused.
  - Presence timing: no test of pointer ≤ 30 Hz, state every 150 ms, 100 ms interpolation (old `the_throttle_…`, `a_state_change_inside_the_throttle_goes_out_on_flush`).
  - Set host: a document per song plus one presence, `session_id` UUIDv5 under ns `6a1f0c3e-…`; old `engine-core set/tests: a_hosted_set_is_joined_through_the_project_file_with_one_bridge_a_song` not ported.
  - SESSION_TOGETHER's read is covered "once get_session carries carrier::ConnectionStatus and sync's Hold.locked" (coverage.tsv): that read is proposed, not served.
- A test would close: the frame-size item (a 20 MiB seed through `session-link`, arrives whole) and the lineage item.

<a id="row-79"></a>

### 79. `session/transport-link`

**State: partly**

- Evidence:
  - `features/session/transport-link/transport-sync`: `tests/sim.rs` 5 (`on_a_lan_a_fast_follower_is_held_within_a_few_samples`, `across_the_internet_it_stays_under_a_millisecond_without_jumps`, `the_offset_is_found_through_asymmetric_jitter`, `a_leader_that_stops_stops_the_follower`, `a_snapshot_is_never_read_torn`; same parameters: clock 7.3 s ahead, 0.8 ms callback jitter, `Lcg(7)`), `src/gate.rs` 3. Ran on voyager: 3 + 5 passed. This is the sim ported once (no second copy).
  - MIDI clock, SPP, MTC, LTC: `midi-sync` 12 (`midi_clock_locks_within_one_beat_at_its_tempo`, `a_song_position_and_continue_play_on_from_there`, `mtc_led_is_followed_to_its_frame_and_locked`, …), `timecode` 11 (`ltc_decodes_a_synthesised_biphase_stream_at_every_rate`, `mtc_quarter_frames_spell_a_frame_two_frames_late`, `artnet_timecode_round_trips_and_rejects_other_packets`, …), `transport-link` 8. Ran on voyager: 12, 11, 8 passed.
  - ACTION-SERVED.md lines 425-429: `transport_link.follow_clock/lead_clock/free_clock/set_clock_offset/set_frame_rate` served.
- Missing:
  - Old `session/tests/session/follow.rs` (5) and `lead.rs` (3) not ported: 0 by name (`a_follower_on_another_clock_tracks_the_playhead_within_a_millisecond`, `a_stale_message_never_moves_the_playhead_back`, `a_small_correction_slews_and_a_seek_jumps`, `a_schedule_answers_a_buffer_and_a_locate`, `a_follower_draws_where_the_leader_plays`, `a_leader_on_its_nodes_presence_is_followed`, …).
  - Old TransportSync 3 (standalone `transport_sync`) not ported.
  - The network leader (port 4142, `FTS_DAW_LEAD_PORT`, `FTS_DAW_LEAD_LAN`, publishing `lead/play`): nothing in the rewrite names it; no test.
  - Ableton Link: none (it wasn't on the old engine path either; needs a "not carried" from the owner or a row).
- A test would close: the "stale message never moves the playhead back" case, against `transport-sync`'s follower.

<a id="row-80"></a>

### 80. `session/rooms`

**State: partly**

- Evidence:
  - `features/session/rooms/{room,room-files,room-conformance,room-fake}`. Ran on voyager: room 8, room-files 7 (its own 3 and the 4 of `room-conformance`: `a_room_is_made_led_loaded_and_left_by_the_rule`, `a_guest_coming_again_is_one_more_visit`, `a_refused_action_changes_nothing`, `what_was_kept_is_there_when_opened_again`), all passed.
  - Two engines: `apps/studio-engine/tests/rooms.rs` (`a_person_joining_one_engine_is_seen_by_the_other_and_leaving_drops_everyone`, `a_room_made_led_and_loaded_by_name_is_a_file_in_the_rooms_folder`, `only_this_machine_is_reached_and_the_lock_keeps_its_rule`). Not run by me (studio-engine is a long build here).
  - ACTION-SERVED.md lines 598-602: `room.create_room/lead_room/stop_leading_room/load_into_room/guest_came` served; `read.get_rooms` served (683). coverage.tsv: ROOM, ROOMS, ROOM_CREATE/JOIN/LEAD/LEAVE/LOAD covered.
- Missing:
  - Old `room` 23 tests: 0/23 by name (`the_leader_admits_only_who_presents_the_rooms_pass`, `a_guest_follows_edits_nothing_and_is_known_again`, `a_pass_is_never_printed`, `a_room_file_from_before_passes_still_reads`, `a_link_to_no_room_is_refused`, …). Some are covered under new names (`a_guest_who_comes_back_is_the_same_one`); the rest need a port or a mapping.
  - No test that a guest's edit is refused (leader-only writes, guests follow).
  - The join links (`https://fasttrackstudio.app/join/<room>`, `fasttrackstudio://join/<room>`) and `Studio --join <link>`: no test (only `ids_and_links` on the room id).
  - Old daw-extension `tests/room` 2 (two real engines over MCP, run on every PR): the rewrite's `rooms.rs` is two engines in one process over the session, not over MCP, and is not in a PR gate.
  - Needs: the carrier decision (iroh vox vs gossip), PARITY "Needs" column: still open.

<a id="row-81"></a>

### 81. `session/carriers`

**State: partly**

- **Since the walk** (`rw/two-processes`, `fd2d3b14`, `0489f8ca`): **a carrier between processes with a door**: `features/session/carriers/socket-carrier`.
  - The relay listens on a Unix socket, `<runtime>/session-<pid>-<n>.sock`, mode `0600`, in the user's runtime folder (`$XDG_RUNTIME_DIR/fts-studio`, else `<temp>/fts-studio-<uid>`), made `0700` and refused when it's another user's or readable by others. Nothing binds a port.
  - A connection's first frame is its hello. It is refused with a typed reason (`carrier::Refusal`: `no_token`, `wrong_token`, `wrong_owner`, `not_private`, in `CarrierError::Refused`) unless its process runs as the session's user (SO_PEERCRED, getpeereid) and it brings the session's pass (32 random bytes per session, compared in constant time). A peer checks that the socket and its folder are its user's and private before its pass goes anywhere.
  - The pass reaches a window the host didn't start through `<socket>.ticket` (`0600`): claimed by rename, read, removed; laid again only when someone knocks without one. Never on a command line, in the environment or a log; `Debug` hides it.
  - Invites to a socket are `unix:<path>` (`Invite::local`), which the session host takes beside `127.0.0.1:<port>`. The app shares over it (`studio-assembly::local_network`), windows too.
  - Ran on voyager: `socket-carrier` `tests/conformance.rs` (the carrier-conformance suite, 5) and `tests/door.rs` 12 (`a_peer_without_the_pass_is_refused`, `a_wrong_pass_is_refused`, `a_process_of_another_user_is_refused_even_with_the_pass`, `a_folder_others_can_read_is_refused_both_ways`, `the_pass_is_picked_up_once_and_is_gone_from_the_disk`, `the_pass_is_never_shown`, `when_the_host_stops_every_joined_window_hears_it`, the lock's four); `carrier` 9; `session-host` 9; all passed.
  - **Since** (`rw/joiner`, `07f66ebe`): **two Studios started on one folder at once open it once**: the launcher readies the relay first (`SocketNetwork::ready_to_share`), takes the lock naming its socket, and only the winner opens the folder; the loser's relay stops unshared and it joins. The race test found a fault in the lock, fixed: two takers in one process staged their lock under one name. Ran on voyager: `socket-carrier` `two_takers_at_the_same_moment_leave_one_host_every_time` (200 rounds) and `studio` `two_studios_started_on_one_folder_at_once_leave_one_host_and_one_joined` (10 rounds of two processes).
  - Nothing of it runs on an audio thread: `apps/studio/tests/socket_session.rs: a_session_over_the_socket_carrier_never_touches_the_audio_thread` (two engines on two socket networks, 40 fader and item edits while one plays through the null device, a counting allocator on its marked clock thread: none; a deliberate allocation there fails it). Passed on voyager.
- Still missing (with the above): the old gate's 4 by name (they test the websocket's bearer and iroh admission, which aren't built), the websocket carrier and its token in `<config>/fts/engine-token`, the iroh carrier with `engine-peers.json`. The "wrong owner" refusal is tested with the door set to another user (`Admit`), not a second account: a test can't run as two users.

- Evidence:
  - `features/session/carriers/{carrier,carrier-conformance,carrier-fake,loopback-carrier}`. Ran on voyager: carrier 8 (`only_this_machine_is_reached`, `an_invite_never_shows_its_pass`, …), carrier-fake 1 + `tests/conformance.rs` 5 + `tests/session.rs` 1 (`ten_devices_converge_over_a_network_that_loses_a_fifth`), loopback-carrier `tests/conformance.rs` 6 (`the_relay_listens_on_loopback_only` and the 5 conformance promises), all passed.
- Missing:
  - Old `gate` 4 not ported: 0 by name (`a_websocket_without_the_engines_token_is_refused`, `an_iroh_peer_the_engine_does_not_admit_is_refused`, `the_token_is_minted_once_and_readable_by_this_user_only`, `the_window_with_the_engines_token_is_served`).
  - No token at all: `<config>/fts/engine-token`, `FTS_ENGINE_TOKEN`, bearer header or `vox.bearer.<token>` subprotocol, 401 without; none in the rewrite.
  - No Unix-socket control carrier (`engine-<pid>.sock`, 0600), no `ws://ADDR/vox` carrier, no iroh carrier with `engine-peers.json` admission. The only real carrier is the loopback relay.

<a id="row-82"></a>

### 82. `session/telemetry` (+ CPU meter, SESSION_PERF)

**State: partly**

- Evidence:
  - `features/session/telemetry/{telemetry,performance-meter,engine-readings}`. Ran on voyager: telemetry 1 (`every_metric_name_is_unique_and_says_its_kind`: the one list of metric names, with its test), performance-meter 4 (`the_meter_sorts_heaviest_first_…`, `a_dropout_is_a_gap_or_an_xrun`, …), engine-readings 2 (`the_health_is_of_the_blocks_since_the_last_reading`, …), all passed.
  - `apps/studio-engine/tests/readings.rs` (`the_meter_reads_the_graph_and_each_track_from_the_blocks_played`, `the_audio_health_is_of_the_blocks_since_it_was_last_asked`): not run by me.
  - coverage.tsv: SESSION_PERF → `read.get_performance`, SESSION_AUDIO → `read.get_audio_health`, both marked "proposed read"; ACTION-SERVED.md line 686 serves `read.get_performance`.
- Missing:
  - Old `studio-otel` 9: 0/9 by name (`a_release_posts_to_its_baked_collector_with_the_token`, `the_environment_wins_over_the_shipped_collector`, `the_token_never_reaches_a_log_line`, `a_panic_is_exported_as_a_crash_span_before_the_process_goes`, …). The baked `STUDIO_OTLP_ENDPOINT` + token path has no test.
  - Old `telemetry` 6, `perf_meter` 3, `audio_health` 3: not ported by name.
  - The metric list renames everything (`monotonic_counter.engine_starts`, `gauge.processor_load_percent`, …); old names `studio.action.duration`, `studio.action.calls`, `studio.render_worker.restarts`, `session.audio.sources`, `session.audio.source_bytes` are not in it and there's no old→new table. Dashboards on the old names break silently.
  - `keep=true` tail sampling, the crash span, PERF_RECENT (512-span ring): no test.
  - REPORT "Waiting on you": the OTLP port (4318 taken on thebattleship) is undecided.
- A test would close: an old→new metric-name table checked by `every_metric_name_is_unique_and_says_its_kind`'s list.

<a id="row-83"></a>

### 83. `control/actions` (+ studio-mcp, batch ops)

**State: partly**

- Evidence:
  - `features/control/actions/{actions,action-call}`, `features/control/changes/*`. Ran on voyager: actions 18 unit (`every_action_has_one_name_and_every_bare_name_one_contract`, `bad_arguments_are_refused_naming_the_action_and_why`, `each_action_says_what_permission_it_needs`, `a_batch_is_document_edits_one_to_sixty_four_and_reads_as_sent`, …) + `tests/coverage.rs` 2 (`every_old_action_and_tool_has_one_row_and_every_covering_action_exists`, `the_coverage_table_is_up_to_date`), action-call 5, changes 3, all passed.
  - The golden check exists: `tests/coverage.rs` reads `reference/6985ad98f/actions.json` (290), `mcp-tools.json` (5 + 39), `studio-actions.json` (41). ACTION-COVERAGE.md: 342 of 375 covered, 5 missing (STUDIO_ORG_CREATE/MEMBERS/INVITE/JOIN/REMOVE), 28 not carried.
  - `apps/engine/tests/engine.rs`: `its_actions_are_tools_over_mcp`, `every_kind_of_action_is_a_tool_over_mcp`, `an_unknown_action_is_refused_by_name_and_a_refusal_names_its_contract`. Ran on voyager: 7 passed.
- Missing:
  - `the_list_registers_cleanly` with `validate()` and `probe_hostile_args()`: no port; no test runs every action with hostile arguments (`bad_arguments_are_refused_…` checks a few).
  - The check reads "ids ⊇ the golden list": the rewrite renamed every id (`TRACK_SET` → `track.*`), so the check is met only through `coverage.tsv`'s hand judgments, not by name. That reading needs the owner's yes.
  - The 28 "not carried" verdicts (ENGINE_EXT_*, STUDIO_NAVIGATE, STUDIO_HOME, 5 studio-mcp tools, …) are the coverage worker's, not the owner's.
  - The 5 STUDIO_ORG_* actions: missing (account contract; auth-client has no requests for 4 of them).
  - studio-mcp: there is no `studio-mcp` in the rewrite (no crate, no binary); its 60 tests (bridge 10, script 17, agent 5, live 1, unit 27) aren't ported; the JS `script` tool, paging (24,000 budget), jobs after 20 s, the socket search order: none.
  - No test fails on a renamed or removed MCP tool *parameter*: `coverage.rs` checks names, not the schemas in `mcp-tools.json`.
  - `just test-fixtures`: no such recipe in the rewrite's `justfile`.

<a id="row-84"></a>

### 84. `control/key-bindings` (+ REAPER key profiles, action-id table)

**State: partly**

- Evidence:
  - `features/control/key-bindings/key-profiles`: 64 `.styx` profile files (Ableton, FTS, Logic, Pro Tools, REAPER, overlays, workflows; old `reaper-input/config/config/` held 62 plus the schema and `input.styx`). Ran on voyager: key-profiles 4 (`every_embedded_profile_loads_with_bindings`, `the_default_profiles_transport_and_edit_keys`, …), key-bindings 8 (`keys_read_and_write_old_studios_notation`, `binding_is_refused_with_no_keys_or_an_action_nobody_has`, …), all passed.
  - The REAPER id table, partly: `apps/studio/src/keys.rs: reaper()` maps 40044/40042/40161/40838/40837 (transport), 40029/40030 (undo/redo), 40006/40697 (delete), 1011/1012 (zoom), 40454-40463 (screensets).
  - ACTION-SERVED.md lines 430-434: `key_bindings.*` served.
- Missing:
  - The 92 default bindings of old `keymap.styx` (normal 17, insert 1, visual 3, editor 71): removed with `architect-input` (REPORT, "Removed with `architect-input`: the vim-mode default keymap and mouse-wheel bindings"). That is the orchestrator's note, not an owner decision: needs his "not carried" or a port.
  - No test that the 537 profile bindings each resolve to the same Studio action as before; old `action_of` (daw-view-kit `keys.rs`) has about a dozen ids served in `keys.rs`, the rest return `None`.
  - No test that an unknown id stays `Unbound` and is logged.
  - The user file's place per OS (`~/Library/Application Support/FastTrackStudio/keymap.styx`, `$XDG_CONFIG_HOME/fasttrackstudio/keymap.styx`) and `$FTS_INPUT_PROFILE`: not in the rewrite.
  - Old keybinds 2 tests: not ported by name.
- A test would close: a table test over every binding in the five profiles: the old `action_of`/keybinds resolution (dumped once from `6985ad98f`) against the new.

<a id="row-85"></a>

### 85. `control/control-surfaces` (+ Kontrol)

**State: partly**

- Evidence:
  - `features/control/control-surfaces/mackie-control` is the old `control-surfaces` crate moved (same files, `config/xtouch.zones.styx` unchanged, `bin/zon2styx`), with codec tests added: `mcu.rs` `fader_roundtrip`, `fader_touch`, `vpot_sign_magnitude`, `buttons_decode_and_leds_roundtrip`, `lcd_layout`, `strip_colors`, `pan_ring`, `a_strips_levels_become_its_meter_value`; `zones.rs` `builtin_zones_compile`, `converted_csi_official_zones_compile`, `modifier_bindings_and_fallback`, …; `taper.rs`, `shadow.rs`, `navigator.rs`. Ran on voyager: mackie-control 24, surface-host 1 + `tests/mackie.rs` 7 (`moving_fader_1_sets_the_volume_of_the_track_banked_there`, `a_volume_changed_elsewhere_moves_the_motor_fader_once`, …), control-surface 10, all passed.
  - ACTION-SERVED.md lines 435-440: `control_surface.*` served.
- Missing:
  - "The zone file parses to the same bindings": `builtin_zones_compile` spot-checks two bindings; nothing compares every (zone, widget, modifier) → action with what the old parser gave.
  - Codec coverage is by message family (fader, touch, V-Pot, buttons/LEDs, LCD, colour); no test enumerates every message in Appendix C §6.
  - `FTS_CSI_ZONES` override: no test.
  - Kontrol (named in the row): nothing found in the rewrite.
- A test would close: dump every binding of `xtouch.zones.styx` from the old parser at `6985ad98f` into a fixture, compare with `ZoneSet::builtin()`.

<a id="row-86"></a>

### 86. `control/extensions`

**State: partly**

- Evidence:
  - Permissions over the action surface exist: `actions/src/tests.rs: each_action_says_what_permission_it_needs`, `session/src/tests.rs: what_each_role_may_do` (ran on voyager: actions 18, session 16 passed).
- Missing:
  - No out-of-process extension surface: nothing in the rewrite speaks `fts.session` (DAW_READ/WRITE/STRUCTURE) to a third-party process, and no grants per extension.
  - ENGINE_EXT_DEV/_END/_LIST/_USE are "not carried: the old engine's out-of-process extensions" in `coverage.tsv`: the coverage worker's judgment. If the owner agrees, this row becomes "not carried"; until then, nothing of the `daw.edit` algorithm providers over a process boundary exists.
  - No test of a grant refusing a DAW_WRITE from an extension without one.

<a id="row-87"></a>

### 87. `ui/kit`

**State: partly**

- Evidence:
  - `features/ui/kit/theme`: old `daw-theme`'s tests 29/29 by name (`unknown_tokens_and_pages_fail_and_missing_ones_fall_back`, `a_repo_installs_pinned_to_its_commit`, `a_change_an_addition_and_a_removal_are_each_seen_once`, …). Ran on voyager: theme 46 + `tests/packs.rs` 1 passed.
  - Other kit crates with tests: `dock` 20, `timeline-editing` 98, `face` 5, `dock-model` 2, `fts-audio-ui` 3 (counted, not run by me).
- Missing:
  - `daw-view-kit` 28: 0/28 by name (`no_control_bypasses_the_action_list`, `every_surface_takes_each_ask_once`, `a_pack_loads_and_reloads_when_its_file_changes`, the frame-cost ones, the plan-patching ones). Say which subjects survive; port those.
  - `daw-view-tools` 8: 0/8 (`every_shot_renders_and_renders_the_same_bytes_twice`, `a_window_brings_its_actions_and_they_fall_disabled_when_it_goes`, …). The showcase tooling may replace some; not mapped.
  - `fts-audio-ui` (b79^) 118: 0/118 by name; the crate has 3 new tests.
  - `preset-browser` (b79^) 41: 0/41; `features/engine/plugin-hosting/preset-browser` has no tests.
  - No "what it draws" test per widget state.
  - Frame-cost bench baseline in PERF.md (screens §2.1): not checked.

<a id="row-88"></a>

### 88. `ui/navigator`

**State: partly**

- Evidence:
  - The song progress bar lives in `features/project/transport/progress-view-model` (no `features/ui/navigator`). Tap to seek as pure functions: `seek_to_section`, `seek_to_bar`, tested by `a_tap_on_a_section_seeks_to_its_start`, `a_tap_on_a_bar_seeks_to_where_it_starts`. Ran on voyager: 22 passed. Wired in `progress-view/src/lib.rs:205` and `:373`.
  - `apps/studio/tests/progress.rs: playing_a_second_re_renders_the_progress_bars_leaves_and_nothing_else`.
- Missing:
  - No test that a tap on the bar in a window reaches `transport.seek` and moves the engine's playhead (the ruler has one: `gestures.rs: a_click_on_the_ruler_moves_the_engines_playhead`).
  - The check says "maps x to time"; the new bar maps a tapped section or bar, not an x position. Fine if that's the design; it should be written down.
- A test would close: the window-level tap → engine playhead test, copied from the ruler's.

<a id="row-89"></a>

### 89. `ui/performer`

**State: not started**

- Evidence: nothing named performer screen in the rewrite. `features/music/lyrics/lyrics-view` (4 tests, ran on voyager: 4 passed) draws the lyric lines and the confidence monitor, which is row-adjacent but not the performer screen (old `studio-panels/performer.rs`, app-shell `PerformerScreen` mount and 22 perform-panel handlers). `features/setlists/performing/set-performance`'s `Performer` is the set player, not a screen.
- If the owner's "most of the screens and tools still in old Studio are not ported: a better version gets built instead" (REPORT, 2026-12-02) is read as covering it, the state is "rebuilt new: not started"; either way nothing exists.
- Missing:
  - A performer screen, and a test that it draws the same lines for a given position.

<a id="row-90"></a>

### 90. `apps/engine`

**State: partly**

- Evidence:
  - `apps/engine`: `tests/engine.rs` (`it_plays_seeks_and_renders_a_click_on_the_beat_and_meters_every_processor`, `its_actions_are_tools_over_mcp`, `a_project_opened_and_the_same_project_built_by_actions_render_the_same`, `a_reaper_project_opens_says_what_it_didnt_carry_and_renders_the_whole_song`, `a_session_saved_edited_as_text_and_reopened_renders_the_edit_and_undo_takes_it_back`, …) and `tests/helpers.rs` 2. Ran on voyager: 7 + 2 passed. This covers old `engine_headless` (`a_headless_engine_is_driven_through_its_action_list`).
  - Old `live` 7 (the hand-over): `set-performance` `with_roll_on_the_next_song_takes_over_on_the_frame_the_first_ends`, `a_segue_rolls_on_even_with_roll_on_off`, `stopping_calls_off_the_hand_over_and_closing_closes`. Ran on voyager: set-performance 16 + 1 passed.
  - `apps/studio-engine/tests/reference.rs: every_reference_session_nulls_against_the_old_engine` (`#[ignore]`, needs the renders on thebattleship; REPORT gives plain 7/7, prepared 4/7, as-opened 0/7).
- Missing:
  - The fixture harness against the new binary: no `just test-fixtures`; old daw-extension fixtures (12 test modules) not ported; `just reference` needs thebattleship's renders, so it can't run here.
  - Old `view_link` 1 (`a_window_on_the_in_memory_link_gets_the_set_waves_lanes_overlay_and_controls`): the window link is replaced, with no owner word dropping it.
  - The launcher behaviours: attach or spawn, `--stop`, `--status`, `--reopen` from `last-open.json`, the engine registry `<config>/fts/engines/studio-<pid>.json`, replacing an engine of another build: no test. **Since the walk** (`rw/two-processes`, `0489f8ca`): the rewrite's launcher is per session folder, not per engine. `studio <folder>` hosts it and takes `.session-host` (its pid and socket, taken whole once the relay listens, live while the socket answers, as old Studio checked liveness: a connect, never a pid). `studio` on a folder hosted already joins it as a second window process (its engine silent, the pass from the ticket); a lock left by a dead host is taken over. Closing the host closes the session: every joined window is told and exits; hosting isn't handed on (old Studio didn't either). Tested: `apps/studio/tests/two_processes.rs` (2, below in G4) and `socket-carrier` `tests/door.rs` (`a_second_studio_on_a_hosted_folder_joins_the_host`, `a_stale_lock_from_a_dead_host_is_taken_over`, `a_torn_lock_is_stale_too`). Still not built: `--stop`, `--status`, `--reopen`, the engine registry, replacing another build.
  - The MCP door's address and discovery (127.0.0.1:47811, `FTS_MCP_*`, `session-mcp.json`, refusing browser origins): no test.

<a id="row-91"></a>

### 91. `apps/studio` (+ screens host, org/setlist/song screens)

**State: partly**

- Evidence:
  - `apps/studio/tests`: `app.rs` (`the_app_opens_a_session_folder_made_by_actions_and_plays_it`, `the_app_opens_a_reaper_project_and_plays_it`, `a_refused_action_is_said_on_the_window_and_changes_nothing`), `layout.rs` 10 (screensets), `library.rs` 3, `keys.rs` 5, `gestures.rs` 8, `together.rs` 6, `midi_editor.rs` 4, `seeing.rs` 3, `recording_together.rs` 1, `two_studios.rs` 1, `rerenders.rs` 2, `progress.rs` 1, `showcase.rs` 3 (1 ignored: the long renders). Ran on voyager: `app` 3, `together` 6, `midi_editor` 4, `two_studios` 1 passed (the rest counted, not run).
  - STUDIO_* in coverage.tsv: of 41, 26 covered, 5 missing, 10 not carried.
- Missing:
  - The app opening the golden template: no app test (the template is applied in `studio-engine/tests/prepare.rs` at engine level).
  - "Every pane in `hosted.rs` opens": the old pane list is replaced by screensets; with the owner's 2026-12-02 decision ("most of the screens … not ported: a better version gets built instead") the check needs rewriting against the screensets that ship.
  - STUDIO_ORG_CREATE/MEMBERS/INVITE/JOIN/REMOVE: missing (account contract).
  - The 10 "not carried" STUDIO_* (NAVIGATE, ROUTE, FIRST_RUN, ARRANGEMENT, SESSION_CLOSE, HOME, LAUNCHER_WINDOW, RIG_WINDOW, SESSION_VIEW, ENGINE) are the coverage worker's verdicts, not the owner's.
  - Old `tests/it` (first_run, org_create, org_invites, setlists, web_boot, web_room): none ported by name.
  - CLI `--version`, `--crash-test`, `--join <link>`; the control socket `studio.sock`; Luau SCRIPT_RUN; app-shell `shot`: no test.
  - REPORT: "macOS: builds, its tests pass, it ran; nobody has looked at what it draws."

<a id="row-92"></a>

### 92. `apps/studio-web` (the engine in the page)

**State: not started**

- Evidence: no `wasm32` target, AudioWorklet or `web_boot` anywhere in `apps/` or `features/` (only `wasm32` cfgs inside a few dsp and widget crates). PARITY's "Needs: keep or drop (table 4)" has no owner answer in REPORT.md.
- Missing:
  - The owner's keep-or-drop.
  - If kept: the engine in a page with an AudioWorklet, and `web_boot` (multitrack-click plays in the page).

<a id="row-93"></a>

### 93. `apps/kf` (+ chart-import)

**State: partly**

- Evidence:
  - `apps/kf`: old `xtask/kf` tests 24/24 by name (`parses_setlists`, `matches_reaper_payloads`, `svg_follow_marks_each_bar_with_its_time`, …) plus `tests/starts.rs` 3 (`parse_prints_the_chart_structure`, `svg_renders_the_chart`, `a_bad_command_fails`). Ran on voyager: 22 + 3 passed.
- Missing:
  - chart-import's 3 tests: 0/3 (`a_setlist_names_its_songs_not_its_comments`, `the_first_folder_with_a_match_decides_and_differing_copies_are_ambiguous`, `titles_match_without_case_punctuation_or_track_number`); no chart-import subcommand found in `apps/kf`.
  - "Each subcommand runs on the fixtures": only `parse` and `svg` are run by a test, out of 30+ (pdf, png, render, gallery, musicxml, chordsheet, docs, sync, karaoke, lyrics-*, voices, transcribe, guide-chart, bench, models, score, parts, book, pdf-score, orchestrate, session).
  - `.rpp` export waits for the REAPER reader (PARITY row note).
- A test would close: a `tests/starts.rs` case per subcommand on `features/music` fixtures (each exits 0 and writes its output).

<a id="row-94"></a>

### 94. `apps/keyflow-lsp`

**State: partly**

- Evidence: `apps/keyflow-lsp` (old `keyflow-lang/src/bin/keyflow-lsp.rs`, no old tests). `tests/starts.rs: it_answers_initialize_and_exits_when_stdin_closes`. Ran on voyager: 1 passed.
- Missing:
  - Diagnostics on the keyflow fixtures equal to the old LSP's: no golden of the old diagnostics, no test.
- A test would close: run the old binary once on each fixture `.kf`, commit its `publishDiagnostics`, compare.

<a id="g1"></a>

### G1

**State: partly**

- Evidence:
  - `reference/6985ad98f/actions.json` (2.6 MB; 290 actions with descriptions and `takes`/`gives` JSON Schemas, gathered from `daw-extension --engine` at `6985ad98f` over MCP `actions` + `describe`), `mcp-tools.json` (engine 5 tools, studio-mcp 39 tools with `inputSchema` and its instructions), `studio-actions.json` (41 STUDIO_*). Committed in `d5602e44` ("reference: the old engine's renders and golden lists"); `reference/6985ad98f/README.md` §"The golden lists (G1)" says how.
  - Rows 83 and 91 check against them: `features/control/actions/actions/tests/coverage.rs` (`every_old_action_and_tool_has_one_row_and_every_covering_action_exists`, `the_coverage_table_is_up_to_date`). Ran on voyager: 2 passed.
- Missing:
  - The 39 studio-mcp tools' schemas are studio-mcp's built-in ones, not the ones the app describes at run time: README: "Capturing the described schemas needs the desktop app running, which was out of scope here."
  - 26 ids of Appendix B aren't in the headless engine's list (REAPER extension `DAW_*` 10, rig/tone 7, `DRUMS_SAMPLES*`, `IGNITION_SESSION_*`, `AUTO_CROSSFADE`, test-only ones): never captured from the app that has them.
  - Nothing fails on a renamed or removed parameter: `coverage.rs` checks names only, not the schemas (screens §2.2: "CI fails on a removed or renamed name or parameter").
  - Screens.md speaks of "about 580" action names; the golden has 290 engine + 41 app. Whether the rest exist (registered with a song open, or by the app) is unchecked.

<a id="g4"></a>

### G4

- **Since** (`rw/joiner`, `92a3c0f4`): the joined window found none of the session's media (on Linux it logged "there's no file at Media/click.wav"): an engine learns its folder only by opening one, and a joined engine opens none. It is now told the host's folder by the launcher (`Engine::use_media_of`); two processes building one file's peaks each write a partial file of their own. G4 asserts it: both windows hold all three files' waveforms, the second's fingerprint of every peak equal to the host's (fails without the fix). A joiner on another machine will need the media itself: the host serving its files (or a proxy, as old Studio's media streaming did) over the session's carrier, not built.

**State: partly** (one run built; done once it passes on Linux at the merge, with the `rewrite` commit)

- **Since the walk** (`rw/two-processes`, `0489f8ca`): **G4 is one run of two real processes**, `apps/studio/tests/two_processes.rs: two_studio_processes_open_r1_play_it_edit_together_and_close_cleanly`:
  - R1 (`multitrack-click.RPP`, its media written as `fixture.toml` says) made a session folder;
  - `studio <folder> --drive --null` hosts it and plays through the null device: the playhead passes 0.5 s, the transport bar shows it playing, the device's clock ran (at least 24,000 frames) and its loudest sample is above 0.05;
  - a second `studio <folder> --drive` joins it through the launcher (it finds the lock, comes in through the socket's door with the ticket's pass) and shows R1's three tracks;
  - a fader moved in the host shows in the second window, an item moved in the second window shows in the host, and the host is still playing;
  - the host stops and quits; the joined window is told the host stopped and ends; both exit 0;
  - the folder reopens with both edits; no lock, socket or ticket is left.
  - Each process is driven over stdin and stdout (`studio --drive`, `apps/studio/src/drive.rs`); every wait is on an answer, bounded; nothing sleeps. Children run with telemetry off and their own home and runtime folders.
  - Also `a_folder_left_locked_by_a_host_that_died_is_hosted_again`.
  - Ran on voyager (macOS): 2 passed, about a second; the main test 5 times in a row, all passed. Not yet run on Linux.

- Evidence:
  - `apps/studio/tests/app.rs: the_app_opens_a_reaper_project_and_plays_it` opens R1's `reference/6985ad98f/sessions/multitrack-click/multitrack-click.RPP` in an engine, opens a window, checks the three tracks and the Intro/Verse 1/Chorus 1 regions are on screen, plays through the window's transport action, renders 96,000 frames offline and checks the graph's meter ran blocks.
  - Two people: `together.rs: an_edit_in_one_appears_in_the_other_and_in_the_engine`, `midi_editor.rs: a_note_one_person_adds_arrives_in_the_others_editor` (a window each), `two_studios.rs: two_studios_share_one_project_over_loopback` (two engines, real sockets).
  - Ran on voyager: `cargo test -p studio --test app --test together --test midi_editor --test two_studios`: 3, 6, 4, 1 passed.
- Missing:
  - It isn't one run: open the R1 fixture, play, open a second window, edit in one, see it in the other. Those are separate tests on separate projects (the two-window ones build their own song).
  - The playhead advancing isn't asserted: `play_and_check_meters` asserts the bar's `playing` equals the engine's (both false would pass) and that blocks ran. REPORT's open bug ("about 1 in 20 transport actions sent to a fresh offline engine never apply") is why.
  - "Audio leaves the null device": the test renders offline (`render_wav`), not through a device; no check the audio is non-silent.
  - The engine and the app are in one test process, not started as the `engine` and `studio` programs.
- A test would close: one test in `apps/studio/tests/app.rs` that opens multitrack-click.RPP, plays through the null device for 1 s, asserts the playhead > 0.9 s and a non-zero peak on the device's output, opens a second window, renames a track in one and finds it in the other's HTML.

<a id="g6"></a>

### G6

**State: done (at `1dcad37`; re-run at the swap)**

- Evidence: `git -C /Volumes/dev-drive/studio/main log --oneline 6985ad98f..origin/main` (origin/main is `1dcad370e`, last fetched 2026-11-30, the commit PARITY names): one commit, `1dcad370e fix(ci): main's Gates pass again — desktop.yml's Nix and no-captures changes made in its generator (#828)`, touching only `.github/workflows/desktop.yml`, `xtask/workflows/src/{desktop,steps,testflight}.rs` and a change file. That is PARITY table 2's "xtask/workflows (CI generator)" row (not carried, replaced by step 0's CI). No new behaviour.
- Caveats (not gaps in the check as written):
  - I did not fetch (brief), so a GitHub `main` newer than `1dcad37` would not show; REPORT (2026-12-01) still says GitHub `main` is at `1dcad37`.
  - The old checkout's current branch `feat/no-issue-ignition-recital-show` has an unpushed commit `f2941105a` (Nov 30) with new behaviour (Ignition screenset, runtime screensets, tower lamps in colour, Out of the Black programmed from its stems; 45 files, lighting viz, daslight, show triggers). Not on `main`, so outside G6 today; if it merges, G6 has to be redone and rows 74, 76, 77 looked at.

Tally: done 0, partly 15, not started 2, not carried 0, rebuilt new 0 (rows 78-94; gate items: G1 partly, G4 partly, G6 done)
