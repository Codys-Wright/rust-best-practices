# Parity: project, engine, session, items (engine side), apps

What the swap is gated on for one slice of old Studio. Every behaviour listed here must still work in the rewrite, or be written down as dropped on purpose.

- **Old code:** `FastTrackStudio/studio` at `6985ad98f` (`/run/media/Development/studio/main`, read only). Nothing was built or run in it.
- **Slice:** `crates/studio-engine/{daw,engine,extensions,web,vendor}`, `crates/studio-core/{proto,session,util}`, `apps/studio`, `xtask/`, `Justfile`, `boundaries.toml`, `.github/workflows`.
- **Counting:** every number comes from `proposals/studio/count.py`. Per-feature numbers come from the same counter applied file by file, with each file assigned to one feature by path (Appendix A has the script). Anything inferred rather than read is marked *(inferred)*.

## 0. Totals

```
python3 proposals/studio/count.py --total \
  crates/studio-engine/daw crates/studio-engine/engine crates/studio-engine/extensions \
  crates/studio-engine/web crates/studio-engine/vendor crates/studio-core/proto \
  crates/studio-core/session crates/studio-core/util apps/studio xtask
```

| dir | code | test | tests | total |
|---|---|---|---|---|
| crates/studio-engine/daw | 63,237 | 10,809 | 260 | 100,149 |
| crates/studio-engine/engine | 100,950 | 15,125 | 382 | 148,092 |
| crates/studio-engine/extensions | 3,823 | 7,380 | 52 | 13,733 |
| crates/studio-engine/web | 1,827 | 0 | 0 | 2,598 |
| crates/studio-engine/vendor | 2,354 | 87 | 2 | 2,874 |
| crates/studio-core/proto | 40,608 | 2,416 | 131 | 63,184 |
| crates/studio-core/session | 21,148 | 11,354 | 317 | 43,461 |
| crates/studio-core/util | 2,375 | 688 | 32 | 4,119 |
| apps/studio | 26,367 | 8,456 | 203 | 41,467 |
| xtask | 19,319 | 579 | 29 | 23,396 |
| **TOTAL** | **282,008** | **56,894** | **1,408** | **443,073** |

- **68 crates** (one `Cargo.toml` with a `[package]` each). All 68 are workspace members.
- The code column of the crate table (§1) sums to **282,008**, the same as `--total` above. The per-feature apportioning (Appendix A) also sums to 282,008.
- **1,408 test functions**, but a test count overstates protection. About 40 of them return early, and pass, when a machine-local file or plug-in is missing (§5).

---

## 1. Crate table

Columns:
- **code / test / tests**: from `count.py`.
- **Goes to**: where the code lands in the plan.
- **Verdict**:
  - *port*: move the code and keep its tests.
  - *rewrite*: write it new with the old code open.
  - *new skeleton*: the plan's contracts replace it.
  - *not ported*: it doesn't come across, with the reason.
- **Users**: how many workspace manifests depend on the crate (normal, dev or build).

### crates/studio-engine/daw (13 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| daw/allocator (`daw-allocator`) | 461 | 0 | 0 | An allocator for REAPER extensions that moves frees off REAPER's audio thread | — | **not ported**: REAPER-only. Its one user is `daw-bridge` (REAPER). The no-allocation idea survives as standalone's counting allocator |
| daw/audio (`audio`) | 3,701 | 90 | 0 | Sound-card I/O: cpal, PipeWire, JACK, CoreAudio and iOS duplex backends, monitor, RT priority, PipeWire tuning. Also holds the REAPER fts-audio rule table | `features/engine/devices/audio-device` | **port** `src/io/` (3.2k). **Not ported:** `src/proto/` (445 lines, REAPER VST rule table) |
| daw/audio-graph (`daw-audio-graph`) | 16 | 0 | 0 | One 67-line `AudioNode` trait | — | **not ported**: dead. 0 users in any manifest; the real graph is standalone `audio_engine/render` |
| daw/audio/sample (`fts-sample`) | 5,689 | 237 | 7 | Audio files: probe, decode (wav/flac/ogg/mp3/aac), mmap PCM, WAV write, preload RAM budget, sparse files; plus the `.signalpack` engine | `features/project/media/media-store`. The `.signalpack` engine (cache/stream, ~3.9k) goes to `features/instruments/sampler/sampler-core` (signal worker) | **port** |
| daw/clap-ext (`daw-clap-ext`) | 1,646 | 902 | 16 | FTS CLAP extensions (host-actions, host-events, signal, signal-revisions, host-automation, host-timeline): a C header plus Rust host and plug-in halves | `features/engine/plugin-hosting` (no crate named in the plan; see §4) | **port** (C ABI, versioned stream) |
| daw/control (`daw-control`) | 6,566 | 54 | 4 | A reaper-rs-style async client handle tree over daw-proto, plus REAPER action/toolbar/screenset/dock clients | — | **not ported**: the plan deletes it ("Service traits live in the contracts"). 22 users, all of which are rewritten |
| daw/daw (`daw`) | 142 | 0 | 0 | Facade that re-exports control, proto, standalone and module; `daw::get()` global | — | **not ported**: facade, deleted by the plan. 51 users |
| daw/midi (`midi`) | 3,527 | 51 | 0 | MIDI event codec, RPC port traits, process-wide hub, PipeWire/CoreMIDI/WebMIDI/midir backends, drum-map converter | `foundation/midi` (event.rs, number.rs, raw.rs, note.rs); `features/engine/devices/midi-device` (backends, hub, hot-plug); drum converter → no folder (§4) | **port** |
| daw/plugin-host (`signal-plugin-host`) | 281 | 136 | 0 | Signal's wrapper over `PluginInstance`; plug-in scanning and standard folders | `features/engine/plugin-hosting/clap-host` (scan, folders) | **port** the scan; the wrapper itself is not needed |
| daw/standalone (`daw-standalone`) | 36,590 | 9,004 | 223 | The whole in-process engine: project state, every daw-proto service, render graph, PDC, render-ahead, CLAP/VST3 hosting, recording, RPP/.session load and save, peaks, media bay, sync | Split by module across 15 features: see §1a | **rewrite** the orchestration; **port** the render graph, PDC, ahead, stretch render, capture, peaks, loader and plug-in hosts |
| daw/sync (`daw-sync`) | 3,772 | 0 | 0 | Event replication of DAW state between peers (TCP mesh, echo suppression, conflict policy) plus an Ableton Link adapter | `link/` (515) → `features/session/transport-link` (to add) | **not ported**, apart from Link: replaced by document sync. Users are `daw-bridge` (REAPER) and `engine-domain` (`reaper` feature). 0 tests |
| daw/test-macro (`daw-test-macro`) | 161 | 0 | 2 | `#[reaper_test]` proc macro | — | **not ported**: REAPER. Its 2 "tests" are doc text |
| daw/transport-sync (`daw-transport-sync`) | 685 | 335 | 8 | Keeps several machines' transports sample-aligned: clock estimate, drift controller, follower, torn-free snapshot | `features/session/transport-link` (to add) | **port** (pure maths, 8 tests). `session/src/sync` holds a verbatim copy; keep one |

### crates/studio-engine/engine (11 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| engine-collab | 2,665 | 0 | 0 | The live set over iroh (tickets, shared transport, 33 ms tick, lock), org rooms, AGENT_* actions | `session/sync`, `session/rooms` (to add), `control/actions` (to add) | **rewrite**; 0 tests today |
| engine-core | 8,304 | 2,043 | 79 | The project file (Turso + Loro), undo groups, journal, history, checkpoints, backups, autosave, open/set, prepare (RPP → session), loudness analysis, audio-device setting, render-ahead setting, telemetry, drum-kit reading | document (project_file, journal, history, safety_net, backup, autosave); `engine/graph` meter (measure/analysis, 377); import (prepare); `engine/devices` (audio_device); `session/telemetry`; editing-tools (kit, hit_index, drum_reference, fundamental) | **rewrite** document and open; **port** measure/analysis and the drum readers |
| engine-domain | 16,608 | 1,275 | 7 | REAPER-era domain: SetlistService, songs, vault sync, the guide generator (click/count/cue MIDI, portable guide engine, TTS cues), keyflow chart → markers/tempo, key track, colours, modes, track manager | `items/chord-charts` guide-player (guide/, 3.5k) and chart apply (keyflow/, 2.0k), music worker; key → no folder (§4) | **not ported**: setlist/song/vault_sync (8.2k, app-shell or REAPER) and colour/modes/track_manager/guitar_grow (REAPER). **Port** guide/ and keyflow/ |
| engine-edit | 19,075 | 1,372 | 53 | Hit detection and editing, drum editing (place/stretch/quantize/apply/revert), comping, takes ranking, item edits, growing tracks, per-track marks, vocal leveler, song key | editing-tools (to add) for most; `items/shared` (item_actions); markers (track_regions); recording (take_rank); vocal-leveling and key → no folder | **port** the algorithms; **rewrite** the action wiring |
| engine-host | 9,664 | 620 | 12 | The legacy "Session" Dioxus/Blitz GUI binary (`engine-host`) with `--engine` / `--session-engine` modes and a CLI behind a feature nothing enables | — | **not ported**. 0 manifest users. The binary is still packaged by nix (`packages.engine-host`), but its engine modes duplicate `daw-extension --engine` and its `cli` module is unreachable *(inferred: feature `cli` is in no default and nothing enables it)*. Behaviours it alone has are listed in §4 |
| engine-listen | 8,992 | 2,162 | 52 | LISTEN (agent listening at any point of a track), MIX_MEASURE, MIX_RENDER, the partial-render cache, the crash-isolated render worker, phase alignment, audio health, perf meter | render (to add); `engine/graph` (live taps); `dsp/analysis` (align); `session/telemetry` (audio_health, perf_meter); signal_offline → instruments | **port** (renders, measure, align); **rewrite** the worker wiring |
| engine-mix | 11,391 | 2,479 | 50 | FX/automation/sends actions, mix state, snapshots, variants with loudness match, MIX_EXPORT (.RPP), the CLAP host's FTS extensions, Signal kit/rig actions, edit-algorithm extensions | fx-chain, automation, routing, mixer; mix snapshots → no folder; `engine/plugin-hosting` (clap_host/); import (mix_export); signal/rig → instruments (other worker); algorithms → editing-tools | **rewrite** the actions; **port** snapshot/variant logic and clap_host |
| engine-project | 4,919 | 993 | 45 | New sessions (scratch / stems folder / .RPP), recent list, alternatives, prepare (proxies, peaks, reference bounce), setlist download, streaming a remote song, Ableton show split | document (session_new, projects); media (song_prep); import (RPP, stems); Ableton → no folder; setlists/streaming → app-shell or media-streaming (no folder) | **rewrite** |
| engine-runtime | 7,322 | 1,163 | 44 | Window-shared half (`client/`), engine find/spawn/attach, song streaming from share links, reference playback, guide instrument, web audio, rig files | apps (engine link); media-streaming (no folder); `items/chord-charts` (guide_instrument); `client/` (4.0k) → screens (views worker) / app-shell; web_audio, rig_files → not ported | **rewrite** |
| engine-sync | 4,186 | 1,073 | 11 | The bridge between the live Loro doc and the engine's ProjectState: read/apply whole, one bridge per project, id maps, media root, blobs, undo | `features/project/document/project-document` | **rewrite**: the document *is* the project in the plan, so the bridge disappears. Its rules (id maps, media root, one writer) and its 11 tests' claims stay |
| studio-engine | 7,824 | 1,945 | 29 | The assembly: the Action List (~290 ids), MCP server, EngineView host, engine_host (socket, WebSocket, gate), live roll-on, record, timeline/POI/page actions, web engine, 9 bins | `apps/studio-engine` (assembly), `apps/engine` (binary), control/actions, `session/carriers` (gate); web_engine → not ported; bins → tools (§1c) | **rewrite** |

### crates/studio-engine/extensions, web, vendor (7 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| extensions/daw (`daw-extension`) | 1,653 | 6,410 | 44 | **The engine binary today**. Bare `daw-extension` is a launcher; it also takes `--engine`, `--stop`, `--status`, `--render-worker`. Provides the fts.session service, DAW_* actions, the session doc per song, the chart, the deck. Holds the fixture, Unbreakable and room test harnesses | `apps/engine` (binary) plus document (session_doc); `items/chord-charts` (chart); `session/transport-link` (lead/deck) | **rewrite** the code; **port the test harnesses** (§2, §3) |
| extensions/pitch (`pitch-ext`) | 276 | 107 | 1 | Process extension `fts-pitch`: analyze, correct to scale, render span | — | **not ported**: 0 users, not bundled by Just, scripts or CI; workspace-only build |
| extensions/rhythm (`rhythm-ext`) | 439 | 197 | 1 | Process extension `fts-rhythm`, provides `daw.edit` (RHYTHM_PLACE, PLAN) | editing-tools (as the in-process planner) *(inferred)* | **not ported** as a binary: 0 users, not bundled. But DRUMS_PLAN asks a `daw.edit` provider and falls back to "built-in" after 20 s, so the planner it names must exist in editing-tools |
| extensions/rig (`rig-extension`) | 765 | 445 | 2 | Signal's rig engine process (54 STUDIO_RIG_* actions); bundled | instruments (signal worker) | moved to another worker's area |
| extensions/tempo-map (`studio-tempo-map`) | 690 | 221 | 4 | Process extension: tempo map from stems (analyse, candidates, apply) | — | **not ported**: 0 users, not bundled. Behaviour noted in §4 |
| web/worklet (`web-audio-worklet`) | 1,827 | 0 | 0 | Browser AudioWorklet cdylib for guitar and keys rigs | — | **not ported**: 0 users; no wasm build recipe in Justfile, scripts or CI *(the docs name `just keys-worklet-wasm`, which no longer exists)* |
| vendor/cbx (`chatterbox-rs`) | 2,354 | 87 | 2 | Chatterbox TTS on ONNX Runtime (bins `cbx`, `chatterbox-onnx`) | `items/chord-charts` guide (spoken cues), music worker | **port** as a vendored library |

### crates/studio-core/proto (12 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| daw-edit | 637 | 153 | 10 | Edit-algorithm wire contract `daw.edit` 0.3.2 (PLACE, PLAN), JSON | editing-tools contract | **port** (versioned wire; old payloads must read) |
| daw-module | 154 | 0 | 0 | DawModule/ActionDef/PanelDef for REAPER-hosted modules | — | **not ported**: users are the `daw` facade and REAPER crates |
| daw-proto | 10,504 | 1,102 | 58 | Every DAW contract in one crate: 43 rpc service traits, events, errors, batch ops | The 13 project contracts (§1b). REAPER-only modules (~1.0k) not ported | **new skeleton**; its 58 tests' claims are ported (§2) |
| daw-timeline | 340 | 238 | 22 | Playhead glide, edit cursor, locate, stop mode, selection, clipboard (pure) | transport (cursor/locate/stop mode) plus `timeline-view` (selection, clipboard; views worker) | **port** (22 tests) |
| daw-view | 11,053 | 591 | 26 | The EngineView protocol (14 calls, 10 streams, 75-variant `Edit`) plus about 20 modules of window-side global state | view.rs → the engine↔screens link (apps); song model, lanes, zoom, overlays → `timeline-view` (views worker); `Edit` dissolves into the contracts' actions | **rewrite** |
| dock-model | 1,155 | 49 | 2 | Studio's dock: dockspace, screensets, DockIntent | app-shell repo | moved |
| ignition-daw-proto | 315 | 220 | 10 | Musical time for lighting (bars, tempo map, sections) | `lighting/shows`, lighting worker; should consume `tempo-map` | moved to another worker |
| ignition-proto | 224 | 63 | 3 | Patch, fixture and DMX vocabulary | `lighting/fixtures`, lighting worker | moved to another worker |
| signal-content-proto | 85 | 0 | 0 | Content transfer for rig files | instruments, signal worker | moved to another worker |
| signal-proto | 13,183 | 0 | 0 | Signal's rig domain model and services | instruments, signal worker | moved to another worker |
| signal-rigs-proto | 487 | 0 | 0 | RigCore and RigPerform (48 methods) live-rig contract | instruments, signal worker | moved to another worker |
| studio-proto | 2,471 | 0 | 0 | SetlistService (45 methods), SongService, mode service, action traits (key, guide, keyflow, track templates…) | app-shell (setlists, songs, modes) | **not ported here**. Key and guide behaviours are in §4. 0 tests |

