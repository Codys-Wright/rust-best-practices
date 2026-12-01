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
  - Render-ahead is not built: `features/engine/render-ahead/render-ahead` holds only the setting and `LiveTracks`, with no ahead thread.
  - Tracks are not scheduled across threads, so there is no one-thread against many-thread null.
  - Plug-ins don't sleep on silence, so nothing tests that a slept plug-in nulls against one always running.
  - No EBU Tech 3341 loudness test (`rg 3341` finds nothing).
  - No `render_bench` on drum-kit at 128 frames with p99 ≤ old × 1.1.
  - Reference sets (REPORT.md): plain 7/7, prepared 4/7, as opened 0/7.
- A test would close: port `pdc_tests.rs: a_plugin_is_told_the_song_time_of_the_audio_it_is_handed` against a `test-plugins` CLAP.

<a id="row-26"></a>

### 26. `engine/devices` (+ settings view, MIDI monitor)

**State: partly**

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