### crates/studio-core/session (9 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| ignition-session | 360 | 257 | 6 | Lighting cue lists as lanes and items of the session doc | `items/lighting-cues/lighting-cue-item-document` | **port** |
| keyflow-session | 2,202 | 1,451 | 40 | A chart in the session doc: text plus typed lanes (schema 2), one-time `.kf` import | `items/chord-charts/chord-chart-item-document` | **port** |
| live-doc | 1,647 | 406 | 15 | Loro doc sync over vox (DocSync, DocPresence), shallow seeding, 16 MiB frames, presence | `session/sync` (session) plus `session/carriers` | **port** |
| room | 1,232 | 793 | 23 | An org's lasting room: record file, live doc, presence, iroh host/peer, pass gate | `session/rooms` (to add) | **port** |
| session (`session`, alias `fts-session`) | 6,454 | 2,890 | 71 | The session primitive: Loro doc `fts.session` schema 1, ARCHDOC file format, fts.session service, presence, clock/drift/follower, leader | doc, file, service → document (`document-kit`); presence → `session/sync` + `foundation/presence`; sync/lead → `session/transport-link`; tempo → tempo | **port** |
| session-format | 3,109 | 3,678 | 124 | Project file, three generations: Styx folder `.session/`, Turso store `.session`, browser SQLite reader | document | **port** the Turso store and the reader; the Styx folder only as a reader (§4) |
| session-sync | 4,543 | 799 | 28 | The engine project as one Loro doc (schema 4): reconcile, diff, crop, drift, relay, hold, shared transport, net lanes | document (schema) plus `session/sync` (relay, hold, drift) plus `transport-link` | **rewrite** the schema as project-document, which **must read schema-4 docs**; **port** relay/drift/hold |
| song | 486 | 472 | 0 | Markdown-frontmatter song folder (`song.md`) | — | **not ported**: dead. 0 users, 0 tests, nothing reads `song.md`. Its examples are migrations |
| song-file | 1,115 | 608 | 10 | One-file song `<Title>.session` (store plus session part); `song-file convert/new/inspect` CLI | document (one-file song), tools (converter) | **port** |

### crates/studio-core/util (5 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| fts-account | 1,348 | 0 | 0 | Device-code sign-in (RFC 8628), kept session, account UI | app-shell repo | moved |
| fts-version | 35 | 0 | 0 | Release version baked from `FTS_RELEASE_VERSION` | `apps/studio` | **port** (trivial) |
| rig-discover (`studio-rig-discover`) | 119 | 51 | 5 | Finds the rig engine through `<runtime>/fts/rig-engines/<pid>.json` | instruments (signal worker) | moved to another worker |
| studio-otel | 237 | 252 | 9 | tracing + OTLP export, endpoint resolution, baked endpoint, crash span | `session/telemetry` | **port** (merge with daw-lite's telemetry crate) |
| utils | 636 | 385 | 18 | id macros, Studio/Signal home resolution, prefs, keyboard claim | app-shell (home, prefs); id macros → architect | **not ported** as a crate |

### apps and xtask (11 crates)

| old crate | code | test | tests | what it is | goes to | verdict |
|---|---|---|---|---|---|---|
| apps/studio (`studio-app`) | 26,367 | 8,456 | 203 | The Dioxus app on app-shell and Drive: orgs, setlists, library, songs, files, rooms, MCP and control socket, engine spawn/attach, action forwarding | `apps/studio` (engine link, MCP forwarding, panes) | **rewrite**. Orgs, setlists, songs, files, themes and self-update go to the app-shell repo *(inferred split; most of its 26k is shell)* |
| xtask/chart-import | 398 | 53 | 3 | Imports `.kf` charts into sessions | music (other worker) | moved to another worker |
| xtask/clap-host (`fts-clap-host`) | 365 | 0 | 0 | Opens a CLAP plug-in's GUI in a window | plugin-hosting dev tool (an example) | **port** as an example *(inferred; used only by scripts)* |
| xtask/devtools (`fts-devtools`) | 169 | 0 | 0 | Symlinks REAPER plug-ins | — | **not ported**: REAPER; 0 users |
| xtask/frame-cli | 9,817 | 0 | 0 | 19 Frame tools | frame repo | moved |
| xtask/frame-mcp | 346 | 0 | 0 | MCP server for designing Frame surfaces | frame repo | moved |
| xtask/kf (`keyflow-cli`) | 5,199 | 421 | 23 | The `kf` CLI | music (other worker) | moved to another worker |
| xtask/kit-sheet | 0 | 0 | 0 | One-line lib pointing at a test that doesn't exist | — | **not ported**: dead |
| xtask/plugins (`fts-plugin-xtask`) | 3 | 0 | 0 | Wraps nice-plug-xtask for CLAP and VST3 bundling | `apps/fx-plugins` tooling | **port** |
| xtask/session-reaper | 79 | 0 | 0 | Runs `#[reaper_test]` against a real REAPER | — | **not ported**: REAPER |
| xtask/workflows (`xtask-workflows`) | 2,943 | 105 | 3 | Generates `.github/workflows/*.yml` from Rust | step 0 CI | **rewrite** for the new repo's CI (or port; decide in step 0) |

**Check:** the code column above sums to 282,008.

### 1a. daw-standalone, module by module (code lines, count.py per file)

| modules | code | to |
|---|---|---|
| audio_engine/render/{mod 1629, node 864, snapshot 733, offline 329, part 316, schedule 282, print 262, parallel 256, graph 228, pdc 205, live_tap 114, sleep 70}, ahead 1067, perf 65, first_audio 101, plugin_sleep 192 | ~6,700 | `engine/graph` (port) |
| render/{envelope 253, automate 100}, automation 526, automation_touch 489 | 1,368 | automation |
| render/{item_mix 156, stretch_render 102}, declick 156 | 414 | `items/audio` player (port) |
| plugin_host 1728, vst3_host 1709, plugin 750, plugin_loader 40, offline_fx 209 | 4,436 | `engine/plugin-hosting` (port) |
| mixer 814, duplex_engine 486, test_tone 94, mod 69, audio_engine_svc 25 | ~1,500 | `engine/devices` |
| set_audio 621 + set_audio/ 72 | 693 | set engine (no folder, §4) |
| media_bay 919, media_seed 143, materialize 404, source 196, source_cache 128, decoder 91, prefetch 88, media_fetch 284, streamed 573, song_files 44, audio_accessor 255, peak 133, peak_store 85 | ~3,340 | media |
| project_loader 1388, save 177, session_file 2442, rpp_state 81, dawfile_service 22 | 4,110 | import |
| journal 224, digest 397, steps, item_ops 181, ext_state 90, sync/{daw 1462, project 474, stage 77}, lib, services | ~3,100 | document |
| track 1205, transport 347 + transport_engine 781, tempo_map 319 + transport_engine/tempo_map 202, position_conversion 127, routing_sync 542, routing 151, fx 1126, fx_chains 180, fx_params 294, marker 169, region 161, recording 712, metering 72, item 600, take 648, take_reader 221, stretch_marker 123, midi 1136, render/midi 114, timeline 185, live_midi 32, midi_input 46 | — | tracks, transport, tempo, routing, fx-chain, markers, recording, mixer, items/*, `items/midi` |
| web 409, platform 27 | 436 | not ported (wasm) |
| action_registry, input, toolbar, screenset, window_geometry, window_manager, ui, resource, health, diagnostics, event_bus, bootstrap, shared_state, project, sync/{toolbar, window_geometry, action_registry, plugin_loader, audio_engine} | ~414 | not ported: REAPER-shaped stubs |

### 1b. daw-proto, module by module → plan contract (code)

- **track** 1527 + handle 273 + id 104 → `track` (lanes and comps → `take`; grouping → `mixer`).
- **fx/** 862, fx_chains 19, fx_params 11 → `fx-chain`.
- **automation/** 757 → `automation`.
- **midi/** 882 → `midi-item` (the plan has no MIDI-content contract beyond `midi-item`).
- **primitives/** 701, tempo_map 540, position_conversion 47 → `tempo-map` and `foundation/time`.
- **item/** 635, take 130, stretch_marker 111, take_ranking 110 → `item`, `take`.
- transport 306, transport_sync 58 → `transport`.
- routing 296 → `routing`.
- marker 128, region 157 → `marker`.
- project 87, undo 34, ext_state 51, daw 14, capability 212, error 126 → `project`.
- song_files 122, audio_accessor 47 → `media`.
- record_control 67, preroll 36 → `recording`.
- peak 72, groups 57 → `mixer`.
- batch 341, event_bus 118, diagnostics 58, health 7, live_midi 132, audio_engine 40 → no contract (§4).
- **Not ported (REAPER):** action_registry 150, dock_host 72, dock_host_mock 189, screenset 146, toolbar 121, window_manager 95, window_geometry 29, input 95, ui 37, resource 9, plugin_loader 24, main_thread 57, dawfile_service 56.

### 1c. Engine binaries and examples (headless tools today)

- studio-engine bins: `reference`, `prepare`, `link-prepare`, `listen-bench`, `hits`, `drum-bench`, `song-report`, `session-media`, `show-split`, `chain-probe`.
- daw-standalone examples: `play_rpp`, `render_bench`, `render_probe`, `route_probe`, `dump_rpp_items`, `meter_probe`, `fx_render`, `omni_render`, `plugin_render`, `clap_gui`.
- Other binaries: `song-file`, `cbx`.

None is wired to CI except through tests. They are dev tools, but `prepare` (RPP → session) and `reference` (bounce) are product paths; see import and render.

---

## 2. Feature table

### 2a. Summary

- **Old code** is apportioned file by file with count.py (Appendix A).
- **New** is the estimated non-test code lines after the rewrite.
- `*` marks a folder that is not in `graph.txt` (the plan's "to add" list, or missing from the plan; see §4).

| Feature | Old code | Old tests (main) | New (est.) | Depends on | Risk |
|---|---|---|---|---|---|
| project/transport | 1,597 | transport_engine 21, daw-timeline cursor 17 | ~900 | time, tempo-map, processor | varispeed and loop wrap at block edges; soft clock with no device |
| project/tempo | 4,320 | tempo_map 8+2, session time 5+3+2, ignition-daw-proto 10 (other worker) | ~1,200 | time | three tempo models today must become one; `bar_one` |
| project/tracks | 3,779 | daw-proto track 23 | ~1,400 | — | folder-depth encoding; 10 group families |
| project/routing | 1,503 | routing 4, graph 7 (solo) | ~700 | track | send modes; channel maps; phones bus |
| project/mixer | 798 (+2,742 snapshots*) | metering 3, mix_state 2, snapshot 6, variants 12 | ~600 (+~1,500) | track, param | pan law not specified anywhere today *(inferred)* |
| project/fx-chain | 4,795 | fx 2, plugin 5, rpp_state 5, fx/tree 14, clap_tests 4 | ~2,500 | track, param | containers (serial/parallel); state chunks |
| project/automation | 3,226 | envelope 8, automation_tests 6, play.rs 6 | ~1,800 | time, param | sample-exact, no allocation; 7 modes, pools |
| project/markers | 1,961 | (none for project markers), track_regions 0, poi 0 | ~800 | time | per-track marks and POIs have no tests |
| project/recording | 1,566 | recording 9 | ~900 | track, media | try-lock capture drops samples (counted) |
| project/media | 5,637 (+3,208 streaming*) | fts-sample 7, source_cache 6, streamed 5, materialize 3+1, resolver 3, song_prep 4 | ~4,000 (+~2,000) | media | mmap; peaks stamp; streamed Ogg |
| project/document | 22,591 | session-format 124, session 71 (part), session-sync 28, engine-core ~45, engine-sync 11, song-file 10, journal 3 | ~7,000 | every contract | three `.session` generations; Loro 1.18; schema-4 migration |
| project/import | 5,102 (+rpp lib, adapters worker) | rpp_roundtrip 15, session_roundtrip 15, fixed_lanes 5, project_loader 6, prepare 7, session_new 19 | ~3,000 | rpp, dawproject | byte-identical untouched RPP export |
| project/timeline | (views worker) | daw-timeline select 3, clipboard 2 | — | | |
| items/shared | 2,542 (+234 stretch*) | daw-proto lanes 2, item_ops 1, stretch_marker 1 | ~1,300 (+~200) | item, take | fixed lanes, comping semantics of REAPER 7 |
| items/audio | 414 | stretch_render 3, declick 3 | ~600 | stretch, media | through the `stretch` contract (new edge) |
| items/midi | 2,317 | timeline 4, (Midi service: 0) | ~1,500 | midi | 54 MIDI edit methods have no tests |
| engine/graph | 7,366 | render/mod 24, ahead 20, pdc 10, locate_pdc 8, graph 7, parallel 4+2, sleep 4, part 5, analysis 5 | ~5,500 | processor, audio, midi, routing | the riskiest: §2b |
| engine/devices | 8,873 | set_audio 4, null_output 2, routing 4, audio 0, midi 0 | ~6,500 | audio, midi | 3 duplex backends, PipeWire shell-outs, iOS |
| engine/plugin-hosting | 7,928 | clap-ext 16, clap_host 16, plugin_sleep 6 | ~6,000 | processor, param | CLAP main-thread pumping; VST3; crash isolation |
| render* | 7,274 | mix_measure 12, render_worker 10, listen/render 9, measure 5 | ~4,000 | graph | worker isolation off by default; never tested for real |
| editing-tools* | 18,826 | drum_apply 19, trigger_from_mics 7, edit_reads 6, drum_plan 5, edit_revert 4, hit_place 4, hits 2… | ~12,000 | item, take, dsp/analysis | hidden ext-state; external daw.edit |
| session/sync | 5,135 | live-doc 15, session doc 9 + e2e 1, relay 6 | ~3,000 | presence, document | no loss tests exist today |
| session/transport-link* | 2,387 (+515 Link) | transport-sync 8, sync_sim 5 (a copy), follow 5, lead 3 | ~1,200 | transport | clock maths |
| session/rooms* | 2,079 | room 23, daw-extension room 2 | ~1,500 | sync, carriers | pass handling |
| session/carriers | 232 | gate 4 | ~400 | | the plan's gossip ≠ today's iroh vox dial |
| session/telemetry | 1,736 | studio-otel 9, telemetry 6, perf_meter 3, audio_health 3 | ~600 | | |
| control/actions* | 2,179 | actions/mod 4 (list validation) | ~1,000 | every contract | ~290 ids |
| apps (engine) | 6,777 | engine_headless 1, view_link 1, live 7, fixtures harness | ~1,500 | everything | |
| apps (studio) | 26,367 | 203 (15 integration, all ignored) | ~6,000 | screens | most of it is app-shell |

Items fed by this slice but held by other workers: `items/chord-charts` (guide 6,112, chart apply 2,031, chart document 2,202) and `items/lighting-cues` (360). Their behaviours are listed briefly in §2c so nothing is lost between workers.

### 2b. Each feature in full

#### project/transport
- **Old code:** standalone `transport.rs`, `transport_engine/` (block, bundle, clock, engine); daw-proto `transport/`, `transport_sync/`; daw-timeline `cursor.rs`; studio-engine's transport actions. 1,597 code (+cursor in timeline).
- **Behaviours:**
  - Transport service (30):
    - play, pause, stop, play_pause, play_stop, record, stop_recording, toggle_recording
    - set_position, get_position, goto_start, goto_end
    - get_state, get_play_state, is_playing, is_recording
    - get_tempo, set_tempo
    - toggle_loop, set_loop, is_looping
    - set_metronome, metronome_enabled
    - get/set/clear_time_selection, get/set_playrate (varispeed), get_time_signature
  - TransportEvent (9): PlayStateChanged, RecordModeChanged, LoopingChanged, MetronomeChanged, LoopRegionChanged, TimeSelectionChanged, TempoChanged, PlayrateChanged, Snapshot.
  - Stream: State and Position ticks.
  - PlayState: Stopped, Playing, Paused, Recording. RecordMode: Normal, TimeSelection, Item.
  - Actions:
    - SESSION_PLAY_STOP, SESSION_PLAY_PAUSE, SESSION_GO_TO_START, SESSION_STOP, SESSION_GO_TO_END, SESSION_LOOP
    - SESSION_SEEK{at}, SESSION_PLAY_FROM{at}
    - SESSION_TRANSPORT (read), SESSION_EDIT_STATE, TIME_SELECTION_SET, SESSION_SELECTION, SESSION_STOP_BEHAVIOUR
  - Cursor rules (daw-timeline):
    - stop mode Stay/Return; play remembers where it started and stop returns there
    - a locate while playing is the new start; a locate while stopped remembers nothing
    - the cursor glides between engine reports at the transport rate and does not run away when the engine is silent
  - Loop wraps when a block overshoots by several iterations; varispeed doubles advance.
  - The soft clock advances with no device and hands back after the device dies.
  - A locate while playing is declicked.
- **Old tests:**
  - transport_engine: engine.rs 6 (`loop_wraps_when_block_overshoots_by_multiple_iterations`, `varispeed_doubles_advance`), clock 3, block 3, bundle 1
  - `soft_clock_recovery_unfreezes_playhead`
  - daw-timeline cursor 17
  - locate_pdc_tests 8 (`a_locate_while_playing_is_declicked_rendered_{whole,ahead}`, `play_after_stop_hears_nothing_stale`)
  - `every_transport_press_runs_an_action`
- **The check:** those tests, ported. New:
  - One test per action and per refusal (e.g. seek < 0 refused, set_playrate ≤ 0 refused *(the old refusal values must be read from code during the port)*).
  - Transport processor called by hand: 48 kHz, 128-frame blocks, loop 1.0–2.0 s, play from 1.9 s for 10 blocks gives positions exact to the sample.
- **Size:** ~900. The wiring through services, control and facade (~700 today) goes. Clock, loop and varispeed maths stay.
- **Depends on:** time, tempo-map, processor.
- **Risk:** block-boundary loop maths; the device-death handover; the cursor's interpolation is on the screen side (views worker) but its rules are in `transport`.

#### project/tempo
- **Old code:** standalone `tempo_map.rs`, `transport_engine/tempo_map.rs`, `position_conversion.rs`; daw-proto `tempo_map/`, `primitives/`, `position_conversion/`; session `time/`, `tempo_map/`, `tempo_plan`; studio-engine `timeline_actions.rs`, `session_timing.rs`. 4,320.
- **Behaviours:**
  - TempoMap service (17):
    - get_tempo_points, get_tempo_point, tempo_point_count, get_tempo_at, get_time_signature_at
    - time_to_musical, musical_to_time
    - add/remove/move_tempo_point, set_tempo_at_point, set_time_signature_at_point
    - get/set_default_tempo, get/set_default_time_signature
    - events: PointAdded, PointRemoved, PointChanged, MapChanged
  - PositionConversion (7): time↔beats, time↔quarter notes, qn→measure, beats↔qn.
  - TempoShape: Hold, Linear, Bezier. TempoMapEngine integrates linear and hold shapes.
  - Actions: TEMPO_SET{bar|time, bpm, follow}, TEMPO_MAP_SET (whole map, meters), SESSION_TEMPO (read), ORGANIZE_PRESS (time signature at cursor).
  - `bar_one` (SONGSTART, or the first non-intro section; env `FTS_DAW_BAR_ONE`).
  - The session doc stores the tempo map as ONE value: `{bpm,num,den,points[{at,bpm,num,den,shape,tension,linear}]}`. Times are `["s",x]` or `["qn",x]`.
  - CHART_APPLY rebuilds tempo and meters from a keyflow chart (music worker).
- **Old tests:**
  - transport_engine/tempo_map 8 (`build_from_time_bpm_*`, `dynamic_map_two_segments`)
  - daw-proto tempo_map/engine 2 (`integrates_linear/hold_tempo_shape`)
  - session time 5, tempo_plan 3, tempo engine 2
  - `a_reaper_projects_own_regions_are_its_sections` (engine-core)
- **The check:** those ported. New:
  - time→musical→time round trip within 1e-9 s over a map with a linear ramp 120→90 bpm across 8 bars and a 7/8 change.
  - The same map read from RPP and from a session doc gives identical points.
- **Size:** ~1,200: three models (daw-proto, session, standalone) become one.
- **Depends on:** time.
- **Risk:** Bezier tempo shape (REAPER) has no test; lighting carries a third copy (ignition-daw-proto) that should consume this.

#### project/tracks
- **Old code:** standalone `track.rs`; daw-proto `track/` (9 files), `handle.rs`, `id.rs`; engine-project `instrument_tracks.rs`. 3,779 (+groups 66*).
- **Behaviours:**
  - Tracks service (52):
    - Reading: all, get, count, selected, master.
    - Track state: set_muted, set_soloed, set_solo_exclusive, clear_all_solo, set_armed, set_volume, set_pan, set_automation_mode, set_input_monitor, set_phase_inverted, render_live, set_render_live.
    - Groups: set_group_name, first_free_group_slot, set_group_membership, set_group_flags, set_group_modifier, group_flags.
    - Selection and bulk: set_selected, select_exclusive, clear_selection, mute_all, unmute_all.
    - Structure: add, add_with_guid, remove, remove_all, rename, set_color, set_folder_depth, set_num_channels, set_record_input, move_to, reorder_selected, set_visibility, set_tcp_height.
    - Lanes: set_lane_count, set_lane_play_mask, set_lane_name.
    - Comping: comping, set_comp_areas, comps, create_comp, set_active_comp.
    - Ext state: ext_state, set_ext_state.
  - TracksExt (18): track_tree, find_track, children_of, insert_track_at, append_child, append_shape…
  - TrackEvent (24 variants).
  - TrackRef: Guid, Index, Master. GroupFamily: Volume, Vca, Pan, Width, Mute, Solo, RecArm, Polarity, AutoMode, MediaEdit.
  - InputMonitoringMode (3), RecordInput (None, Midi, Audio, Raw), LaneDisplay (3).
  - Actions:
    - SESSION_TRACKS{filter} (rows: guid, name, path, folder, muted, soloed, inverted, volume_db, pan, items, fx, lanes, armed, record_input, open)
    - TRACK_SET, SESSION_SELECT_TRACK, SESSION_FOLD
    - TRACK_RENAME, TRACK_MOVE{every_song}
    - TRACK_ADD_INSTRUMENT (Drums from the golden template, Bass, Guitar)
    - TRACK_DOUBLE, TRACK_ADD_ARRANGEMENT, TRACK_ADD_PART
    - TRACK_SHOW_LANES
- **Old tests:**
  - daw-proto track 23: ext.rs 8 (folder depth), hierarchy_builder 5, hierarchy 3, test_utils 3, lanes 2, track.rs 2 (`rpp_fields_follow_reapers_order`, `slots_span_all_128`)
  - instrument_tracks 4
- **The check:** those ported. New:
  - One test per Tracks method and its refusal (remove master refused, move_to out of range refused).
  - Folder-depth property test: any tree → depths → tree is identity.
- **Size:** ~1,400: handles, the client tree and the event plumbing go.
- **Depends on:** none (the plan's default: ids live in `track`).
- **Risk:** the contract is far wider than the plan's "id, name, order, folder" (§4); REAPER's folder-depth encoding.

#### project/routing
- **Old code:** standalone `routing_sync.rs`, `audio_engine/routing.rs`; daw-proto `routing/`; engine-mix `mix_sends.rs`. 1,503.
- **Behaviours:**
  - Routing service (20): sends, receives, hardware_outputs, get_route, send_count, receive_count, add_send, add_hardware_output, remove_route, set_volume, set_pan, set_muted, set_mono, set_phase, is_muted, set_send_mode, set_source_channels, set_dest_channels, parent_send_enabled, set_parent_send_enabled.
  - SendMode: PostFader, PreFx, PostFx. MIDI channel mapping. RoutingEvent (6).
  - Actions: SENDS_LIST, SEND_ADD, SEND_SET, SEND_REMOVE.
  - Phones bus: main/phones pairs, main mute keeps the phones sum, PhonesBus{volume, self_mix, blend_mix, main_mute, tone}.
  - Solo semantics: a soloed bus hears what feeds it; soloing a folder keeps its children audible; a muted send is not a route.
- **Old tests:**
  - audio_engine/routing 4 (`phones_sum_*`, `mute_zeros_main_but_keeps_phones_sum`)
  - render/graph 7 (solo)
  - pdc_tests `sends_into_a_bus_are_aligned…`, `a_pre_fx_send_taps_before_the_latency`
  - project_loader `a_receive_lands_on_the_channels_it_names`
  - mix_snapshot round-trips sends
- **The check:** those ported. New:
  - A send at −6 dB pre-fader into a bus is exact to 1e-6 after the source fader moves.
  - Channel maps 3/4 → 1/2 land on the right channels.
- **Size:** ~700.
- **Depends on:** track.
- **Risk:** the phones bus has no folder (§4).

#### project/mixer
- **Old code:** standalone `metering.rs`; daw-proto `peak/`, `groups.rs`; engine-mix `mix_state.rs` (+`mix_snapshot.rs`, `mix_variants.rs`, engine-core `mix_states.rs`: 2,742, no folder). 798.
- **Behaviours:**
  - Volume, pan, mute, solo, polarity per track (Tracks service).
  - Master volume/pan/mute.
  - Meters: Peaks.meters stream of MeterFrame at ~30 Hz, block peak plus hold. **No LUFS meter exists today.**
  - Group families (10) with Lead/Follow roles and modifiers; gang override `grouping::set_enabled`.
  - Actions: MIX_STATE, TRACK_SET.
  - Snapshots and variants:
    - MIX_SNAPSHOT, MIX_RESTORE, MIX_DIFF: categories volume, pan, mute, solo, polarity, sends, fx-enabled, fx-params, fx-state; stored in ext section `fts.mix` keys `snapshots`, `head`.
    - MIX_VARIANTS_CREATE, MIX_VARIANT_ADD, MIX_VARIANT_SWITCH, NEXT, PREV, PICK, MIX_VARIANTS_BLIND, MIX_VARIANT_RATE, MIX_VARIANTS_STATE, MIX_VARIANTS_MATCH (offline render, trim every variant to the quietest's integrated LUFS), MIX_VARIANT_KEEP, MIX_VARIANTS_END.
    - Switching makes no undo step; keeping makes one.
  - SESSION_HEAR{by: reference|stems}.
- **Old tests:**
  - metering 3, mix_state 2
  - mix_snapshot 6 (`a_snapshot_round_trips_faders_sends_and_fx`)
  - mix_variants 12 (`switching_makes_no_undo_step_and_keeping_makes_one`, `trims_bring_every_variant_down_to_the_quietest`)
  - mix_variants_match_tests 1
  - Tolerances: variant volume 0.01 dB, pan 1e-6.
- **The check:** those ported. New:
  - Pan law test: a mono source panned hard left, centre and right gives the gains of the law chosen. **The law is not written down today and must be read from `render/node.rs` and pinned** *(inferred)*.
- **Size:** ~600 for mixer plus mixer-engine; ~1,500 for snapshots/variants if kept.
- **Depends on:** track, param, routing; the meter is in graph.
- **Risk:** pan law; snapshots live in ext state.

#### project/fx-chain
- **Old code:** standalone `fx.rs`, `fx_chains.rs`, `fx_params.rs`; daw-proto `fx/`, `fx_chains/`, `fx_params/`; engine-mix `fx_actions.rs`, `clap_fx.rs`, `mix_chains.rs`. 4,795.
- **Behaviours:**
  - Effects service (49):
    - Catalog and chain: list_installed, last_touched, list, get, count, set_enabled, set_offline, add, add_at, remove, move_to.
    - Parameters: parameters, parameter, set_parameter, parameter_by_name, set_parameter_by_name.
    - Presets and config: preset_index, next/prev_preset, set_preset, named_config, set_named_config.
    - UI: open/close/toggle_ui.
    - Misc: latency, param_modulation, channel_config, set_channel_config, silence_output, restore_output.
    - State: state_chunk, set_state_chunk, state_chunk_encoded, set_state_chunk_encoded, chain_state, set_chain_state.
    - Containers: tree, create_container, move_to_container, move_from_container, set_routing_mode (Serial/Parallel), container_channel_config, set_container_channel_config, enclose_in_container, explode_container, rename_container.
    - Chunks: chain_chunk_text, insert_chain_chunk.
  - FxChains service (13), FxParams (5, normalized, slot-indexed).
  - FxChainContext: Track, Input, Monitoring. FxEvent (13).
  - Actions: FX_LIST, FX_PARAMS, FX_SET (by name, `#index` or `@clap_id`; value in the plug-in's words or `=0.4` normalized), FX_ENABLE, FX_ADD (FTS processors, "Signal Dev", CLAP by path or name in ~/.clap / `CLAP_PATH`), FX_REMOVE, FX_MOVE, FX_STATE, FX_STATE_SET, FX_RELOAD (a rebuilt bundle reloaded under its instances with their state).
  - Default FTS chains (mix_chains): Tone EQ/Comp/Saturate bypassed, bus, Process folder, keyed gates, returns, FTS Mic.
  - Plug-in states are stored as `state:<hash>` in `fts.mix` and referenced as `@<hash>`.
- **Old tests:**
  - fx.rs 2 (`an_fx_chain_is_undone_on_the_engines_own_history`, `a_clap_s_state_chunk_is_the_plugin_s_own`)
  - plugin.rs 5 (`a_plugin_comes_back_out_as_it_went_in`)
  - rpp_state 5
  - daw-proto fx/tree 14, fx/types 2
  - clap_fx 2
  - fx_actions/clap_tests 4 (**skip silently without a CLAP**)
  - `a_rebuilt_clap_is_reloaded_under_its_instances_with_their_state`
  - `the_fx_views_commits_are_on_the_list`
- **The check:** those ported, with the CLAP tests run against the test CLAPs compiled into the test binary (gain, echo), not skipped. New:
  - Container serial vs parallel on two gain plug-ins (−6 dB each): serial = −12 dB, parallel = sum, to 1e-6.
- **Size:** ~2,500: actions and service duplication go; container tree logic stays.
- **Depends on:** track, param, plugin-hosting.
- **Risk:** state chunks must round-trip byte for byte; the fx-host registry (plan) versus hosting third-party plug-ins.

#### project/automation
- **Old code:** standalone `automation.rs`, `automation_touch.rs`, `render/envelope.rs`, `render/automate.rs`; daw-proto `automation/` (incl. `play.rs` evaluator); engine-mix `automation_actions.rs`. 3,226.
- **Behaviours:**
  - Automation service (24): envelopes, envelope, set_visible, set_armed, set_lane, automation_items, automation_item_points, add/set/delete_automation_item, set_automation_item_points, set_automation_mode, points, points_in_range, value_at, touch_param, release_param, write_param, add/delete/set_point, delete_points_in_range, global_automation_override, set_global_automation_override.
  - EnvelopeType (11), EnvelopeShape (6), AutomationMode (7: TrimRead, Read, Touch, Write, Latch, LatchPreview, Off).
  - Pooled automation items. AutomationEvent (7).
  - Actions: FX_AUTOMATION, FX_AUTOMATE (shapes linear, step, smooth, fast start, fast end), FX_UNAUTOMATE, AUTOMATION_LANES, AUTOMATION_SHOW, AUTOMATION_WRITE, AUTOMATION_CLEAR, AUTOMATION_MODE, AUTOMATION_ITEM, AUTOMATION_SECTIONS, AUTOMATION_BY_SECTION (by name, kind or content: loud/quiet/vocal/instrumental), AUTOMATION_MENU, AUTOMATION_SET_MODE, AUTOMATION_POINTS_EDIT, AUTOMATION_ITEMS_EDIT, AUTOMATION_LANE_SET.
  - Envelopes: Volume, Pan, Width, Mute, `FX/param`, Item volume, Vocal leveler.
- **Old tests:**
  - render/envelope 8 (`where_events_fall_does_not_depend_on_the_block_size`, `scheduling_allocates_nothing`)
  - automation_tests 6 (`a_clap_parameter_follows_its_envelope_within_a_twentieth_of_a_db_at_every_frame`, `an_offline_render_plays_automation_as_the_live_one_does`, `playing_automation_as_timed_events_allocates_nothing…`)
  - daw-proto play.rs 6
  - envelope_bench 1
- **The check:** those ported. Tolerance: 0.05 dB at every frame; zero allocations counted in process.
- **Size:** ~1,800: the evaluator and scheduler are algorithms; 1,000 lines of action plumbing shrink.
- **Depends on:** time, param.
- **Risk:** block-size independence; touch/latch semantics are REAPER's and have no test.

#### project/markers
- **Old code:** standalone `marker.rs`, `region.rs`; daw-proto `marker/`, `region/`; studio-engine `poi.rs`; engine-edit `track_regions.rs`; engine-project `organize_edit.rs`; session `section_kinds`. 1,961.
- **Behaviours:**
  - Markers (11) and Regions (11) services: all, get, count, add, add_with_guid, remove, set_position / set_bounds, rename, set_color, set_lane, events.
  - Ruler lanes with names (Projects: set/get_ruler_lane_name, ruler_lane_count).
  - Actions:
    - SECTION_INSERT, MARKER_INSERT, SESSION_SECTIONS, SESSION_CHART_AT, ARRANGE_MARKERS, ORGANIZE_PRESS
    - POI_LIST, POI_ADD, POI_EDIT, POI_REMOVE, POI_STEP, POI_TOGGLE (stored in project ext state)
    - Per-track marks: TRACK_MARKS, TRACK_REGION_ADD, TRACK_REGION_EDIT, TRACK_MARKS_REMOVE, TRACK_MARKER_ADD, TRACK_MARKERS_SET, TRACK_GRID_FROM_MIDI
  - RegionKind: Grid, NoQuantize, Fill, Note. Origin: Manual, Auto, Approved, Rejected.
  - Section kinds and section colours.
- **Old tests:** chart_at 5 (engine-core); session doc tests cover markers indirectly. **No direct tests for marker/region services, POIs or track_regions.**
- **The check:** new: one test per action and refusal (region end < start refused; unknown id → NotFound); per-track marks survive save/reopen; POIs survive save/reopen.
- **Size:** ~800.
- **Depends on:** time.
- **Risk:** per-track markers and POIs are wider than the plan's "Markers and regions".

#### project/recording
- **Old code:** standalone `recording.rs`; studio-engine `record.rs`; daw-proto `record_control.rs`, `preroll.rs`, `take_ranking.rs`; engine-edit `take_rank.rs`. 1,566.
- **Behaviours:**
  - TRANSPORT_RECORD (Destructive), TRACK_ARM (arm to an input).
  - One mono float WAV per armed track, named `{stem}.wav` / `{stem}-{n:02}.wav`, numbered past what exists, in `Media/`.
  - On stop each WAV becomes a new take on a fixed lane. TakeLanePolicy: LowestFree, AlwaysNew. A comp lane is never a take lane.
  - Test inputs (`set_test_input`, `set_test_input_wav`).
  - RecordControlService: restart_recording, toggle_monitor_on_off, toggle_monitor_tape_off.
  - Pre-roll and take rating: up/down rank; TAKE_NOTE, TAKES_RANK (REAPER 7.17 rank markers).
  - Capture try-locks and counts dropped samples; an offline pass waits.
- **Old tests:** recording.rs 9 (`lowest_free_takes_the_first_lane_empty_over_the_range`, `a_comp_lane_is_never_a_take_lane`, `the_header_describes_a_mono_float_wav`, `take_files_are_numbered_past_what_is_there`); daw-proto record_control/preroll/take_ranking id tests (REAPER command ids; not ported).
- **The check:** recording.rs 9 ported. New: record 2 s of a 1 kHz test input on 2 armed tracks gives 2 files of exactly 96,000 frames that null against the input.
- **Size:** ~900.
- **Depends on:** track, media, take.
- **Risk:** the RT capture path; "a take recorded in one window appears in the other" (plan step 7) has no old test.

#### project/media
- **Old code:** standalone `media_bay/`, `media_seed`, `audio_engine/{materialize, source, source_cache, decoder, prefetch, media_fetch, streamed}`, `song_files`, `audio_accessor`, `peak`, `peak_store`; fts-sample (minus the signalpack engine); engine-project `song_prep/`. 5,637 (+3,208 streaming*).
- **Behaviours:**
  - Decode wav (BWF, extensible 24-bit, float), flac, ogg/vorbis, mp3, aac; WAV memory-mapped natively.
  - Preload RAM budget (`FTS_PRELOAD_BUDGET_MB`); `FTS_STREAM`, `FTS_NO_STREAM`, `FTS_STREAM_CACHE(_DIR)`.
  - Media Bay: source usage counts, replace source, rename source, retain paths, bay folders, mute all uses. A file and a link to it are the same media.
  - Peaks:
    - `.sessionpeaks` written to `Media/Peaks/<name>.sessionpeaks`.
    - Reads fall back to `Media/peaks/<name>.reapeaks`, then `<name>.reapeaks`.
    - Valid when size+mtime, channels, rate and length match.
    - AUDIO_PEAKS, TRACK_SAMPLES actions.
  - Peaks service: track_peak, take_peaks, meters.
  - AudioAccessors: create_track/take_accessor, has_state_changed, get_samples, destroy_accessor.
  - SongFiles: list and byte-range read of the song folder to a peer; nothing outside the song is served.
  - Streaming*:
    - Ogg proxies `Media/Proxies/<stem>.ogg` + page index, Reference.ogg, sparse files.
    - Share links `https://<node>/s/<code>/`; a jump decodes its own chunk first and evicts what is behind.
    - Actions SESSION_STREAMS, SESSION_STREAM_QUALITY, SESSION_MULTITRACKS, SETLIST_DOWNLOAD{keep: full|proxies|reference}, SETLIST_DOWNLOADING.
  - SESSION_PREPARE: fold, proxies, peaks, optional reference mix.
  - WAV write: 32-bit float.
- **Old tests:**
  - fts-sample 7 (`bulk_wav_matches_hound_bit_for_bit`, mapped 4, sparse 1)
  - source_cache 6, streamed 5 (`a_jump_decodes_its_own_chunk_first_and_evicts_what_is_behind`), materialize 3+1, media_bay/resolver 3
  - song_prep 4, song_files 1
  - engine-runtime song_stream 9, link 4, listen 3 (`capped_at_reference_opening_a_song_fetches_no_stem`)
- **The check:** those ported. New:
  - A generated 24-bit stereo BWF with a `bext` chunk, a float WAV and a 16-bit FLAC of the same signal decode to identical f32 (within 1/2^23).
  - Peaks for a 10 s file equal the old `.sessionpeaks` bytes for the same input. **The old engine must write that file once as a reference.**
- **Size:** ~4,000 (+~2,000 streaming). Decoders, mmap and index readers are algorithms.
- **Depends on:** media contract, audio.
- **Risk:** `.reapeaks` compatibility; the signalpack engine sits in the same crate and belongs to the sampler (other worker).

#### project/document
- **Old code:** session-format, song-file, session (doc, file, service, changes, host), session-sync (doc, model, diff, crop), engine-sync, engine-core (project_file, undo_groups, journal, history, history_marks, safety_net, backup, autosave, mix_states*), engine-project (session_new, projects, project_new), standalone (journal, digest, steps, sync/, item_ops, ext_state). 22,591.
- **Behaviours:**
  - **Formats read:**
    - The one-file song `<Title>.session`: Turso/SQLite with WAL; tables meta, blobs (zstd-9), branches, updates, snapshots (zstd-3), history, part_updates, part_snapshots; meta.schema = 1; song id; `part:<part>:<branch>`.
    - The older pair `<Title>.session` + `<Title>.fts-session`.
    - ARCHDOC files: header `ARCHDOC\0` + u32 1; records `len|payload|crc32` with tags Meta, Blob, Branch, DropBranch, Step, Snapshot, Checkpoint, DropCheckpoint; a torn tail is dropped.
    - The Styx `.session/` folder + `objects/` (legacy `.daw` extension read).
    - `.dawtemplate`.
    - Files are identified by header bytes, never by name (`sniff`).
  - **Two Loro schemas:**
    - The engine project (session-sync, schema 4): tracks Tree, items, markers, regions, chart Text, take_markers, fx, sends, envelopes, hw_outputs, project.
    - The session primitive (schema 1): meta, tempo, rulers, markers, regions, lanes, items, extensions, `ext:<id>`, presence.
  - **Save:** an append per change; compaction after 64 updates, at 60 s / 600 s idle; shallow fold; archive file; WAL checkpoint before handing a file over.
  - **Undo:** Loro, 200 steps; group undo "Agent: …"; remote edits labelled "Remote edits"; an agent's steps are undone as one; an edit at an old revision is refused with what changed (AGENT_RUN `if_revision`).
  - **Branches:** checkpoints and alternatives; arrangement branches `<id>@<branch>`.
  - **Safety:**
    - autosave every 2 s once the song is still, as step "Autosave"
    - `Song.session.log` lines with fingerprint
    - `Backups/` with integrity read
    - prune automatic checkpoints only
  - **Ext state:** global, per project, per track (ExtState service, 9 methods). Song state lives here: `fts.mix`, `fts.comp_kept`, `fts.drum_map`, `fts.quantize_plan`, `FTS:level:*`, POIs…
  - **Actions:** SESSION_SAVE, SESSION_UNDO, SESSION_REDO, SESSION_CHECK_SAVED, SESSION_CHECKPOINT, SESSION_ALTERNATIVES, SESSION_VERSIONS, SESSION_HISTORY, SESSION_HISTORY_RESTORE, SESSION_BACKUP, SESSION_CHECKPOINTS_PRUNE, SESSION_NEW (scratch: title, key, tempo, form, to), SONG_INFO, SESSION_CHANGES, AGENT_STEP_BEGIN/END.
  - **fts.session service:**
    - Request variants in wire order: ReadData, Set, MapSet, MapRemove, TextSplice, Remove, ReadTimeline, ReadStructure, PutLane, RemoveLane, PutItem, RemoveItem, SetTempo, SetBarOne, PutMarker, PutRegion, RemoveMark, ReadChanges.
    - Extensions write only their own namespace; structure needs a grant.
  - **Engine check:** drift digest; the engine checked against the doc finds only real divergence; one bridge per project (#316).
  - **song-file CLI:** `convert [--dry-run] [--trash-into]`, `new [--bpm] [--meter]`, `inspect`.
  - Project digest/fingerprint and `differences`.
- **Old tests:**
  - session-format 124: rpp_roundtrip 15, session_roundtrip 15, store 11, oplog 12, compact 10, template 8, parts 8, project 7, fixed_lanes 5, composite_envelope 4, inline 29
  - session doc 9, file 6, service 6, extension 5, changes 3, inline doc_file 4, format 3
  - session-sync doc 6, crop 5, align 4, drift 4
  - engine-core project_file 10, safety_net 8, history 8, undo_groups 5, journal 5, history_marks 5, mix_states 3, backup 2
  - engine-sync 11 (`a_second_bridge_on_one_project_is_refused`, `a_song_hosted_live_keeps_one_of_each_fx_across_many_rounds`)
  - song-file 10, session_new 19, standalone journal 3 (`an_undo_step_is_what_it_changed`), digest 5
- **The check:**
  - Every test above that asserts a behaviour still promised, ported.
  - The format tests (store, parts, ARCHDOC framing, sniff) run unchanged against the new reader.
  - New: **a migration test**. An old one-file song produced by the old engine (the fixture sessions after `SESSION_SAVE`, and Unbreakable read-only) opens in the new engine with identical track/item/take/fx/send/envelope/marker counts and values (digest equal).
  - New: **a convergence test with loss**, per the guide: 100 copies, 600 edits, 20 % of messages lost, all identical at the end. None exists today.
- **Size:** ~7,000. The bridge (engine-sync 4.2k) and the reconcile/diff layers go, because writing by diff replaces them. The store, file reader and migration readers stay (~3k).
- **Depends on:** every project contract, document-kit.
- **Risk:** **high.** There are three on-disk generations, two Loro schemas with the same root names, Loro pinned at 1.18.0, and shallow snapshots. Song state hides in ext-state keys. The plan's weakness 8 says migration is "before the second release", but users already have schema-4 files.

#### project/import
- **Old code:** standalone `project_loader.rs`, `save.rs`, `session_file.rs`, `rpp_state.rs`; engine-core `prepare.rs`; engine-mix `mix_export.rs`; studio-engine bin `prepare`; engine-project (SESSION_NEW from RPP/stems). 5,102. Plus `dawfile-reaper` and `interchange` in adapters (another worker).
- **Behaviours:**
  - **RPP read** (`load_rpp_via_bay`, `load_rpp`, `load_rpp_text`):
    - tracks, folders, items, takes, fixed lanes, comping, markers and regions with lanes and colours
    - tempo/TS, AUXRECV, HWOUT
    - FX chains and plug-in state (VST/VST3/CLAP base64 chunks), param envelopes, MIDI pools
    - plug-in bundles found in vendor folders
    - media anchored to each project's own folder
    - negative-length items open empty
    - colours accept `0x01BBGGRR` and `0xRRGGBB`
  - **RPP write:**
    - patched export to `<stem>.fts-edit.rpp` / `-{n}`, never over the original; byte-identical when unedited
    - MIX_EXPORT writes `<song> (Studio).RPP` beside the song and never writes over the song or out of its folder
  - **`.session` ↔ RPP bridge:** `session_rpp_text`, `save_session_with_history`.
  - **prepare:**
    - `prepare <Song.RPP> [Song.kf] [--as Title]`
    - `prepare --recording <file> --as T [--bpm] [--meter]`
    - organize (dynamic-template), chart, guide, then writes `Song.session`
    - switches `FTS_SESSION_PREPARE=0`, `FTS_BLITZ_*`
  - **SESSION_NEW:** from a folder of stems (wav, flac, mp3, ogg, aiff; 120 bpm) or from a `.RPP` taken as it is, once.
  - **Not supported today:** DAWproject write. DAWproject read exists only in `interchange` (adapters worker): "converts without panicking".
- **Old tests:**
  - session-format rpp_roundtrip 15 (corpus: dawfile-reaper `tests/fixtures/*.RPP`, 7 files 3–11 KB; checks byte-for-byte, token signature, one line per edit)
  - session_roundtrip 15, fixed_lanes 5 (`Template-with-takes-lanes.RPP`, 180 KB), composite_envelope 4
  - project_loader 6, rpp_state 5 (`real_melda_mutility_chunk_decodes_to_dawstate`)
  - prepare 7, session_new 19 (`a_reaper_project_is_taken_as_it_is_once`, `every_audio_file_in_a_folder_is_a_stem`)
  - mix_export 3, engine-core `an_rpp_opens_as_its_session_file`
- **The check:** all of the above ported. Plus: the ROADMAP's manual claim (a 3.9 MB unedited RPP saves byte-identical) becomes a test on `unbreakable.comped.RPP` (4.9 MB, external; skipped visibly where absent) and on the in-repo `dynamic-template/fixtures/golden/template.rpp` (748 KB).
- **Size:** ~3,000.
- **Depends on:** rpp, dawproject, every contract.
- **Risk:** the patched-save token tree; plug-in chunk encodings.

#### items/shared
- **Old code:** standalone `item.rs`, `take.rs`, `take_reader.rs` (+`stretch_marker.rs`*); daw-proto `item/`, `take/` (+`stretch_marker/`*); engine-edit `item_actions.rs`. 2,542.
- **Behaviours:**
  - Items (28): get_items, get_item, get_all_items, get_selected_items, item_count, add_item, add_item_with_guid, delete_item, duplicate_item, set_position, set_length, move_to_track, set_snap_offset, set_muted, set_selected, set_locked, select_all_items, set_volume, set_fade_in, set_fade_out, set_loop_source, set_beat_attach_mode, set_auto_stretch, set_color, label, set_label, set_group_id, set_fixed_lane.
  - Takes (24): get_takes, get_take, get_active_take, get_all_active_takes, take_count, add_take, delete_take (CannotDeleteOnlyTake), set_active_take, set_name, set_color, set_volume, set_play_rate, set_pitch, set_preserve_pitch, set_start_offset, set_source_file, get_source_type, take markers ×6, run_take_rating_action.
  - StretchMarkers (7)*. FadeShape (7). SourceType: Audio, Midi, Empty, Video, Unknown. ItemEvent (10), TakeEvent (8). HitMark with MarkOrigin.
  - Actions:
    - ITEMS_SET{position, length, source_offset, lane, muted, volume_db, fade_in_ms, fade_out_ms, label}, ITEM_ADD, ITEMS_DELETE, ITEM_SPLIT
    - ARRANGE_MOVE, ARRANGE_TRIM, ARRANGE_SLIP, ARRANGE_SPLIT, ARRANGE_COPY, ARRANGE_DELETE, ARRANGE_EDIT, ITEMS_SELECT, TRACK_ITEMS, TRACK_COPY_TO_LANE
  - `apply_items(&[ItemOp])` under one lock.
- **Old tests:** item_ops 1, daw-proto lanes 2, stretch_marker 1; arrange_actions 3 (`every_arrangement_edit_comes_back_as_it_went`). **No per-method tests for Items or Takes.**
- **The check:** new: one test per action and refusal (the plan's contract rule). Split at 1.5 s of a 4 s item with fades gives two items whose concatenated render nulls against the original (≤ −120 dBFS).
- **Size:** ~1,300.
- **Depends on:** time, track.
- **Risk:** the contract is wider than "where, length, rate, fades, kind" (§4).

#### items/audio
- **Old code:** `render/item_mix.rs`, `render/stretch_render.rs`, `declick.rs`. 414.
- **Behaviours:**
  - Plays audio takes with volume, fades, loop source and start offset.
  - Play rate, pitch and preserve-pitch through stretch-pv; a drawn-out tail keeps its pitch.
  - Declick on jumps.
  - ARRANGE_FADE, ARRANGE_ITEM_VOLUME, ARRANGE_TAKE_VOLUME.
- **Old tests:** stretch_render 3 (`a_drawn_out_tail_keeps_its_pitch`), declick 3.
- **The check:** those ported. The plan's step 2 check ("a real REAPER project plays, and nulls against the old engine's render") is the reference render in §3.
- **Size:** ~600: it grows, because it reads through the `stretch` contract and `media`.
- **Depends on:** stretch, resample, media, audio, processor.
- **Risk:** the stretch-pv behaviour at rate ≠ 1 must match (another worker owns stretch).

#### items/midi
- **Old code:** standalone `midi.rs`, `render/midi.rs`, `timeline.rs`; daw-proto `midi/`. 2,317.
- **Behaviours:**
  - Midi service (54):
    - Takes and files: read_take, write_take, replace_range, read_midi_file, write_midi_file, create_midi_item.
    - Notes: notes, notes_in_range, selected_notes, note_count, add_note(s), add_notes_ppq, delete_note(s), delete_selected_notes, set_note_{pitch, velocity, position, length, channel, selected, muted}, select_all_notes, transpose_notes, quantize_notes, humanize_notes.
    - Events: CC, pitch bend, program change, sysex, channel pressure, poly pressure, note expression (add/delete/set each).
  - SMF read/write. NOTES_WRITE action. MidiEditEvent (7).
  - Host-timeline: a plug-in claims its track's MIDI and the track then delivers no item MIDI to its chain.
- **Old tests:** timeline.rs 4 (`a_claimed_track_delivers_no_item_midi_to_its_chain`), notes_actions 1. **The 54 Midi methods and the SMF codec have no tests.**
- **The check:** new: SMF round trip of the 4 keyflow test `.mid` files (music worker's fixtures, in git) is byte-identical after read→write. Quantize/humanize as pure functions with fixed seeds. MIDI item played by hand: a note at 1.000 s lands on frame 48,000 at 48 kHz in any block size.
- **Size:** ~1,500.
- **Depends on:** midi, item.
- **Risk:** sample-exact timing across block sizes.

#### engine/graph
- **Old code:** standalone `audio_engine/render/*` (minus envelope, automate, item_mix, stretch_render, midi), `ahead.rs`, `perf.rs`, `first_audio.rs`, `plugin_sleep.rs`; engine-core `measure/`, `render_ahead.rs`. 7,366.
- **Behaviours:**
  - Renders the project per block from a per-revision snapshot, so the audio thread never holds the project lock.
  - Folder/bus summing; solo semantics.
  - Plug-in delay compensation, including a latency that changes while playing (delays move without a click); a plug-in is told the song time of the audio it is handed.
  - Render-ahead: a second thread renders non-live tracks ahead (AheadPrefs depth_ms, chunk, guard_ms, edit_depth_ms, quiet_ms, fade_ms, floor_ms; `FTS_RENDER_AHEAD_MS`). An edit ahead is heard at once; a storm of edits never plays short; a locate restarts without a gap; arming plays on without a gap. TRACK_RENDER_LIVE, SESSION_RENDER_AHEAD.
  - Parallel track scheduling (`FTS_RENDER_THREADS`, `FTS_RENDER_AHEAD_THREADS`; Apple audio-workgroup workers): the many-thread render is the one-thread render sample for sample.
  - Plug-in sleep on silence (−150 dBFS; CLAP `EXT_SLEEP`): a tail rings out first, and the render nulls against one always running.
  - Live taps (LISTEN_LIVE ≤ 8 taps). Per-track cost (`track_costs`), first-audio latency, drop/xrun rings, poisoned-instance survival.
  - Loudness analysis (engine-core `measure/analysis.rs`):
    - BS.1770-4 integrated LUFS (stereo, 400 ms / 100 ms hop, −70 / −10 gates)
    - short-term max
    - true peak: 4×, 12-tap Hann sinc (**not** the Annex 2 filter)
    - peak, RMS (full-scale sine = −3.01 dB), crest
    - octave and third-octave bands
    - correlation, width, balance; floor −150; rounded to 0.01
- **Old tests:**
  - render/mod 24 (`live_input_routes_channel_into_track_bus`, `short_ring_zero_fills_and_counts_underrun`, `render_survives_poisoned_plugin_instances`, `soloing_folder_keeps_children_audible`, `ahead_and_live_together_are_the_whole_song`, `an_offline_render_keeps_the_song_it_began_with`)
  - ahead 20, pdc_tests 10, locate_pdc_tests 8, graph 7, part 5, parallel_tests 4 + parallel 2, sleep_tests 4, plugin_sleep 6, snapshot 2, schedule 1, print 1, perf 1, first_audio 1
  - the `alloc_count` allocator test
  - analysis 5 (LUFS −14.99 ±0.1 for a −18 dBFS-RMS 1 kHz sine; true peak ±0.2; RMS ±0.05; band ±0.5; correlation 1e-6)
  - Benches: `render_scheduler_bench`, `render_bench` example (p50/p99/worst block time vs deadline)
- **The check:**
  - Every test above ported, run with the allocator counting.
  - Declared latency measured with an impulse for each test plug-in.
  - New: EBU Tech 3341 test signals for LUFS (±0.1 LU), currently absent. Keep the old true-peak reading as the parity number and add the Annex 2 reading separately, so a change in reported values is a decision, not a drift.
  - Reference render (§3).
  - Benchmark with a bound: `render_bench` on the drum-kit fixture at 128 frames, p99 ≤ the old engine's p99 × 1.1 on the same machine.
- **Size:** ~5,500: graph, PDC, ahead and parallel scheduling are algorithms; snapshot plumbing shrinks a little.
- **Depends on:** processor, audio, midi, routing, time.
- **Risk:** **highest.** The old graph is audio-only and track-shaped; the plan's typed-port graph (audio, MIDI, DMX, video) is unproven (plan weakness 2), and render-ahead plus parallel plus PDC must all still null against the serial render.

#### engine/devices
- **Old code:** `audio` (io), `midi` (backends, hub), standalone `audio_engine/{mixer, duplex_engine, test_tone, mod}`, `live_midi`, `midi_input`; daw-proto `live_midi/`, `audio_engine/`; engine-core `audio_device.rs`. 8,873.
- **Behaviours:**
  - **Audio:**
    - Outputs and inputs via cpal (PipeWire, JACK, ALSA, CoreAudio); `DuplexBackend` for PipeWire (Linux), CoreAudio (macOS) and RemoteIO (iOS).
    - Sample-rate negotiation; device caps.
    - Built-in microphone refused unless allowed (`FTS_ALLOW_BUILTIN_MIC`).
    - RT priority 60/50; workgroups.
    - PipeWire: force_quantum, force_rate, device latency rules (ALSA drop-in), restart session manager, `pw-link` auto-link.
    - Duplex monitor (input/output peak, xruns).
    - Null output (`FTS_AUDIO_DEVICE=null`).
    - SESSION_AUDIO_DEVICE; prefs in `~/.config/fts/audio-device.json`; AudioIoPrefs fields: input/output device, rate, buffer, node name, main/phones pairs, phones mix, allow_builtin_mic, render_ahead.
    - AudioEngine service (7).
  - **MIDI:**
    - MidiPorts, MidiInput (subscribe), MidiOutput (send).
    - Backends: PipeWire, CoreMIDI, WebMIDI, midir.
    - PortSelector: Default, Id, NameContains, All. Filter combinators.
    - Hot-plug reattach; MIDI monitor (64); default input "Signal".
    - Hardware MIDI into armed tracks.
    - LiveMidi service (12).
    - Drum-map converter (StrataPrime, Fts, Ggd, Mm2): no folder.
  - The test tone.
- **Old tests:** set_audio 4, null_output 2, routing 4; **audio 0, midi 0**.
- **The check:**
  - New: the null device runs the callback at real time for 2 s, with no xruns counted.
  - A MIDI event codec property test: any event → bytes → event is identity.
  - Selector matching on names as `pw-link` prints them (byte for byte).
  - The platform backends can't be tested on CI. Each needs a manual smoke recipe, listed as "unverified" until run on Linux and macOS.
- **Size:** ~6,500: platform code is irreducible; the REAPER rule table (445) goes.
- **Depends on:** audio, midi.
- **Risk:** three platform backends, shell-outs that silently no-op elsewhere, iOS.

#### engine/plugin-hosting
- **Old code:** standalone `audio_engine/{plugin_host, vst3_host}`, `plugin.rs`, `plugin_loader`, `offline_fx`; clap-ext; signal-plugin-host; engine-mix `clap_host/` (minus signal). 7,928.
- **Behaviours:**
  - Host CLAP (clack-host) and VST3 (skeleton plus params), with state save/load.
  - Plug-in GUI open/close (`clap_gui`); parameters by name/text/value.
  - Main-thread pumping (`FTS_RENDER_CLAP_SERIAL`); sleep and tails.
  - Plug-in scanning in standard folders (`CLAP_PATH`, `VST3_PATH`, ~/.clap, /usr/lib/clap…).
  - FTS CLAP extensions:
    - `com.fasttrackstudio.host-actions/1`: a plug-in lists, describes and runs host actions, subscribes to topics, and loads files by blake3.
    - `host-events/1`.
    - `signal/1` and `signal-revisions/1`.
    - `host-automation/1`: a plug-in writes, reads and clears its own lanes; keep-user-edits.
    - `host-timeline/1`: binary stream magic `0x314C5446`, forward-compatible.
  - Offline VST3 render with params by name (`fx_render`, `omni_render`, `plugin_render`).
  - Built-in FTS processors registered as CLAPs (`register_builtin_clap`).
  - Hot reload (FX_RELOAD).
  - Edit-algorithm extensions: ENGINE_EXT_DEV, ENGINE_EXT_DEV_END, ENGINE_EXT_LIST, ENGINE_EXT_USE.
- **Old tests:**
  - clap-ext 16 (roundtrip 4, timeline_roundtrip 3, automation_roundtrip 2, automation 3, timeline 3 `a_longer_element_from_a_later_version_is_stepped_over`, lib 1)
  - engine-mix clap_host/tests 16 (**~9 skip silently without Signal Dev.clap**), clap_host/timeline 2 (1 ignored)
  - plugin_sleep 6
- **The check:** clap-ext 16 ported unchanged (they use in-test CLAPs). The clap_host tests rewritten to use in-test CLAPs so none can skip. A test that every extension id string is unchanged (wire). The `fx_render` example kept as a manual reference tool.
- **Size:** ~6,000.
- **Depends on:** processor, param, audio, midi.
- **Risk:** CLAP threading rules; JUCE/PACE plug-ins needing the macOS run loop; the plan names only CLAP (§4).

#### render* (to add)
- **Old code:** engine-listen minus align, perf_meter, audio_health, signal_offline. 7,274.
- **Behaviours:**
  - MIX_RENDER: WAV, 48 kHz, 32-bit float, stereo; default `Renders/<song>.wav`; from/to in bars, times or sections; `tracks` solo; `bypass_signal`; `exact`, `full`. It is the window's Render button.
  - MIX_MEASURE: from..to ≤ 600 s, 1 s preroll, 1024-frame blocks, PDC, per-track tap and master figures.
  - LISTEN, LISTEN_HITS, LISTEN_RENDER (WAVs to `/tmp/listen/`), LISTEN_AB, LISTEN_BLOCK, LISTEN_CACHE.
  - Listen points: input, pre-fx, `fx:<n>:in|out`, post-fx, post-fader, `block:<id>:pre|post`.
  - Partial render cache (32 GB default, `STUDIO_LISTEN_CACHE_MB`): a measure after a change renders only what changed and reads as a whole render.
  - Render worker:
    - `daw-extension --render-worker`, Unix-socket JSON lines (song, update, run, ping).
    - Mode: Process (default), Auto, Worker.
    - Errors `plugin_crashed` and `worker_timeout` (1800 s).
    - An agent's render goes to the worker and the app's stays.
    - A crash is laid at the innermost plug-in bundle on the stack.
  - SVG/PNG plots (waveform, spectrogram, third-octave, hit overlay).
  - `reference` bin: mix minus guide tracks → `Media/Reference.wav` + Ogg proxies.
  - Cancellable jobs: SESSION_JOBS, SESSION_JOB_CANCEL; a cancelled measure stops and says so.
- **Old tests:** mix_measure 12 (`tracks_of_different_plugin_latency_stay_sample_aligned_at_their_folder`, `a_measure_after_a_change_renders_only_what_changed_and_reads_as_a_whole_render`; whole vs incremental 1e-6), render_worker 10 (policy/crash parsing only), listen/render 9, listen/measure 5, ab 1, live 1, plot 1, listen 1; render_worker_tests 2 (studio-engine).
- **The check:** those ported. New: **a real render-worker test**, which the old doc promises and doesn't have: a fixture rendered in the worker equals the in-process render bit for bit. MIX_RENDER of each fixture session is the reference render (§3).
- **Size:** ~4,000.
- **Depends on:** graph, every project feature.
- **Risk:** isolation defaults; cache memory bound.

#### editing-tools* (to add)
- **Old code:** engine-edit (minus item_actions, track_regions, take_rank, vocal_level, key_change), engine-core kit/hit_index/drum_reference/fundamental/audio_window, engine-mix algorithms, daw-edit, engine-domain comping. 18,826.
- **Behaviours:**
  - **Hits:** HITS_DETECT, HITS_SETTINGS, HITS_LIST, HITS_EXPLAIN, HITS_ADD, HITS_REMOVE, HITS_MOVE, HITS_MARK, HITS_RENEW_IDS, HITS_AUDIT, HITS_DELETE, HITS_PLACE, HITS_STRETCH. Settings in `<config>/fts/hit-detect.json`: trust Auto/Trigger/Mic, threshold_db, crest_db 5, retrig_ms 40, trigger_under_db 24.
  - **Zones:** ZONES_LIST, ZONES_ADD, ZONES_EDIT, ZONES_FIND.
  - **Drum edit:**
    - DRUMS_APPLY, DRUMS_PLAN (asks `daw.edit` ^0.3; 20 s then built-in), DRUMS_FIX, DRUMS_REVERT, DRUMS_REQUANTIZE (`fts.quantize_plan`), QUANTIZE, DRUMS_GROOVE
    - DRUMS_EDIT_SETTINGS / DRUMS_EDIT_SET: grid, grid_scan, grid_tolerance_ms, target Guided/Reference/Grid, window_ms, sure_ms, tolerance_ms, strength, lead_ms, xfade_ms, stretch_gaps_ms, fills Skip/Include/Only; stored in `<config>/fts/drum-edit.json`
    - DRUMS_EDIT_EXPORT (`{stem}.drum-edit.{date}.json`, format `studio.drum-edit/1`)
    - DRUMS_BARS, SLICES_LIST, DRUMS_REVIEW, DRUMS_COMPARE, DRUMS_REFERENCE, DRUMS_REFERENCE_MAP (`fts.drum_map`)
    - DRUMS_HITS_MIDI, DRUMS_HITS_CHECK, TRACK_RESTORE_MIDI
    - DRUMS_EDIT_LANES, DRUMS_PLAY_LANE, DRUMS_GROUP, DRUMS_TRIGGERS, DRUMS_TRIGGERS_FROM_MICS, DRUMS_VERBS, DRUMS_REMOVE (Destructive)
    - DRUMS_SAMPLES, DRUMS_SAMPLES_ALIGN (signal)
    - DRUMS_LEVEL, DRUMS_FUNDAMENTAL (Kick/Snare/Tom), DRUMS_BENCH
    - EDIT_SCOPE, EDIT_QUANTIZE, EDIT_REVERT, EDIT_LEVEL
  - **Comping:** COMP_KEEP, COMP_MAIN (`fts.comp_kept`, `fts.comp_main`), COMP_CANDIDATES, COMP_CYCLE, COMP_CHOOSE, COMP_BEST, COMP_SEAMS, COMP_SEAM_TRIM, TRACK_LANE_STEP, TRACK_COMP_FROM_LANE.
  - **Hit flags:** false-double within 50 ms / 6 dB; bleed within 15 ms / 6 dB.
- **Old tests:** drum_apply 19 (`a_whole_song_solves_well_inside_a_second`: wall clock < 250 ms, flaky), trigger_from_mics 7, edit_reads 6, drum_plan 5, edit_revert 4, hit_place 4, hit_flags 3, drum_map_set 2, hits 2, hits_midi 1; daw-edit 10 (`a_02_request_and_answer_still_read`, `a_030_fill_and_its_report_still_read`). Tolerance 1e-9 s on times.
- **The check:** those ported. The 250 ms wall-clock test replaced by an operation-count bound or kept as a benchmark with a bound recorded per machine.
- **Size:** ~12,000: algorithms dominate.
- **Depends on:** item, take, track, `dsp/analysis` (hits, other worker), stretch.
- **Risk:** hit ids change each detection (change lists re-match by piece + take + time); state in ext keys; settings are per machine, not per song.

#### session/sync
- **Old code:** live-doc, session presence, session-sync (relay, hold, drift, align, net), engine-collab collab, studio-engine shared_actions. 5,135.
- **Behaviours:**
  - DocSync over vox:
    - SyncDown Attached/Update/Part, SyncUp Update/Part.
    - MAX_FRAME 16 MiB; parts complete by the next frame.
    - An empty joiner is seeded shallow; a reconnecting joiner gets updates since its VV and sends what the host lacks.
  - DocPresence: EphemeralStore and the host clock; keys `<peer>/state|pointer|play`; pointer ≤ 30 Hz, state 150 ms; interpolation 100 ms.
  - Relay: same-lineage check; FRAME 8 MiB; hold while locked; edits passed back and forth make nothing twice.
  - Set host: a doc per song plus one presence; `session_id` UUIDv5 ns `6a1f0c3e-8d2b-4f5a-9e7c-1b3d5f7a9c2e`.
  - Actions:
    - SESSION_TOGETHER, _SHARE, _JOIN{ticket `fts-session:<endpoint>/<set uuid>/<pass>`}, _LEAVE, _TRANSPORT, _LOCK (file `live-sync-locked`)
  - LiveFrame (hosting, ticket, peers, people, notices). Env `FTS_COLLAB_*`.
- **Old tests:** live-doc 7 + presence 8 (`two_joiners_and_the_host_end_up_with_one_doc`), session sync_e2e 1, doc 9 (`two_people_editing_two_extensions_converge_and_keep_both`, `undo_takes_back_my_extension_edit_and_not_yours`), relay 6, hold 3, drift 4, align 4, engine-core set/tests 5 (`a_hosted_set_is_joined_through_the_project_file_with_one_bridge_a_song`). **At most 3 peers; no loss.**
- **The check:** those ported. New: the guide's convergence test (100 copies, 600 edits, 20 % loss).
- **Size:** ~3,000.
- **Depends on:** presence, document, carriers.
- **Risk:** frame limits vs the 64 MiB WebSocket; the wire variant order is protocol.

#### session/transport-link* (to add)
- **Old code:** daw-transport-sync; session sync/lead/clock; session-sync transport/clock; standalone transport_sync; daw-sync link/ (Ableton Link). 2,387 (+515).
- **Behaviours:**
  - Follower with DriftController (deadband, convergence, max rate deviation, locate threshold); Correction: Hold, Rate, Locate, Stop.
  - ClockEstimator (NTP four timestamps, IQM); BufferClock DLL; PublishGate; AudioSnapshot never torn.
  - SharedTransport `session/transport` (DRIFT_TOLERANCE 30 ms, SETTLE 150 ms, SWITCH 3 s); SessionClock pings 10/s.
  - Leader on port 4142 (`FTS_DAW_LEAD_PORT`, LAN with `FTS_DAW_LEAD_LAN=1`) publishing `lead/play`.
  - Deck follows the Architect playhead.
  - Ableton Link (Off/Puppet/Master): not wired into today's engine path *(inferred: only through daw-sync, whose users are REAPER-side)*.
- **Old tests:** transport-sync 8 (sim 5: LAN within a few samples, internet < 1 ms without jumps, offset found through asymmetric jitter, stop propagates, never torn; gate 3), session sync_sim 5 (same), follow 5, lead 3, gate 3, TransportSync 3.
- **The check:** sim tests ported once (drop the copy); same parameters (offset 7.3 s, 80 ppm, jitter 0.8/0.3 ms and 10/4 ms, 40 s, seed 7).
- **Size:** ~1,200.
- **Depends on:** transport.
- **Risk:** low; pure maths.

#### session/rooms* (to add)
- **Old code:** room, engine-collab room. 2,079.
- **Behaviours:**
  - `<Studio>/Rooms/<room>.room` JSON and `Lobby/<room>.lobby`; links `https://fasttrackstudio.app/join/<room>` and `fasttrackstudio://join/<room>`; `doc_id` UUIDv5 ns `3b8e51d2-7c04-4e19-a6f3-0d92c5e718ab`.
  - Leader-only writes; guests follow and can't edit; the pass is presented as a bearer and never printed; practise mode.
  - Actions ROOM_CREATE, ROOMS, ROOM_LEAD, ROOM_LOAD, ROOM_JOIN, ROOM, ROOM_LEAVE; `Studio --join <link>`.
- **Old tests:** room 23 (`the_leader_admits_only_who_presents_the_rooms_pass`, `a_guest_follows_edits_nothing_and_is_known_again`); daw-extension tests/room 2 (two real engines); apps/studio web_room 3 (ignored, browser).
- **The check:** those ported; the two-engine room test runs on every PR as today ("Fixture sessions and a room over MCP").
- **Size:** ~1,500.
- **Risk:** iroh specifics.

#### session/carriers
- **Old code:** studio-engine gate (232); live-doc and room are carrier-agnostic over vox.
- **Behaviours:**
  - Engine control: Unix socket `$XDG_RUNTIME_DIR/fts/engine-<pid>.sock` (0600).
  - `ws://ADDR/vox` with token (`<config>/fts/engine-token`, `FTS_ENGINE_TOKEN`; header or `vox.bearer.<token>` subprotocol; 401 without).
  - iroh peers admitted only from `engine-peers.json`; fail-closed.
- **Old tests:** gate 4 (`a_websocket_without_the_engines_token_is_refused`, `an_iroh_peer_the_engine_does_not_admit_is_refused`, `the_token_is_minted_once_and_readable_by_this_user_only`).
- **The check:** gate 4 ported.
- **Size:** ~400 plus the plan's ws-link/gossip-link.
- **Risk:** the plan says iroh-gossip; today is a direct iroh vox dial (§4).

#### session/telemetry
- **Old code:** studio-otel, engine-core telemetry and edit_trace, studio-engine perf, engine-listen perf_meter and audio_health, daw-proto diagnostics. 1,736.
- **Behaviours:**
  - OTLP http/protobuf: `OTEL_EXPORTER_OTLP_(TRACES_)ENDPOINT`, else the baked `STUDIO_OTLP_ENDPOINT` + token.
  - Metrics `studio.action.duration`, `studio.action.calls`, `studio.render_worker.restarts`, `session.audio.sources`, `session.audio.source_bytes`; `keep=true` tail sampling.
  - Crash span; PERF_RECENT (512-span ring).
  - SESSION_PERF (REAPER-style perf meter); SESSION_AUDIO (2 s health window); PerfFrame.
- **Old tests:** studio-otel 9 (`shipped`: a local collector receives the bearer), telemetry 6 (1 ignored), perf_meter 3, audio_health 3.
- **The check:** those ported; metric names kept or renamed in one list with a test.
- **Size:** ~600.

#### control/actions* (to add) and apps
- **Old code:** studio-engine actions, mcp, view_host, engine_host, live, set_actions, timeline/page; engine-collab agent; daw-extension; engine-runtime client/studio_engine/link; apps/studio. control 2,179; apps (engine) 6,777; apps (studio) 26,367.
- **Behaviours:**
  - **One Action List** (architect ActionList): ~290 ids *(inferred count; not run)*. Each has meta (id, MCP name, title, description, group, keys) and an Effect: ReadOnly, Mutating or Destructive.
  - **MCP:**
    - The tool name is the action id; generic tools actions, describe, run, batch, script, watch; AGENT_RUN{id, args, if_revision, step}.
    - Engine MCP on 127.0.0.1:47811 (`FTS_MCP`, `FTS_MCP_PORT`, `FTS_MCP_TOKEN`, `FTS_MCP_PRIVATE`); discovery `~/.config/fts/session-mcp.json`; refuses browser origins.
    - Studio's own MCP on a random port with a per-launch token; `studio-mcp.json`; it forwards every engine action through DAW_ACTIONS/DAW_RUN.
  - **Engine binary:**
    - `daw-extension` with no argument is the launcher (attach or spawn as a systemd user service); `--engine`, `--stop`, `--status`.
    - Registry `<config>/fts/engines/studio-<pid>.json` (pid, socket, mcp, ws).
    - `--reopen` via `last-open.json`; a window spawns the engine when none is found (`FTS_ENGINE=spawn|attach`); an engine of another build is replaced unless only attaching.
  - **EngineView link** (window ↔ engine):
    - 14 calls: run, apply, take_window, window_actions, answer, ran_in_window, waves, detail, automation, item_changes, journal_now, song_facts, playheads, show_edit.
    - 10 streams: set, overlays, marks, streams, jobs, perf, live, edits, changes, queued.
  - **Set:**
    - SESSION_OPEN (song, version, .session or setlist), SESSION_OPENING, SESSION_SONGS, SESSION_SONG, _NEXT, _PREV, SESSION_LIVE (roll-on: 0.5 s before a song's end the next is scheduled to start on its sample), SESSION_CLOSE, SESSION_SONG_SET.
  - **Studio app:**
    - CLI `--version`, `--crash-test`, `--join <link>`.
    - App actions STUDIO_* (orgs, sets, library, session open/close/view, playback, next/previous, records, engine, rig windows, ext dev, update) and THEME_*.
    - Control socket `studio.sock`, Luau SCRIPT_RUN, app-shell `shot`.
- **Old tests:**
  - actions/mod 4 (`the_list_registers_cleanly` with `validate()` + `probe_hostile_args()`)
  - tests/it engine_headless 1 (`a_headless_engine_is_driven_through_its_action_list`), view_link 1, gate 4, live 7 (`the_hand_over_is_scheduled_just_before_the_end`)
  - engine-runtime link 10
  - daw-extension fixtures (12 test modules), unbreakable, room
  - apps/studio 203 (15 integration, all `#[ignore]`, run by Just recipes)
- **The check:**
  - `the_list_registers_cleanly` and the hostile-args probe ported.
  - **A parity test over the action list:** the set of ids registered by the new engine ⊇ the ids in Appendix B, minus those marked dropped in this file. Today's list is printed from the old engine once (`run {id:"SESSION_ACTIONS"}` or the MCP `actions` tool) and committed as the golden list.
  - The fixture harness (`just test-fixtures`) passes against the new engine binary.
- **Size:** control ~1,000; engine app ~1,500; studio app ~6,000 in this repo.
- **Risk:** registration is split across crates today (track_regions, perf_meter and the runtime actions are registered from places other than their crate's `register`), so a list built per crate misses ids.

### 2c. Items held by other workers, fed from this slice

- **items/chord-charts:**
  - keyflow-session: chart text `ext:keyflow:t:chart` and typed lanes `keyflow.bars|chords|rhythm|cues|dynamics`, schema 2, one-time `.kf` import "Import chart from <file>"; 40 tests.
  - engine-domain guide: click/count/cue MIDI generation, GuideEngine, samples `FTS_GUIDE_SAMPLES` or `~/.config/fts/guide-samples`, notes 60–65 click, 72–79 count, 84–102 cues; TTS cues via cbx.
  - engine-domain keyflow: CHART_APPLY rebuilds tempo, meter and sections.
  - engine-runtime guide_instrument; daw-extension chart (SESSION_CHART).
- **items/lighting-cues:**
  - ignition-session: lane `ignition.cues`, item `ignition.cue` at its bar in musical time, untimed cues, cues follow tempo edits and the transport; 6 tests.

---

## 3. Reference projects

### What exists

| project | where | size | in git? | what it exercises | used by |
|---|---|---|---|---|---|
| Six fixture sessions: arrangements, chart-repeats (+`.kf`), drum-kit, markers-only, multitrack-click, same-name | `crates/studio-engine/extensions/daw/tests/fixtures/sessions/<name>/` (`<name>.RPP` 243–2,428 B + `fixture.toml`) | 216 KB total | yes (plain blobs; no LFS, no `.gitattributes`) | Open, play, tempo, sections, arrangement branches, drums, fx chain, routing, offline, speed budgets (`speed.toml`). **Media is generated at test time** from `fixture.toml` (click at bpm, tones at Hz/dB, seconds) | `just test-fixtures`; PR CI "Fixture sessions and a room over MCP" |
| `new/from-rpp/Waltz.RPP`, `setlists/fixtures.setlist` | same folder | 796 B, 357 B | yes | new session from RPP; a setlist of five places | same |
| `multitrack-click.RPP` + rig-store | `apps/studio/tests/it/web_boot/` | 52 KB | yes | the web build opens and plays (media synthesized, Ogg proxies) | `just test-web-boot` (ignored) |
| **Unbreakable** (the owner's song) | `/run/media/AudioHaven/Project/Crescendum-Rockstars-SESSIONS-2026-10-08/Crescendum/unbreakable/unbreakable.comped.session` | 455 MB (+ `unbreakable.comped.RPP` 4.9 MB, `Media/`) | **external**; present on thebattleship (checked) | A real comped multitrack with plug-ins; budgets: open 7 s, first audio 70 ms, first LISTEN 3.5 s, whole-song MIX_RENDER (55 s measured 2026-11-25) | `just test-unbreakable` (`#[ignore]`; `FTS_UNBREAKABLE`) |
| Crescendum setlist | `/home/cody/Drive/Studio/Setlists/Crescendum.setlist` | — | external | the set around Unbreakable | same |
| Always On Time (21 stems) | `/Volumes/build-disk/development/sessions/Always On Time/Always On Time.RPP` | — | external; **absent on thebattleship** (checked) | session_roundtrip | `DAW_SESSION_RPP` |
| RPP parser fixtures | `crates/studio-engine/adapters/reaper/dawfile-reaper/tests/fixtures/` (7 files, 3–11 KB) and `resources/Template-with-takes-lanes.RPP` (176 KB) | small | yes | RPP round trip, lanes | session-format tests |
| dynamic-template golden | `.../adapters/dynamic-template/fixtures/golden/template.rpp` (748 KB), `vocal-fx.rpp` (32 KB) | | yes | organize; a large real-shaped RPP without media | `just daw-template` |
| DAWproject fixtures | `.../adapters/interchange/tests/fixtures/dawproject/` (20 zips; 14 × ~459 KB audio, 6 × <1.3 KB) | ~6.5 MB | yes | DAWproject read (other worker) | interchange tests |
| Ableton, Pro Tools fixtures | adapters/{ableton,protools}/tests/fixtures | up to 960 KB | yes | other worker | |
| Guitar DI WAVs | `signal/rigs/guitar/default-config/di/*.wav` (376–516 KB) | | yes | real audio (other worker) | |
| Tempo-map songs | `TEMPO_MAP_SONGS` default `/run/media/Development/vaults/tombrooksmusic/Projects/Merry and Bright 2026/songs` | | external | tempo-map extension (not ported) | |

**No real multitrack song with its audio is in the repository.**

### Proposed reference set for the whole-engine render

1. **The six fixture sessions + Waltz**, with their generated media. These are deterministic and run in CI.
   - Compare the old and new MIX_RENDER of the whole song.
   - **Tolerance:** sample-aligned null with peak residual ≤ −120 dBFS (≤ 1e-6), and integrated LUFS within 0.01 LU. There are no third-party plug-ins, so anything louder is a real difference *(proposed; float summing order may need relaxing to −100 dBFS, decided once and written down)*.
2. **drum-kit with its fx chain** at three block sizes (64, 128, 1024) and with render-ahead on and off. Every render must null against the others (the old engine's own claim, `ahead_and_live_together_are_the_whole_song`).
3. **Unbreakable**, external, thebattleship only, skipped visibly where the file is absent.
   - The whole song, plus `MIX_RENDER {from:"IN", to:"OUT end"}` as the Unbreakable sequence does.
   - **Tolerance:** integrated LUFS within 0.1 LU; true peak within 0.2 dB; per-track post-fader null ≤ −90 dBFS for tracks with no third-party plug-in; correlation of the masters ≥ 0.999.
   - Plug-ins with free-running modulation can't null, so they are listed by name and compared by loudness only *(proposed)*.
4. **The dynamic-template golden `template.rpp`** for the RPP → open → save byte-identity check. It has no media, so it is not rendered.

### How the old engine renders one today

**There is no one-shot render command.** The paths that exist:

1. **MIX_RENDER on a running headless engine.** This is what `just test-unbreakable` does (`extensions/daw/tests/unbreakable/{engine,mcp,sequence}.rs`), and it renders every FX including hosted CLAPs.
   - **Build:** in a separate checkout of `6985ad98f`, never in the read-only one:
     ```sh
     cargo build --profile desktop-dev -p daw-extension
     ```
   - **Start the engine:**
     ```sh
     T=$(mktemp -d)
     FTS_AUDIO_DEVICE=null FTS_MCP_PORT=0 FTS_MCP_PRIVATE=1 FTS_RENDER_WORKER=process \
     FTS_DAW_ENGINE_DIR=$T/engine FTS_ENGINES_DIR=$T/engines FTS_DAW_LEAD_PORT=0 \
       target/<triple>/desktop-dev/daw-extension --engine &
     ```
   - **Find the MCP URL:**
     ```sh
     MCP=$(jq -r .mcp $T/engines/studio-*.json)
     ```
   - **Call `run`:**
     ```sh
     call() { curl -s "$MCP" -H 'content-type: application/json' -H 'accept: application/json' \
       -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"run\",\"arguments\":{\"id\":\"$1\",\"args\":$2}}}"; }
     call SESSION_OPEN '{"path":"<song>.session"}'   # or a .setlist, then SESSION_SONG {"to":"<n>"}
     # poll until SESSION_OPENING reports every song open
     call MIX_RENDER '{"to_file":"/tmp/ref/<song>.wav"}'
     ```
   - **Output:** 48 kHz, 32-bit float, stereo.
   - **Caveats:** `FTS_DAW_LEAD_PORT=0` and the bare curl POST without `initialize` are *(inferred)*. The harness passes a free port and posts `tools/call` directly. The `jq` step is mine; the registry file holds `mcp`.
2. **`reference` bin:** `target/<triple>/desktop-dev/reference "<song folder | .session | .RPP>"`.
   - It writes `<song>/Media/Reference.wav` (mix **minus guide tracks**, 48 kHz f32) **into the song folder**, plus proxies. It takes no flags.
   - If the song already has a Reference.wav, it only makes proxies.
   - Whether hosted CLAP chains render on this path is unknown *(inferred: probably not, it uses the plain ProjectRenderer)*.
   - Not suitable for references without copying the song first.
3. **`listen-bench <song.session> <script>`** with the line `MIX_RENDER {"to_file":"/tmp/x.wav"}`: no server needed *(inferred; the action is on its list, but this is undocumented and untested)*.

Nothing was built or rendered tonight (hard rule 2). The first old-engine reference renders still have to be made.

---

## 4. What the plan gets wrong or misses (this slice)

### Old crates the "Where today's code goes" table doesn't mention

- **daw:** daw-audio-graph (dead), daw-allocator, audio, fts-sample, midi, daw-clap-ext, signal-plugin-host, daw-transport-sync, daw-sync, daw-test-macro.
- **engine:** engine-sync, engine-host, studio-engine (implied as the assembly, not named).
- **proto:** daw-view (only `daw-view-kit` is named), daw-timeline, daw-edit, daw-module, dock-model, studio-proto.
- **session:** session (the primitive), song, song-file, keyflow-session, ignition-session.
- **util:** fts-account, fts-version, rig-discover, studio-otel, utils.
- **extensions, web, vendor:** daw-extension (**the engine binary today**), pitch-ext, rhythm-ext, rig-extension, studio-tempo-map, web-audio-worklet, chatterbox-rs.
- **apps and xtask:** apps/studio, every xtask crate.

### Behaviours with no folder in the plan

1. **Set engine and live roll-on.** Several songs play on one output, and the next starts on its exact sample (`set_audio`, `schedule_handoff`, SESSION_LIVE, LEAD 0.5 s). This **contradicts the default "the engine doesn't know what a setlist is"**. At minimum the engine must accept a queued next project and hand over sample-exactly.
2. **Mix snapshots and variants**, including blind A/B and loudness-matched trims (2.7k lines, 18 tests).
3. **Agent listening and measurement:** LISTEN* and MIX_MEASURE, the partial render cache and plots. `render` is in "to add", but listening at a point is more than render.
4. **Render isolation:** the render worker process, and crash attribution to a plug-in bundle.
5. **Phones/IEM bus and the built-in metronome click** (12 ms G6/C6 burst) and count-in on the aux render. No routing or devices folder names them.
6. **Guide without a chart.** Click and count tracks (FTS_SESSION_GUIDE: generate_click_track, generate_cue_tracks) are generated for songs with no chart. The plan's guide lives only under `items/chord-charts`.
7. **Key track and transposition:** SONG_KEY (pitch-shifts takes, writes a KEY track and the chart), and set_key_* in REAPER.
8. **Vocal leveler** (VOCAL_LEVEL, LEVELER, RELEVEL, LEVELER_SET: gate, de-breath, ride, de-ess lanes) and drum clip-gain leveling (DRUMS_LEVEL). The DSP side is in "dsp/vocal-leveling (to add)", but there is no editing-side folder.
9. **RPP export** (MIX_EXPORT) and the RPP patched save. `project-import` is import only; writing a REAPER file back is a feature users have.
10. **Ableton show split** (`show-split`, SESSION_NEW from `.als`).
11. **Media streaming, share links and offline setlist download:** Ogg proxies, sparse reads, SETLIST_DOWNLOAD{keep}, stream quality, Reference-capped listening.
12. **VST3 hosting and plug-in scanning.** `clap-host` is the only host in the plan, but users have VST3 chains (`vst3_host`, `fx_render`).
13. **FTS CLAP extensions** (host-actions, host-events, host-automation, host-timeline, signal, signal-revisions). They need a crate, e.g. `plugin-extensions`, a library under `engine/plugin-hosting`.
14. **Engine extensions:** out-of-process extensions that use `fts.session` (DAW_READ/WRITE/STRUCTURE with grants) and the `daw.edit` algorithm providers (ENGINE_EXT_*). The plan doesn't say how a third-party process talks to the engine.
15. **Ext state** (global, project, track key/value). Song state for mix, comping, drum map, quantize plan, leveler and POIs lives in it. The plan's contracts have nowhere to put arbitrary per-project data.
16. **Batch op program** (BatchExecution, `daw op`/`daw batch` JSON shape) and conditional agent edits (`if_revision`).
17. **Checkpoints, alternatives, arrangement branches, backups, autosave, safety net, history restore.** The plan's `document` says "saving, syncing, undo", which is narrower.
18. **Web engine:** `studio-engine` in the browser page with an AudioWorklet (`web_engine.rs`, 1.2k; `audio_engine/web.rs`; web_boot tests). The plan has `studio-web` for screens only.
19. **Per-track CPU meter, SESSION_PERF, SESSION_AUDIO health, first-audio latency.**
20. **Audio accessors** (read a mixed track as samples) and the project digest (save verification).
21. **POIs and per-track markers/regions** (Grid, NoQuantize, Fill, Note).
22. **MIDI drum-map converter** (e-kit to library maps).
23. **PipeWire/ALSA tuning and the built-in-mic refusal.**
24. **The `song-file convert` migration tool**, and reading the three older `.session` generations (Styx folder, pair, ARCHDOC).
25. **engine-host only (not ported, recorded so the drop is deliberate):** CLI `proxies`, `peaks`, `import <dir>`, `guide-library`, `lyrics fetch` (LRCLIB), `player`, `vault-sync`; and the legacy Session GUI (iOS/watchOS paths).
26. **Tempo mapping from stems** (studio-tempo-map), **pitch correction** (pitch-ext) and the rhythm `daw.edit` provider. None is bundled today, but DRUMS_PLAN depends on the last.

### Contracts that will be wider than planned

- **track:** the plan says "id, name, order, folder; knows nothing about what's on it". Today's Tracks service also carries lanes (count, play mask, names), comping (areas, comps, active comp), 10 group families with roles and modifiers, record input and arm, input monitor, polarity, render_live, TCP height, visibility, channel count, automation mode and ext state. Most of these must live somewhere; lanes and comps belong in `take` or `item`, groups in `mixer`, but the track row is still wider than four fields.
- **item:** also carries fixed lane, snap offset, lock, group id, loop source, beat-attach mode, auto-stretch, colour and label.
- **take:** take markers (with hit marks and origins), stretch markers and modes, pitch, preserve-pitch, start offset, source type and ratings.
- **fx-chain:** three chain contexts (track, input, monitoring), a container tree (serial/parallel, channel config, enclose/explode), presets, named config, base64 state chunks, chain chunk text, modulation and silence.
- **automation:** 11 envelope types (including send and take envelopes), pooled automation items, 7 modes, global override and lanes.
- **transport:** time selection, metronome, varispeed, record mode, stop behaviour.
- **midi-item:** 54 edit methods across 8 event kinds and note expressions.
- **The `processor` graph:** today's graph needs render-ahead, parallel lanes, plug-in sleep, live taps and offline copies with their own solos. The plan's graph says "runs processors in order".

### Other mismatches

- **Carriers:** the plan's `gossip-link` (iroh-gossip) doesn't match today. Collab and rooms dial iroh vox directly, with a host-and-spoke shape. Decide before porting `room`.
- **No LUFS meter exists today.** The plan's `meter` ("LUFS, true peak, correlation") is new work for live metering. The offline analysis exists in engine-core, with a non-standard true peak.
- **No DAWproject write anywhere, and DAWproject read only "converts without panicking".** The plan's `dawproject` "read and write" is mostly new work.
- **`daw-proto` depends on `midi` and `daw-transport-sync`** (studio-engine crates), and `daw-view` (a "contract") depends on daw-standalone and dsp. Porting either as-is ports the problem.
- **Plan weakness 8 (documents change shape)** is already live: schema-4 engine docs and schema-1 session docs exist on users' disks. Migration is needed for the first release, not the second.

---

## 5. Tests that don't test, today

They count toward 1,408 but pass without doing anything where a file or plug-in is missing. The new suite should skip them visibly (`#[ignore]` with a reason) rather than return early.

- **Return early without Signal Dev.clap or a CLAP** (`SIGNAL_DEV_CLAP`): engine-mix clap_tests 4, signal_kit 1, clap_host ~9, signal_offline 3, signal_offline_level_tests 1.
- **Return early without a real song:** `FTS_OPEN_SONG` (engine-sync `a_real_song_*`), `STUDIO_FOLD_SONG`, `KF_CHART` (keyflow-session scratch 4), `DAW_SESSION_RPP`, `DAW_RPP_CORPUS`, `FTS_UNBREAKABLE`.
- **Ignored measurements:** `what_finding_every_instance_costs`, `what_a_still_song_costs_at_idle`, `signal_kit_speed`, `otlp_self_test`, `a_real_song_tidied_and_folded`.
- **Integration tests:** all 15 in apps/studio `tests/it` are `#[ignore]` and run only by Just recipes.
- **Wall-clock flake:** `a_whole_song_solves_well_inside_a_second` (< 250 ms).

## 6. What couldn't be determined

- **The exact Action List.** ~290 ids comes from a static scan, not from running the list. Producing the golden list needs the old engine running once (§2b control/actions).
- Whether `reference` renders hosted CLAP/Signal chains, and whether `listen-bench` runs MIX_RENDER.
- **The pan law** the old mixer applies (read from `render/node.rs` during the port).
- Which plug-ins Unbreakable uses, and whether the new engine can load them.
- **The per-feature old-line figures** are an apportioning by file (Appendix A). Files that hold two features are counted under one.
- **"New" sizes are estimates,** not measurements.
- No old-engine render was produced tonight; making one needs a build of the old tree in a separate checkout (§3).

---

## Appendix A. How the per-feature numbers were made

Each `.rs` file in the slice is counted with `count.py`'s own `count_file` (the same test rules) and assigned to one feature by the longest matching path prefix. The script was run from `/tmp` and is not committed. Its full prefix table is reproduced in condensed form below so the numbers can be rebuilt. It sums to **282,008**, with nothing unmapped except test-only files of 0 code lines.

| bucket | code |
|---|---|
| apps (studio) + app-shell | 26,367 |
| project/document | 22,591 |
| editing-tools* | 18,826 |
| instruments (other worker: signal-proto, signal-*, rig-extension, rig-discover, signal kit/rig actions, signal_offline) | 17,104 |
| app-shell (engine-domain setlist/song/vault_sync, engine-project setlists, studio-proto, dock-model, fts-account, utils, daw-proto dawfile, session mix_phases, fts-sample dialog) | 15,479 |
| screens (views worker) + apps link (daw-view minus view.rs, daw-timeline minus cursor) | 10,873 |
| frame repo (frame-cli, frame-mcp) | 10,163 |
| not ported: engine-host | 9,664 |
| engine/devices | 8,873 |
| engine/plugin-hosting | 7,928 |
| engine/graph | 7,366 |
| render* | 7,274 |
| apps (engine) | 6,777 |
| not ported: daw-control | 6,566 |
| items/chord-charts (guide: engine-domain guide/, guide_instrument, cbx) | 6,112 |
| project/media | 5,637 |
| music (other worker: kf, chart-import) | 5,597 |
| session/sync | 5,135 |
| project/import | 5,102 |
| project/fx-chain | 4,795 |
| project/tempo | 4,320 |
| instruments/sampler (fts-sample signalpack engine) | 3,864 |
| project/tracks | 3,779 |
| not ported: daw-sync | 3,257 |
| project/automation | 3,226 |
| media-streaming* | 3,208 |
| screens / app-shell (engine-runtime client/) | 3,170 |
| step 0 CI (xtask/workflows) | 2,943 |
| mix-snapshots* | 2,742 |
| items/shared | 2,542 |
| session/transport-link* | 2,387 |
| items/midi | 2,317 |
| not ported: web engine | 2,307 |
| not ported: wasm (worklet, standalone web) | 2,248 |
| items/chord-charts (chart document: keyflow-session) | 2,202 |
| control/actions* | 2,179 |
| not ported: REAPER/app-shell (engine-domain rest) | 2,158 |
| session/rooms* | 2,079 |
| items/chord-charts (chart apply: engine-domain keyflow/) | 2,031 |
| project/markers | 1,961 |
| session/telemetry | 1,736 |
| project/transport | 1,597 |
| project/recording | 1,566 |
| project/routing | 1,503 |
| not ported: REAPER (allocator, test-macro, audio proto, daw-module, devtools, session-reaper) | 1,249 |
| not ported: REAPER-only daw-proto modules | 1,024 |
| vocal-leveling* | 947 |
| tools (engine bins) | 849 |
| project/mixer | 798 |
| set-engine* | 693 |
| not ported: tempo-map ext | 690 |
| key* | 568 |
| lighting (other worker: ignition-proto, ignition-daw-proto) | 539 |
| session/transport-link* (Ableton Link) | 515 |
| not ported: dead (song, audio-graph, kit-sheet) | 502 |
| not ported: rhythm-ext | 439 |
| not ported: REAPER-shaped stubs in standalone | 414 |
| items/audio | 414 |
| import-ableton* | 377 |
| dsp/analysis (align)* | 369 |
| tools (clap-host dev tool) | 365 |
| items/lighting-cues | 360 |
| apps (engine↔screens link: daw-view view.rs) | 357 |
| not ported: pitch-ext | 276 |
| stretch-markers* | 234 |
| session/carriers | 232 |
| not ported: facade | 142 |
| groups* | 66 |
| apps (studio: fts-version) | 35 |
| apps (fx-plugins tooling) | 3 |
| **total** | **282,008** |

## Appendix B. Action ids today (for the golden list)

The source is the static scan described in §2b, so the list is **not** authoritative until printed from a running old engine.

- **Transport, file, history:**
  - SESSION_PLAY_STOP, SESSION_PLAY_PAUSE, SESSION_GO_TO_START, SESSION_STOP, SESSION_GO_TO_END, SESSION_LOOP, SESSION_SEEK, SESSION_PLAY_FROM, TRANSPORT_RECORD
  - SESSION_SAVE, SESSION_UNDO, SESSION_REDO
- **Arrange and notes:**
  - ARRANGE_MOVE, ARRANGE_TRIM, ARRANGE_SLIP, ARRANGE_SPLIT, ARRANGE_COPY, ARRANGE_DELETE, ARRANGE_EDIT, ITEMS_SELECT, ARRANGE_FADE, ARRANGE_ITEM_VOLUME, ARRANGE_TAKE_VOLUME, ARRANGE_MARKERS, ARRANGE_TEMPO
  - AUTOMATION_POINTS_EDIT, AUTOMATION_ITEMS_EDIT, AUTOMATION_LANE_SET
  - NOTES_WRITE, POI_STEP, POI_TOGGLE
- **Session, tracks, timeline:**
  - SESSION_TRACKS, TRACK_SET, TRACK_ARM, TRACK_ITEMS, SESSION_SELECT_TRACK, SESSION_FOLD, SESSION_SECTIONS, SESSION_CHART_AT, SESSION_TRANSPORT, SESSION_EDIT_STATE
  - TEMPO_SET, TEMPO_MAP_SET, SESSION_TEMPO, TIME_SELECTION_SET, SESSION_SELECTION, SECTION_INSERT, MARKER_INSERT
  - SESSION_CHECK_SAVED, SESSION_CHECKPOINT, SESSION_ALTERNATIVES, SESSION_RECENT, SESSION_MARK_KINDS
  - SESSION_STREAMS, SESSION_STREAM_QUALITY, SESSION_MULTITRACKS, SESSION_JOBS, SESSION_JOB_CANCEL
- **Window and dock:**
  - SESSION_WINDOW_TARGET, SESSION_SCREENSET, SESSION_SCREENSET_SAVE, SESSION_SCREENSET_SAVE_AS, SESSION_ARRANGE
  - SESSION_PANEL, SESSION_PANEL_MOVE, SESSION_PANEL_OPEN, SESSION_PANEL_CLOSE, SESSION_PANEL_SHOW, SESSION_PANEL_MAXIMIZE, SESSION_PANEL_TABS
  - SESSION_DOCK_SPLIT, SESSION_DOCK_EDGE, SESSION_DOCK_FLOAT
  - SESSION_ITEM_STYLE, SESSION_GROUPING, SESSION_ACTIONS, SESSION_PHASE, SESSION_PAGE, SESSION_SPAN, SESSION_STOP_BEHAVIOUR
- **Drum lanes, perf, POI:** DRUMS_EDIT_LANES, DRUMS_PLAY_LANE, PERF_RECENT, POI_LIST, POI_ADD, POI_EDIT, POI_REMOVE.
- **Set:** SESSION_OPEN, SESSION_OPENING, SESSION_SONGS, SESSION_SONG, SESSION_SONG_NEXT, SESSION_SONG_PREV, SESSION_LIVE, SESSION_CLOSE, SESSION_SONG_SET.
- **Together:** SESSION_TOGETHER, SESSION_TOGETHER_SHARE, SESSION_TOGETHER_JOIN, SESSION_TOGETHER_LEAVE, SESSION_TOGETHER_TRANSPORT, SESSION_TOGETHER_LOCK.
- **engine-core:** SESSION_AUDIO_DEVICE, SESSION_BACKUP, SESSION_HISTORY, SESSION_HISTORY_RESTORE, SESSION_RENDER_AHEAD, TRACK_RENDER_LIVE, SESSION_CHECKPOINTS_PRUNE, CHART_APPLY.
- **engine-runtime:** SESSION_MODE, SESSION_DOCKS, TRACK_SHOW_LANES, SESSION_VERSIONS, TRACK_ADD_INSTRUMENT, TRACK_COMP_FROM_LANE.
- **engine-collab:** AGENT_RUN, AGENT_STEP_BEGIN, AGENT_STEP_END, SESSION_CHANGES, ROOM_CREATE, ROOMS, ROOM_LEAD, ROOM_LOAD, ROOM_JOIN, ROOM, ROOM_LEAVE.
- **engine-edit:**
  - COMP_KEEP, COMP_MAIN, COMP_CANDIDATES, COMP_CYCLE, COMP_CHOOSE, COMP_BEST, COMP_SEAMS, COMP_SEAM_TRIM, TRACK_LANE_STEP
  - DRUMS_APPLY, DRUMS_BENCH, DRUMS_PLAN, EDIT_SCOPE, EDIT_QUANTIZE, EDIT_REVERT, EDIT_LEVEL, DRUMS_EDIT_EXPORT, DRUMS_BARS, SLICES_LIST
  - TRACK_DOUBLE, TRACK_ADD_ARRANGEMENT, TRACK_ADD_PART
  - HITS_DELETE, DRUMS_FIX, HITS_DETECT, HITS_SETTINGS, HITS_LIST, HITS_EXPLAIN, HITS_ADD, HITS_REMOVE, HITS_MOVE, HITS_MARK, HITS_RENEW_IDS, HITS_AUDIT
  - ZONES_LIST, ZONES_ADD, ZONES_EDIT, DRUMS_HITS_MIDI, DRUMS_HITS_CHECK
  - ITEMS_SET, ITEM_ADD, ITEMS_DELETE, ITEM_SPLIT, SONG_KEY, TAKE_NOTE, TAKES_RANK
  - TRACK_MARKS, TRACK_REGION_ADD, TRACK_REGION_EDIT, TRACK_MARKS_REMOVE, TRACK_MARKER_ADD, TRACK_MARKERS_SET, TRACK_GRID_FROM_MIDI
  - DRUMS_TRIGGERS_FROM_MICS, VOCAL_LEVEL, VOCAL_LEVELER, VOCAL_RELEVEL, VOCAL_LEVELER_SET
  - DRUMS_FUNDAMENTAL, DRUMS_REFERENCE_MAP, DRUMS_REFERENCE, DRUMS_COMPARE, DRUMS_LEVEL, DRUMS_REVIEW, TRACK_COPY_TO_LANE, TRACK_RESTORE_MIDI
  - DRUMS_VERBS, DRUMS_GROUP, DRUMS_TRIGGERS, DRUMS_REMOVE, DRUMS_SAMPLES, DRUMS_SAMPLES_ALIGN, DRUMS_EDIT_SETTINGS, DRUMS_EDIT_SET
  - AUDIO_PEAKS, QUANTIZE, ZONES_FIND, DRUMS_GROOVE, HITS_PLACE, HITS_STRETCH, DRUMS_REVERT, DRUMS_REQUANTIZE, TRACK_SAMPLES
- **engine-mix:**
  - FX_LIST, FX_PARAMS, FX_SET, FX_ENABLE, FX_ADD, FX_REMOVE, FX_MOVE, FX_STATE, FX_STATE_SET, FX_RELOAD
  - FX_AUTOMATION, FX_AUTOMATE, FX_UNAUTOMATE, AUTOMATION_LANES, AUTOMATION_SHOW, AUTOMATION_WRITE, AUTOMATION_CLEAR, AUTOMATION_MODE, AUTOMATION_ITEM, AUTOMATION_SECTIONS, AUTOMATION_BY_SECTION, AUTOMATION_MENU, AUTOMATION_SET_MODE
  - SENDS_LIST, SEND_ADD, SEND_SET, SEND_REMOVE
  - MIX_STATE, MIX_SNAPSHOT, MIX_RESTORE, MIX_DIFF
  - MIX_VARIANTS_CREATE, MIX_VARIANT_ADD, MIX_VARIANT_SWITCH, MIX_VARIANT_NEXT, MIX_VARIANT_PREV, MIX_VARIANT_PICK, MIX_VARIANTS_BLIND, MIX_VARIANT_RATE, MIX_VARIANTS_STATE, MIX_VARIANTS_MATCH, MIX_VARIANT_KEEP, MIX_VARIANTS_END
  - MIX_EXPORT
  - BASS_RIG, RIG_LOAD, TONE_SET, TONE_INSERT, RIG_BROWSE, RIG_BLOCK_SET, RIG_BLOCKS, SIGNAL_KIT, SIGNAL_BYPASS, SIGNAL_CHAIN, SIGNAL_RUN, SIGNAL_BLOCK_SET, SIGNAL_SESSION, SIGNAL_FEED
  - ENGINE_EXT_DEV, ENGINE_EXT_DEV_END, ENGINE_EXT_LIST, ENGINE_EXT_USE
- **engine-listen:** LISTEN, LISTEN_HITS, LISTEN_RENDER, LISTEN_AB, LISTEN_BLOCK, LISTEN_CACHE, LISTEN_ALIGN, LISTEN_LIVE, LISTEN_LIVE_READ, MIX_MEASURE, MIX_RENDER, RENDER_WORKER, SESSION_AUDIO, SESSION_PERF, SIGNAL_ANALYZE, SIGNAL_ANALYSIS.
- **engine-project:** TRACK_RENAME, TRACK_MOVE, SESSION_HEAR, SESSION_NEW, SONG_INFO, SETLIST_DOWNLOAD, SETLIST_DOWNLOADING, SESSION_PREPARE, ORGANIZE_PRESS.
- **daw-extension:** DAW_READ, DAW_WRITE, DAW_STRUCTURE, DAW_STATE, DAW_OPEN, DAW_AUDIO, DAW_RUN, DAW_ACTIONS, DAW_SONGS, DAW_DECK.
- **Window options (daw-view):** RAZOR, SNAP, GRID, RIPPLE, AUTO_CROSSFADE, OUTLINED, GROUPING, LOCKING.
- **Test-only:** TEST_OFF_LOOP_SLOW, TEST_OFF_LOOP_QUICK, CLAP_TEST_ECHO, CLAP_TEST_SLOW.
- **App (apps/studio), for the studio app's own list:** STUDIO_*, THEME_*, IGNITION_SESSION_SONG, IGNITION_SESSION_VIZ.
