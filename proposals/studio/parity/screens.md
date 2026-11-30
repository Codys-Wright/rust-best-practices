# Parity: screens, control, adapters, Frame

The parity list for one slice of today's Studio, written before anything is rebuilt. The swap of `main` is gated on it: every row's check passes in the new place.

- **Code read**: FastTrackStudios/studio at `6985ad98f9e3d481be7f26eb446b625ecda7abb1`, from a detached worktree at that commit (`/Volumes/dev-drive/wt/studio-parity-6985ad98f`). The owner's checkout was at `f2941105a`, so it was left untouched.
- **The slice**: `crates/studio-connect/` except `plugin-ui` (`views`, `kit`, `features`, `mcp`, `theme`, `tools`, `client`), `crates/studio-engine/adapters`, `crates/studio-core/frame`, and `xtask/{frame-cli,frame-mcp,workflows,devtools,clap-host,session-reaper,kit-sheet,plugins}`.
- **How lines are counted**: `python3 proposals/studio/count.py`. Code means non-test code lines.
- **What's in this file**: sections 1–7 are the list. Appendices A–E are the detailed behaviour inventories behind it, made by five read-only research passes. Their numbers were checked against `count.py` where they overlap. Where they disagree, the crate table wins (they counted a few crates slightly differently, e.g. arrangement-view 21,066 vs 21,057).
- **"(inferred)"** marks anything concluded from reading code, as opposed to read directly or proved by a test.

## Summary

| | |
|---|---|
| Crates in the slice | 95 (all workspace members) |
| Non-test code lines | **550,323** (sum of the table = `count.py --total`, §7) |
| Test lines / test functions | 42,306 / 997 |
| Leaves with Frame (not in this repository) | 5 crates, **90,693** lines |
| Leaves with the shell (app-shell, Drive) | 5 crates, **18,059** lines, plus about 4,600 lines inside `studio-panels` (inferred, Appendix B §3) |
| Not ported: REAPER | 26 crates, **81,993** lines (`dawfile-reaper` is *not* in this number: it's ported as `rpp`) |
| Not ported: dead, non-REAPER | 2 crates, 386 lines (`studio-views`, `kit-sheet`) |
| Ported or rewritten | 57 crates, 359,192 lines (port 96,440; vendor 31,684; into kit 10,283; rewrite 212,896; as tests 4,946; new CI 2,943) |
| Control surface (programs depend on it) | `studio-mcp`: 39 tools and 4 flags. About 268 action ids declared in the slice; Studio's whole list is about 580 at run time. `daw` CLI: 93 + 18 subcommands (REAPER, not ported). frame-cli: 19 binaries; frame-mcp: 21 tools (go to Frame). OSC: none exists |

## 1. Crates

Verdicts:

- **port**: move the code and its tests and keep the algorithm.
- **rewrite**: write it new with the old code open, so behaviour becomes `gesture::step` and look goes to a Frame theme.
- **not in repo: frame / shell**: the crate belongs to that repository.
- **not ported**: REAPER, or dead code (the evidence is in the cell).

Placements use the plan's names. "(to add)" means a folder that is in the plan's "to add" column, or one this list adds (§6).

| # | old crate path (package) | code | test | #tests | what it is | where it goes | verdict |
|---|---|---|---|---|---|---|---|
| 1 | `crates/studio-connect/views/arrangement/extension` (studio-arrangement) | 425 | 613 | 5 | Arrangement as an Architect extension process (pane host) | apps/studio-screens (registration) | rewrite |
| 2 | `crates/studio-connect/views/arrangement/view` (arrangement-view) | 21057 | 1215 | 32 | The arrangement: scene, widget, editing, ruler, automation lanes, Organize tools | features/project/timeline/timeline-view (+ items/audio/audio-item-lane, items/shared/item-lane) | rewrite, old open |
| 3 | `crates/studio-connect/views/chart/editor-keyflow` (editor-keyflow) | 1156 | 782 | 44 | .kf fences to SVG + highlighting/diagnostics in the code editor | features/music/chord-charts/chord-chart-view | port |
| 4 | `crates/studio-connect/views/chart/extension` (keyflow-extension) | 3825 | 653 | 33 | Keyflow chart in a pane (extension process) | apps/studio-screens (registration) + chord-chart-view | rewrite |
| 5 | `crates/studio-connect/views/chart/keyflow-ui` (keyflow-ui) | 5080 | 928 | 23 | Chart editing components | features/music/chord-charts/chord-chart-view | rewrite, old open |
| 6 | `crates/studio-connect/views/lighting/live-ui` (ignition-live-ui) | 5435 | 1564 | 69 | Ignition live/programmer components; no dependents | features/lighting/shows/lighting-programmer | rewrite (dead today) |
| 7 | `crates/studio-connect/views/lighting/pane` (ignition-pane) | 6010 | 390 | 12 | 3D show pane, drives the `ignition` process view | apps/stage-viz (embedding) / apps/studio-screens | rewrite |
| 8 | `crates/studio-connect/views/lighting/vendor/bevy_pbr` (bevy_pbr) | 31684 | 187 | 4 | Vendored Bevy PBR fork (volumetric fog patch), via [patch] | apps/stage-viz (vendor) | port as vendor |
| 9 | `crates/studio-connect/views/lighting/viz` (ignition-viz) | 17489 | 7773 | 265 | Bevy 3D stage visualiser (bin `viz`) | apps/stage-viz | port |
| 10 | `crates/studio-connect/views/link` (studio-view-link) | 572 | 0 | 0 | What every view extension is: a window on the engine socket | apps/studio + session/carriers | rewrite |
| 11 | `crates/studio-connect/views/lyrics/extension` (studio-lyrics) | 66 | 0 | 0 | Lyrics panel as extension | apps/studio-screens (registration) | rewrite |
| 12 | `crates/studio-connect/views/lyrics/lyrics-ui` (lyrics-ui) | 846 | 108 | 4 | Lyrics panel (Audience/Performer/Confidence) + model | features/music/lyrics/lyrics-view (to add) | port |
| 13 | `crates/studio-connect/views/midi/expression-editor` (editor) | 36546 | 1712 | 0 | Expression editor: piano roll, drum lanes, curves, tools, host | features/items/midi/midi-editor (+ midi-item-lane) | rewrite, old open |
| 14 | `crates/studio-connect/views/midi/view` (midi-editor) | 2489 | 3 | 0 | MIDI editor drawn with daw-view-kit; Editor panel | features/items/midi/midi-editor | rewrite |
| 15 | `crates/studio-connect/views/mixer/extension` (studio-mixer) | 797 | 753 | 6 | Mixer + inspector strip as extension | apps/studio-screens (registration) | rewrite |
| 16 | `crates/studio-connect/views/mixer/view` (mixer-view) | 23884 | 1555 | 55 | Mixer: strips, racks, FX view, close-ups | features/project/mixer/mixer-view + features/project/fx-chain/fx-view | rewrite, old open |
| 17 | `crates/studio-connect/views/navigator` (studio-navigator) | 283 | 0 | 0 | Song progress bar + set navigator extension | features/ui/navigator (bar); set part: app-shell | rewrite |
| 18 | `crates/studio-connect/views/rig/audio-settings` (studio-audio-settings) | 643 | 89 | 5 | Audio device/rate/buffer settings for both engines | features/engine/devices/device-settings-view (new) | rewrite |
| 19 | `crates/studio-connect/views/rig/browser` (studio-rig-browser) | 51 | 0 | 0 | Rig browser pane (51 lines; wraps guitar-ui) | features/instruments/rig-browser (to add) | rewrite |
| 20 | `crates/studio-connect/views/rig/drums-ui` (drums-ui) | 610 | 0 | 0 | Drum rig editor; no dependents | features/instruments/drums/drums-face (to add) | rewrite (dead today) |
| 21 | `crates/studio-connect/views/rig/grid` (studio-rig-grid) | 71 | 21 | 1 | Rig DSP grid pane (wraps guitar-ui) | features/instruments/shared/rig-view | rewrite |
| 22 | `crates/studio-connect/views/rig/grid-ui` (signal-grid-ui) | 3780 | 0 | 0 | Signal grid UI components | features/instruments/shared/rig-view | rewrite |
| 23 | `crates/studio-connect/views/rig/guitar-ui` (guitar-ui) | 32657 | 518 | 0 | Guitar/bass rig editors (Dioxus/Blitz/Vello) | features/instruments/shared/rig-view + amp-sim face | rewrite, old open |
| 24 | `crates/studio-connect/views/rig/keys` (studio-keys) | 338 | 19 | 1 | Keys rig panes | features/instruments/keys/keys-face | rewrite |
| 25 | `crates/studio-connect/views/rig/keys-ui` (keys-ui) | 5196 | 0 | 0 | Keys rig editor | features/instruments/keys/keys-face | rewrite |
| 26 | `crates/studio-connect/views/rig/link` (studio-rig-link) | 427 | 15 | 1 | Rig view extensions' shared link to the rig engine (vox) | apps/studio (wiring) | rewrite |
| 27 | `crates/studio-connect/views/rig/macros` (studio-rig-macros) | 29 | 0 | 0 | Macro bar pane (29 lines) | features/instruments/shared/rig-view | rewrite |
| 28 | `crates/studio-connect/views/rig/perform-ui` (signal-rig-perform-ui) | 5036 | 0 | 0 | Rig perform screen components | features/instruments/shared/rig-view | rewrite |
| 29 | `crates/studio-connect/views/rig/setlist` (studio-rig-setlist) | 29 | 0 | 0 | Rig sidebar: setlist/songs/sections (29 lines) | not in this repository (shell: setlists) | not in repo: shell |
| 30 | `crates/studio-connect/views/rig/shell` (signal-rig-shell) | 490 | 0 | 0 | Rig shell chrome components | features/instruments/shared/rig-view | rewrite |
| 31 | `crates/studio-connect/views/rig/status` (studio-rig-status) | 43 | 0 | 0 | Rig status bar pane (43 lines) | features/instruments/shared/rig-view | rewrite |
| 32 | `crates/studio-connect/views/rig/switches` (studio-rig-switches) | 29 | 0 | 0 | Footswitch scenes pane (29 lines) | features/instruments/shared/rig-view | rewrite |
| 33 | `crates/studio-connect/views/rig/synth-ui` (synth-ui) | 1902 | 0 | 0 | Synth rig editor; no dependents | features/instruments/synth/synth-face | rewrite (dead today) |
| 34 | `crates/studio-connect/views/rig/tone3000` (signal-tone3000) | 2549 | 270 | 0 | TONE3000 client, sign-in and browser UI | features/instruments/neural-amps (to add) | port |
| 35 | `crates/studio-connect/views/rig/widgets` (signal-widgets) | 3389 | 0 | 0 | Blitz-safe rig widgets: knob, arcs, piano | ui/kit | port into kit |
| 36 | `crates/studio-connect/kit/audio-controls` (audio-controls) | 6894 | 0 | 0 | Audio parameter widgets (knobs, faders, meters) | ui/kit | port into kit |
| 37 | `crates/studio-connect/kit/daw-ui` (daw-ui) | 26770 | 3267 | 0 | DAW views: mixer, track panel, arrangement, FX browser, theme | split: ui/kit, timeline-view, mixer-view, fx-view | rewrite, old open |
| 38 | `crates/studio-connect/kit/daw-view-kit` (daw-view-kit) | 13313 | 725 | 28 | What DAW views draw with: track panel, rails, rulers, mouse map, overlays, tokens | split: ui/kit, items/shared/item-lane, timeline-view | rewrite, old open |
| 39 | `crates/studio-connect/kit/dock` (dock) | 6950 | 538 | 19 | Dock tree model ops + Dioxus dock host (apps/studio uses app-shell's instead) | not in this repository (app-shell: dock) | not in repo: shell |
| 40 | `crates/studio-connect/kit/midi-ui` (midi-ui) | 41 | 0 | 0 | MIDI monitor panel (41 lines) | features/engine/devices (midi-device view) | rewrite |
| 41 | `crates/studio-connect/kit/panels` (studio-panels) | 9063 | 98 | 5 | App panels: shell bars, chart, lyrics, performer, transport bar, setlist navigator, collab | split: transport-bar, chord-chart-view, lyrics-view, navigator; shell parts: app-shell | rewrite |
| 42 | `crates/studio-connect/kit/studio-shell` (studio-shell) | 3068 | 1504 | 46 | Log ring, crash/flight log, self-update, layout prefs | not in this repository (app-shell); log ring -> session/telemetry | not in repo: shell |
| 43 | `crates/studio-connect/kit/studio-ui` (studio-ui) | 3521 | 71 | 3 | Presentation components: progress, lyrics, mixer, transport, chart editor, performance layout | split: transport-bar, navigator, lyrics-view, chord-chart-view | rewrite |
| 44 | `crates/studio-connect/kit/timeline` (timeline) | 3129 | 1104 | 77 | Pure time-editing core: grid, razor areas, view gestures, glyphs | features/project/timeline/timeline-view (gesture module) | port |
| 45 | `crates/studio-connect/kit/transport-ui` (transport-ui) | 885 | 0 | 0 | Song progress bar + transport controls | features/project/transport/transport-bar | port |
| 46 | `crates/studio-connect/features/keybinds` (keybinds) | 2294 | 20 | 2 | Keybind files (styx/REAPER), profiles, defaults, which-key | features/control/key-bindings | port |
| 47 | `crates/studio-connect/features/library` (library) | 7174 | 710 | 19 | Songs, arrangements, setlists, albums; no dependents (only its own example) | not in this repository (shell/Drive: setlists, songs); dead today | not in repo: shell |
| 48 | `crates/studio-connect/features/patch-list` (patch-list) | 838 | 0 | 0 | An album's inputs by performer via a studio profile (used by panels) | not in this repository (shell/Drive: songs, albums) (inferred) | not in repo: shell |
| 49 | `crates/studio-connect/features/studio-views` (studio-views) | 386 | 358 | 14 | Views toolbar extension; no dependents, not linked by apps/studio | not ported (dead) | not ported |
| 50 | `crates/studio-connect/mcp` (studio-mcp) | 3722 | 1792 | 75 | studio-mcp: stdio MCP on the app's control socket | apps/studio-mcp | port (names are a contract) |
| 51 | `crates/studio-connect/theme/daw-theme` (daw-theme) | 2003 | 570 | 29 | DAW views' theme spec: tokens, parts, packs, live reload | ui/kit (part vocabulary); packs -> Frame themes | rewrite |
| 52 | `crates/studio-connect/theme/themer` (themer) | 2199 | 0 | 0 | REAPER theme CLI (fts-themer); no dependents | not ported (REAPER; dead) | not ported |
| 53 | `crates/studio-connect/tools/daw-view-tools` (daw-view-tools) | 4946 | 190 | 8 | Golden session, theme gallery, frame-cost bench | tests of ui/kit + timeline-view + mixer-view; PERF baselines | rewrite as tests |
| 54 | `crates/studio-connect/client/engine-client` (engine-client) | 49 | 0 | 0 | Window side of the engine link (49 lines) | apps/studio (session/carriers) | rewrite |
| 55 | `crates/studio-engine/adapters/ableton` (ableton) | 9538 | 547 | 12 | Ableton .als read/write | features/project/import/ableton (to add) | port |
| 56 | `crates/studio-engine/adapters/control-surfaces` (control-surfaces) | 3599 | 239 | 0 | Mackie Control / X-Touch (MCU), Styx zones; no dependents, 0 tests | features/control/control-surfaces | port |
| 57 | `crates/studio-engine/adapters/daw-actions` (daw-actions) | 723 | 0 | 0 | Actions over daw-reaper; its one dependent never calls it | not ported (REAPER; dead) | not ported |
| 58 | `crates/studio-engine/adapters/dynamic-template` (dynamic-template) | 17944 | 55 | 2 | Organise a project by its tracks' names | features/project/track-templates (to add) | port |
| 59 | `crates/studio-engine/adapters/interchange` (interchange) | 5266 | 430 | 16 | AAF and DAWproject | features/project/import/dawproject (+ aaf) | port |
| 60 | `crates/studio-engine/adapters/logic` (logic) | 1005 | 0 | 0 | Logic .logicx read | features/project/import/logic (to add) | port |
| 61 | `crates/studio-engine/adapters/protools` (protools) | 6116 | 4964 | 0 | Pro Tools .ptx read/write | features/project/import/protools (to add) | port |
| 62 | `crates/studio-engine/adapters/reaper/adapters/daw-audio-sync` (daw-audio-sync) | 1066 | 0 | 0 | REAPER audio hook clock sync | not ported (REAPER) | not ported |
| 63 | `crates/studio-engine/adapters/reaper/adapters/daw-bridge` (daw-bridge) | 1302 | 0 | 0 | REAPER bridge | not ported (REAPER) | not ported |
| 64 | `crates/studio-engine/adapters/reaper/adapters/daw-extension-runtime` (daw-extension-runtime) | 179 | 0 | 0 | REAPER extension runtime | not ported (REAPER) | not ported |
| 65 | `crates/studio-engine/adapters/reaper/adapters/daw-reaper` (daw-reaper) | 21500 | 2079 | 0 | daw over REAPER | not ported (REAPER) | not ported |
| 66 | `crates/studio-engine/adapters/reaper/adapters/daw-reaper/xtask` (daw-reaper-xtask) | 114 | 0 | 0 | Runs daw-reaper suites that were deleted (b79cf3475) | not ported (REAPER; dead) | not ported |
| 67 | `crates/studio-engine/adapters/reaper/adapters/dynamic-template-extension` (dynamic-template-extension) | 15 | 0 | 0 | Inactive SHM guest (15 lines) | not ported (dead: "currently inactive") | not ported |
| 68 | `crates/studio-engine/adapters/reaper/adapters/fts-icons` (fts-icons) | 926 | 0 | 0 | REAPER toolbar icon generator | not ported (REAPER) | not ported |
| 69 | `crates/studio-engine/adapters/reaper/adapters/reaper-config` (reaper-config) | 6919 | 0 | 0 | reaper.ini typed mappings | not ported (REAPER) | not ported |
| 70 | `crates/studio-engine/adapters/reaper/adapters/reaper-dioxus` (reaper-dioxus) | 3313 | 0 | 0 | Dioxus overlays in REAPER | not ported (REAPER) | not ported |
| 71 | `crates/studio-engine/adapters/reaper/adapters/reaper-embed` (reaper-embed) | 1399 | 0 | 0 | Vello overlay windows in REAPER | not ported (REAPER) | not ported |
| 72 | `crates/studio-engine/adapters/reaper/adapters/reaper-hwnd` (reaper-hwnd) | 1528 | 0 | 0 | REAPER HWND helpers | not ported (REAPER) | not ported |
| 73 | `crates/studio-engine/adapters/reaper/adapters/reaper-input` (reaper-input) | 26235 | 0 | 0 | REAPER input runtime | not ported (REAPER; no users) | not ported |
| 74 | `crates/studio-engine/adapters/reaper/adapters/reaper-input-config` (reaper-input-config) | 91 | 0 | 0 | Keybind profiles as bytes | not ported (no users) | not ported |
| 75 | `crates/studio-engine/adapters/reaper/adapters/reaper-kbd` (reaper-kbd) | 700 | 0 | 0 | REAPER .kbd/reaper-kb.ini parser | not ported (REAPER) | not ported |
| 76 | `crates/studio-engine/adapters/reaper/adapters/reaper-launcher` (reaper-launcher) | 881 | 0 | 0 | Launches REAPER | not ported (REAPER) | not ported |
| 77 | `crates/studio-engine/adapters/reaper/adapters/signal-extension` (signal-extension) | 1457 | 0 | 0 | Signal REAPER extension | not ported (REAPER) | not ported |
| 78 | `crates/studio-engine/adapters/reaper/adapters/signal-reaper-controller` (signal-reaper-controller) | 877 | 0 | 0 | CLAP controller for REAPER tracks | not ported (REAPER) | not ported |
| 79 | `crates/studio-engine/adapters/reaper/adapters/swell-ui` (swell-ui) | 2104 | 0 | 0 | SWELL wrappers | not ported (REAPER) | not ported |
| 80 | `crates/studio-engine/adapters/reaper/adapters/tests/daw-perf-test` (daw-perf-test) | 672 | 0 | 0 | REAPER RPC benchmark | not ported (REAPER) | not ported |
| 81 | `crates/studio-engine/adapters/reaper/dawfile-reaper` (dawfile-reaper) | 20899 | 341 | 13 | RPP/RPPXML parser and writer | features/project/import/rpp | port |
| 82 | `crates/studio-engine/adapters/reaper/studio/daw-reaper-dioxus-ext` (daw-reaper-dioxus-ext) | 327 | 0 | 0 | REAPER Dioxus service cdylib | not ported (REAPER) | not ported |
| 83 | `crates/studio-engine/adapters/reaper/studio/tests/daw-reaper-dioxus-ext-test` (daw-reaper-dioxus-ext-test) | 46 | 0 | 0 | REAPER visual test cdylib | not ported (REAPER) | not ported |
| 84 | `crates/studio-engine/adapters/studio` (studio) | 7172 | 1117 | 25 | The `daw` umbrella: re-exports, daw CLI (REAPER socket), convert (via daw-reaper), REAPER test harness | not ported (REAPER umbrella); format re-exports -> project/import | not ported |
| 85 | `crates/studio-core/frame/frame` (frame) | 76744 | 1341 | 26 | Frame: documents, surfaces, motion, themes, render, Figma | not in this repository (frame) | not in repo: frame |
| 86 | `crates/studio-core/frame/frame-architect` (frame-architect) | 2038 | 346 | 5 | Frame on architect: SurfaceEngine vox service | not in this repository (frame) | not in repo: frame |
| 87 | `crates/studio-core/frame/frame-doc` (frame-doc) | 1748 | 627 | 10 | Frame document layer on figcraft | not in this repository (frame) | not in repo: frame |
| 88 | `xtask/frame-cli` (frame-cli) | 9817 | 0 | 0 | Frame CLI: import, render, diff | not in this repository (frame) | not in repo: frame |
| 89 | `xtask/frame-mcp` (frame-mcp) | 346 | 0 | 0 | Frame MCP server | not in this repository (frame) | not in repo: frame |
| 90 | `xtask/workflows` (xtask-workflows) | 2943 | 105 | 3 | Generates .github/workflows from Rust | step 0 CI (new skeleton) | new skeleton |
| 91 | `xtask/devtools` (fts-devtools) | 169 | 0 | 0 | REAPER extension install, symlinks | not ported (REAPER) | not ported |
| 92 | `xtask/clap-host` (fts-clap-host) | 365 | 0 | 0 | Open a CLAP plugin's GUI in a window (macOS) | features/engine/plugin-hosting (dev tool) | rewrite |
| 93 | `xtask/session-reaper` (session-reaper-xtask) | 79 | 0 | 0 | REAPER session test runner | not ported (REAPER) | not ported |
| 94 | `xtask/kit-sheet` (kit-sheet) | 0 | 0 | 0 | Host of a deleted test (tests/plugin_knobs.rs absent); 0 code lines | not ported (dead) | not ported |
| 95 | `xtask/plugins` (fts-plugin-xtask) | 3 | 0 | 0 | Plug-in bundler wrapper (3 lines) | apps/fx-plugins tooling | port |
| | **sum of rows** | **550323** | **42306** | **997** | | | |

## 2. Features

One row per plan folder this slice feeds. Each row gives its behaviours in brief, with a pointer to the appendix that lists them in full: every gesture with its file:function, every key, and every menu item. Those appendix lists are part of the row's check.

**The check, for every screen row**:

1. Every gesture listed in the appendix is a pure-function test: `gesture::step(state, input) -> (state, actions)`, plain values in and actions out.
2. A "what it draws" test for each state the appendix names, asserting the description handed to Frame ("a clip, selected, being dragged") and not pixels.
3. Every old test named in the row passes in the new place.

### 2.1 Screens

| Feature (plan folder) | Old code (crates, code lines) | Behaviours (full list: appendix) | Old tests and references | The check | Size estimate (new code) | Depends on | Risk |
|---|---|---|---|---|---|---|---|
| `project/timeline` (timeline-view) with `items/shared` (item-lane), `items/audio` (audio-item-lane), automation, tempo and marker lanes | arrangement-view 21,057; timeline 3,129; studio-arrangement 425; the arrangement half of daw-view-kit (part of 13,313; mousemap, rulers, rails, keys) | **Mouse map**: 41 rows, 19 actions. **Gestures**: 40, among them set cursor/seek, time selection, marquee and marquee-add, select/toggle, move (time only: an item never changes track), Alt-copy, Ctrl+Alt slip, trim L/R (butted neighbours trim too, min 0.01 s), fade length (the shape never changes, a gap that's kept), item volume dial, take volume curve, razor draw/move/resize/remove, locked drag (LOCKING is on by default), refused edit with a 160 ms snap-back, ruler marker/region drag and add, band double-click, tempo lane (add/move/±1 bpm, Shift ±0.1, menu), automation points/items/lane height/mode, vocal leveler lane, kit hit flags (HITS_PLACE/STRETCH/MOVE/REMOVE/MARK/ADD), swipe comp, the track panel's mute/solo/arm/phase/knobs/rename/fold/lanes/FX/routing, edge autoscroll (24 px, 900 px/s), wheel and `z`-zoom, the zoom tool, middle-drag pan, touch (fling, pinch, panel expand, scrub). **Snap**: grid XOR Shift, with 6 px magnets. **Click/double**: 3 px, 400 ms. **Menus**: 3. **Toolbar toggles**: 12. **Key sources**: K1–K5 and K11–K12 (about 40 built-in keys). **No drag-and-drop exists today.** (Appendix A §1.1–1.3, §2) | arrangement-view: 32 tests (6 ignored). studio-arrangement: 5, among them `parity.rs`, pixel parity of the pane against the in-app paint, on the golden `dynamic-template/fixtures/golden/template.rpp` (763,334 B). timeline: 77 tests in 17 files. daw-view-kit: 28. Synthetic song `daw-view-kit/src/test_song.rs` (about 160 tracks) | All 77 timeline tests and the 26 live arrangement tests pass, and the 6 ignored ones are fixed or deleted with a reason. A pure test for each of the 41 mouse-map rows and the 40 gestures. Each built-in key maps to the same action. The 3 menus list the same items. The golden template opens and draws the same scene description. One interaction pass in the app (step 3) | about 12–15k (inferred). Today's 21,057 lines are 48.6% drawing (10,244), 42.6% behaviour (8,976) and 8.8% wiring (1,846), from Appendix A §5.1 counted function by function. Drawing becomes part descriptions (say 2–3k), behaviour is kept as step functions (about 7–8k), wiring goes away, and timeline (3,129) is ported as it is | track, item, take, marker, tempo-map, transport, automation, presence, ui-kit; HITS_* and comp actions (engine worker) | **High**: the most behaviour, and few tests per gesture. Lock-on-by-default and "move keeps the track" are easy to "fix" by accident |
| `items/midi` (midi-editor, midi-item-lane) | editor (expression-editor) 36,546, of which 23,601 are compiled for Studio and 12,945 never are (`ui`, `standalone`, `host`, `corpus`, `demo`, `guitarpro`, `chords`); midi-editor 2,489 | **Mouse**: 13 contexts and 83 actions. **Mouse-map presets**: FTS (the default), REAPER-like, Drums, Riffer, Lyrics, picked by the mode. **Tools**: Select s, Pen p, Curve w, Eraser, NoteDraw d, NoteErase e, Zoom (hold z), Razor (Ctrl), Velocity (hold v). **Pitch handles**: 7 per note. **Menus**: the note menu (per mode) and the razor menu (13 items). **Drum stacked view**: slip, stretch, lane select, mic menu, SplitTake. **Keys**: about 75 sequences in `keymap.editor` plus about 30 hard-coded ones (K6–K10), and 67 `#[architect::actions]`. **Snap**: `g g`, adaptive/triplet/dotted. **Not in Studio today**: quantize (no command or gesture), audition (its sink is never installed), and 21 mouse actions that no preset binds (Appendix A §1.4, §2, §6) | **0 tests in the tree.** The editor's ARCHITECTURE.md reports 1,041 passing tests (2026-09-08), and none came across in the monorepo import (inferred: dropped at import, so they must be recovered from the pre-monorepo history of the editor repo). 51 drum-mode requirement ids (`r[…]` in `editor/spec/*.md`) with `r[impl …]` markers. Fixtures: 6 Guitar Pro files that nothing reads, `flam-recall-baseline.csv`, and an ENST sample | Recover the 1,041 tests and port the ones that cover Studio's live features; all of them pass. Each of the 51 drum requirement ids has a test. One pure test for each mapped (preset, context, gesture, mods) row of the FTS and Drums presets, and one for each tool. Each `keymap.editor` sequence reaches the same action id. Both menus list the same items | about 15–18k (inferred). Of the live 23,601: drawing 18.0%, behaviour 60.4%, audio analysis 8.4%, wiring 9.8%, demo 3.4%. Behaviour and analysis (about 16k) mostly port, and the 12,945 lines that aren't compiled are not parity. Much of the live behaviour (MPE, pitch blobs, guitar, chord gun, arp) isn't reachable from Studio's editor: dropping it would be a decision for him, so it stays in | midi-item, midi, item, take, ui-kit; rhythm/pitch analysis (other workers) | **Highest**: the second-largest crate, zero tests today, and lost tests that need history to recover |
| `project/mixer` (mixer-view) and `project/fx-chain` (fx-view) | mixer-view 23,884; studio-mixer 797; the strip half of daw-view-kit (`controls::click/drag`: mute/solo/arm, fader taper, pan) | **Strips**: fader and pan drags commit once on release (TRACK_SET), with throttled previews and Touch automation while held. Locked turns a fader drag into a scroll. **No fine drag on strip faders**: `gesture::FINE` is defined and never used. Shift is fine (1/10) in the FX view and on rack controls. Double-click resets only rack controls. The FX chain reorders with Up/Down buttons; there's no drag-and-drop. **Not editable here**: rename, colour, context menus (it only shows changes made elsewhere). Close-ups close on Esc. Keys go to the arrangement's keymap, or Space and `x` when the mixer is alone. `tone.rs` holds preset/default tables (2,108 lines). (Appendix B §1–2, §8) | mixer-view: 55 tests. studio-mixer: 6 (frames, touch, closeup, on the golden template). No snapshots | All 61 pass. A pure test for each strip, rack and FX-view gesture in Appendix B §1 "User gestures", including the absent ones (no fine drag on faders, reset only on racks), so they aren't added by accident. The tone tables are byte-equal | about 9–10k (inferred). Today: 44% drawing (10,596), 33% behaviour (7,964), 9% preset tables (2,108, kept as data), 13% wiring (3,216), boundaries ±5% (Appendix B §1) | mixer, routing, fx-chain, param, track, ui-kit | Medium |
| `project/transport` (transport-bar) | transport-ui 885; the transport parts of studio-ui (3,521) and studio-panels (9,063) | Play/stop/record and position; the song progress bar (sections as played, playhead, tap to seek). studio-ui's old shell takes Space and the arrow keys. (Appendix B §3–4) | studio-ui: 3 tests; panels: 5 | Tap-to-seek maps x to time; each control emits the same transport action | about 0.8k | transport, tempo-map, ui-kit | Low |
| `ui/navigator` (to add) | navigator 283; the progress parts of studio-ui | The song progress bar across the top (sections, playhead, press to seek). The **set navigator part belongs to the shell** (§5) | none | Same as the transport bar for the bar | about 0.4k | transport, marker | Low |
| `music/chord-charts` (chord-chart-view) | keyflow-ui 5,080; editor-keyflow 1,156; keyflow-extension 3,825; the chart panel in studio-panels | A .kf chart in a pane, engraved in the app's theme. Code-editor decorations (highlighting, live diagnostics, .kf fences to inline SVG). A MuseScore-style key table (`views/chart/extension/src/input.rs` `OP_ACTIONS`). 32 `KEYFLOW_*` actions. (Appendix B §5; Appendix C §8) | editor-keyflow: 44 tests; keyflow-extension: 33; keyflow-ui: 23 | All 100 pass. Each `OP_ACTIONS` key gives the same action. The 32 KEYFLOW_* ids still exist | about 6–7k (inferred) | chord-chart, keyflow-lang, engraver (music worker), ui-kit | Medium |
| `music/lyrics` (to add: lyrics-view) | lyrics-ui 846; studio-lyrics 66 | Audience, Performer and Confidence Monitor views; lines against the song's sections, slides; LRC | lyrics-ui: 4 tests | All 4 pass; each view draws the same lines for a given position | about 0.8k | lyrics (music worker) | Low |
| `lighting/shows` (lighting-programmer) | ignition-live-ui 5,435 (**no dependents today**: its stated consumer `ignition-live-web` doesn't exist) | Patch editing and live programming components (Appendix E Part 2) | live-ui: 69 tests | The 69 pass if it's ported. Because it's dead today, porting it is a choice rather than parity: viz keeps a near-copy of `PatchEdit` | 0 to about 5k | light-show (lighting worker) | Low |
| `apps/stage-viz` | ignition-viz 17,489; ignition-pane 6,010; bevy_pbr 31,684 (vendored fork) | The Bevy 3D stage: venue, GDTF/OFL fixtures, beams, haze, video screens. Input is live DMX over sACN and Art-Net (port 6454), or its own cue-list playback. Embedded mode renders into a texture on the host's GPU device. 52 CLI flags on `viz`; bins `igcheck` and `aimwash`; `ignition-program` runs IGNITION_* actions with no app. The pane registers 68 IGNITION_* programming actions (`actions.json`). The bevy_pbr patch: a light can sit in the haze without a shadow map, and brightness no longer goes to infinity at the light's own position (Appendix E Part 2) | viz: 267 tests (237 in src, 30 in tests/); pane: 12; bevy_pbr: 4 | All pass. The 68 action ids exist. It receives Art-Net/sACN from `lighting/dmx-out` and nothing else from the engine | port: about 23.5k, plus the vendor | dmx, light-fixture, light-show, light-beams; Bevy pin | Medium: Bevy and the vendored fork have to move together |
| `instruments/*` faces and `instruments/shared` (rig-view), rig-browser and neural-amps (to add) | guitar-ui 32,657; grid-ui 3,780; keys-ui 5,196; synth-ui 1,902 (no dependents); drums-ui 610 (no dependents: the real drum UI is `guitar-ui/src/tablet/drums.rs`); perform-ui 5,036; shell 490; tone3000 2,549; six pane wrappers 559; keys pane 338 | **Grid**: drag blocks into cells, drag whole modules (Shift changes the drop), draw cables. Wheel pans, Shift+wheel pans sideways, Ctrl/Cmd+wheel zooms. Space bypasses the selection. **Macros**: Shift is fine, double-click resets. **Footswitches**: tap and hold layers. **Shared knob**: drag vertically, double-click resets to the midpoint (no real default is passed in), no fine modifier. Cmd/Ctrl+P opens the command palette, Cmd/Ctrl+L the library, and other keys come from the user `keymap.styx`. **TONE3000**: browse and sign in (Appendix E Part 1) | 9 tests in total (guitar-ui 0; link 1; keys 1; grid 1; tone3000 has test lines but no counted #[test]) | A pure test for each listed gesture. The midpoint reset is kept, or changed on purpose and recorded. Panes open for each rig kind | about 15–20k (inferred). guitar-ui: drawing 6,785, behaviour 807, wiring 2,576, examples 681, and about 28,300 in screens that mix the two. Too mixed to measure closely; ±30% | rig, param, ui-kit (instruments worker for the engines) | **High**: 33k lines with 0 tests; the behaviour has to be read out of rsx |
| `engine/devices` (settings view, MIDI monitor) | studio-audio-settings 643; midi-ui 41 | One surface for both engines' audio device, sample rate and buffer; the MIDI monitor panel. The device backends themselves are **outside this slice** (§2.4) | audio-settings: 5 tests | The 5 pass; the settings round-trip through the device contract | about 0.6k | audio-device, midi-device | Low |
| `ui/kit` | daw-view-kit 13,313 (the shared part); daw-ui 26,770 (10,217 of it generated `art/generated.rs`, plus `art.bin` 4,054,764 B in git); audio-controls 6,894; signal-widgets 3,389; daw-theme 2,003; daw-view-tools 4,946 | Widgets: knobs, faders, meters, buttons, popups, which-key, mouse map plumbing, theme tokens and parts. Theme packs: `daw-view-kit/themes/fts-dark.frame` (190,655 B) and 7 `console/*.frame`; `daw-theme` loads packs from a link, validates, falls back and live-reloads. **daw-ui is mostly legacy**: its ArrangementView and MixerPanel are used only by engine-host's older workspaces, and its panel layouts, FX parameter browser, media browser, track panel and profile picker have no users outside it. Tools: the theme gallery (`--pack folder/owner/repo@rev/fts/reaper/ableton/none`), `bench` (frame costs), `blitz_shot`, `theme_export` | daw-view-kit: 28 tests; daw-theme: 29; daw-view-tools: 8; daw-ui and audio-controls: 0. Reference PNGs: `daw-ui/reference/tcp-ref.png` (85,128 B) and `mcp-zoom.png` (17,735 B) | daw-theme's 29 and daw-view-kit's 28 pass where their subject survives. Every widget has a "what it draws" test per state. Frame-cost bench numbers go into PERF.md as the baseline | about 8–10k (inferred). Most of daw-ui is unused or generated art, and look moves to Frame | Frame (pinned), param | Medium: what Frame must provide (§5) |
| `apps/studio`, `apps/studio-web`: hosting the screens | studio-view-link 572; engine-client 49; studio-rig-link 427; the extension mains (studio-arrangement/mixer/lyrics/navigator, keyflow-extension and 8 rig panes: 6-line `Guest::extension(..).serve()` mains); studio-panels 9,063 (minus the shell part); studio-ui 3,521 | Each view is an Architect extension process attached to the engine socket (natively), or linked in (web). studio-panels installs the key profile (`hooks::install`), registers the view actions and lays out the panes. Dead parts of studio-ui: `MixerView` 981 lines, `TakeReview`, `TransportStats`, `SongTitle`, `ConnectionBadge` (Appendix B §3–5) | panels 5; studio-ui 3 | The app starts, opens the golden template, and every pane registered today opens (the list is in `apps/studio/src/hosted.rs`) | about 3–4k of wiring (inferred); the extension-process layer is replaced by session carriers | session, carriers, every screen | Medium |

### 2.2 Control

| Feature | Old code | Behaviours | Old tests and references | The check | Size estimate | Depends on | Risk |
|---|---|---|---|---|---|---|---|
| `control/actions` (command line and MCP): `apps/studio-mcp` | studio-mcp 3,722 (serde_json and rquickjs only; links no architect) | **39 tools**: 29 curated (27 run one action each, 2 are composites), 6 generic (`actions`, `describe`, `run`, `batch`, `script`, `watch`) and 4 that stay in the bridge (`job`, `jobs`, `job_cancel`, `more`). 4 flags. Unix socket, one JSON line each way (architect-control/1). Socket search order: `--socket`, `STUDIO_MCP_SOCKET`, `$FTS_CONTROL_DIR`, `$XDG_RUNTIME_DIR/fts`, `<tmp>/fts`. Paging budget 24,000; jobs after 20 s. The JS `script` API (`studio.<tool>`, camelCase, `run`, `snapshot`, `all` ≤ 8). The curated tools' parameters are **fetched from Studio at run time**, from the engine's action declarations (§3) | 60 tests (bridge 10, script 17, agent 5, live 1, unit 27; plus 15 more test fns in `src` modules by count.py's count of 75). **No golden of tool names or schemas** | All the tests pass. **New golden, written before the rewrite**: the 39 tool names, their bridge-added parameters, and a dump of `actions` + `describe` for every action the running old app lists (about 580), checked into the rewrite. CI fails on a removed or renamed name or parameter | about 3.7k, ported (it's already small and independent) | every engine action (other workers) | **High**: today nothing pins the names except a uniqueness test; renames upstream change the MCP silently |
| `control/key-bindings` | keybinds 2,294; the profile data **inside the REAPER crate** `reaper-input/config/config/**.styx` (64 files, 537 bindings, compiled into keybinds with an `include_str!` that climbs out of the crate); daw-view-kit `keys.rs` (the REAPER id → window action table, `action_of`) | Studio's keymap.styx (the JSON subset of Styx) holds 92 default bindings: normal 17, insert 1, visual 3, editor 71. User override at `~/Library/Application Support/FastTrackStudio/keymap.styx` (macOS) or `$XDG_CONFIG_HOME/fasttrackstudio/keymap.styx` (Linux). `$FTS_INPUT_PROFILE` dir. 5 embedded profiles: Ableton, FTS, Logic, Pro Tools, REAPER. Arrangement keys are REAPER action ids (40044 = PlayStop…) mapped by `action_of`. Two which-key overlays (Appendix C §7; Appendix A §2) | keybinds: 2 tests | The 92 defaults and the 537 profile bindings parse. Each resolves to the same Studio action, and an unknown id stays `Unbound` and is logged. The user file's location is the same per OS | about 2.5k plus data | ui-kit; every action id | **Medium-high**: the plan's "REAPER is out" would drop the profile files and the id table that today's keys depend on (§6) |
| `control/control-surfaces` | control-surfaces 3,599 (**no dependents, 0 tests**) | Behringer X-Touch in Mackie Control mode, or any MCU unit: 8 strips plus master. Port matched by the substring `x-touch`. MIDI map in Appendix C §6 (pitch-bend faders, touch notes, V-Pots CC 0x10+, LED rings, strip buttons, assign/master keys, scribble-strip and colour sysex). 68 bindable actions. Zones in Styx (`config/xtouch.zones.styx`, overridable by `FTS_CSI_ZONES`): home, folder (the boot zone), fxmenu, sends, receives, fx. Gaps it states itself: no meter bridge, FX-param pages, timecode or hold/double-press. Bin `zon2styx` | none | Codec tests: each MIDI message in Appendix C §6 decodes to the same control, and each feedback message encodes the same. The zone file parses to the same bindings. With no dependents today, wiring it to the engine is new work, not parity | about 3k | transport, mixer, fx-chain; midir | Low (unused today) |
| `control/osc` | **none** | Studio serves no OSC address today (no `rosc`; the only traces are REAPER's key-event syntax and cue strings nothing sends) | none | Nothing to keep. OSC is a new feature | 0 | | none |

### 2.3 Project files

| Feature | Old code | Behaviours | Old tests and references | The check | Size estimate | Depends on | Risk |
|---|---|---|---|---|---|---|---|
| `project/import`: `rpp` | dawfile-reaper 20,899 (pure Rust, no REAPER FFI) | Reads and writes RPP, `.RTrackTemplate`, `.RfxChain` and `.RPL`: tracks, folders, items, takes, fades, envelopes (track, FX, tempo, automation items), FX chunks (VST/AU/CLAP/JS/LV2, containers, typed stock params), tempo (`TEMPOENVEX`, oracle-calibrated), markers/regions, MIDI, sends, colours. Also the builder, combining setlists (RPL), diff/apply, scaffold, and peaks (`.reapeaks`, `.sessionpeaks`). The `session` feature gives `from_rpp`/`to_rpp`/`to_rpp_patched`; automation items aren't modelled there. Bins `rpp_perf`, `decode_domains`. **There is no RPPXML format** (Appendix D §1) | 13 unit (tokeniser). From outside the slice: session-format's `rpp_roundtrip.rs` 15, `session_roundtrip.rs` 15, `project.rs` 7, `fixed_lanes.rs` 5, `composite_envelope.rs` 4. Fixtures: `resources/Template-with-takes-lanes.RPP` 180,136 B; `key-signatures.RPP` 11,359; `setlist/song_{a,b,c}.RPP`, `test_setlist.RPL`; `tempo-calibration{,-edge}.RPP`, `tempo-map-advanced.RPP` and 12 `tempo_*.tsv` oracles (unused); 5 more resources that nothing reads. Missing locally: `tests/fixtures/local/Goodness of God.RPP` | All 13 tokeniser tests and the 46 session-format round-trip tests pass, with **their fixtures moved inside the crate that reads them** (they climb paths today). New round-trip tests on every RPP fixture listed (read, write, read, equal), the tempo oracles among them | 20.9k, ported | track, item, take, tempo-map… (project worker) | Medium |
| `project/import`: `dawproject` and AAF | interchange 5,266 | DAWproject read/write (tracks, groups, clips, fades, automation CC/pitch-bend, tempo, markers, sends, hex colours; FX as metadata and opaque blobs). AAF read/write (mob slots, clips, fillers, transitions, comment markers; automation, MIDI and tempo TODO). DAWproject ↔ `.session` drops editor state, FX and markers (`markers_not_carried`) | 16 tests: `dawproject_bridge.rs` 7 (round trip, plus a sweep of the 20 `fixtures/dawproject/*.dawproject`), `dawproject_overlap.rs` 5, `composite_envelope.rs` 4. **24 AAF fixtures** (200,704–713,728 B) that no test reads | All 16 pass. Every DAWproject fixture round-trips. New: every AAF fixture parses with the track and clip counts its file declares. The documented drops stay documented, as tests that assert them | 5.3k, ported | | Medium |
| `project/import`: Ableton, Pro Tools, Logic (to add) | ableton 9,538; protools 6,116; logic 1,005 | **Ableton** `.als/.adg/.alc`: read and write (Live 12 XML, gzip), devices mapped to Rea* for RPP. **Pro Tools** `.ptx/.ptf/.pts` v5–12: read, and tier 1–2 byte patching (rename, colour, mix state, output, sample rate, native single-track writer, MIDI injection); tier 3 is unsupported, `feature_support()` wrongly says read-only, and velocity is read from the wrong offset (a comment says so). **Logic** `.logicx`: partial read (names, kinds, clips, take folders); markers, tempo, automation and writing are TODO. **The conversion to a project is in the REAPER crate** `daw-reaper/src/project_import.rs` (2,242 lines), with an older, diverged copy in daw-bridge | ableton: 12 unit; `studio/tests/als_rpp_roundtrip.rs` 3 (the mapping is written inside the test); `studio/tests/convert.rs` 2 (HeyLady.ptx → RPP). protools and logic: **0**. **Deleted in `b79cf3475` (2026-10-24, "cut tests to core")**: `protools/tests/{parse_fixtures,round_trip,round_trip_full,folder_hierarchy,fixture_summary}.rs`, `logic/tests/*`, `ableton/tests/{ableton_parse_fixtures,ableton_fixture_summary}.rs`, `interchange/tests/{aaf_fixture_summary,dawproject_round_trip,dawproject_parse_fixtures,integration}.rs`, about 22 `daw-reaper/tests/reaper_*.rs`, `pt_rpp_roundtrip.rs`, `pt_playlists_to_lanes.rs`. Fixtures that remain: `Farmhouse.als` 827,377 B, `LucidDreaming.als` 165,690; 21 Pro Tools files (18,103–979,659 B); `FileDecrypt.logicx` (about 1.6 MB), `Fire.logicx` (its `Alternatives/*/ProjectData` are missing locally). **15 studio-assets entries** (7 Fire ProjectData, 7 large `.ptx`, `lord-of-the-fight.aaf`) are listed only in `docs/imported/studio-adapters/assets.txt` and not in the root `assets.txt` | Restore the deleted suites from `b79cf3475^` and make them pass. Every listed fixture parses, and the ALS and PTX ones round-trip. HeyLady.ptx and the two ALS sets import to the same tracks, items, fades and tempo as today's `convert` produces (a golden written from the old binary). The 15 assets go back into `assets.txt` | about 17k ported, plus about 2k for the project import moved out of daw-reaper | the project contracts | **High**: tests deleted, fixtures partly missing, and the conversion sits in a crate the plan drops |
| `project/track-templates` (to add): organising a project by its tracks' names | dynamic-template 17,944 | A monarchy classification over track names. 88 rule files in Rust (drums, bass, guitars, keys, synths, vocals, choir, orchestra, strings, horns, percussion, reference, sfx, stem split, guide, VCA, headphones, talkback). Name parsing, buses, colours, icons, layouts, visibility, the scene language, grouping (gangs, slots, VCA). Applies the result to a file (RChunkTarget) or live. Builds the **golden template** (`template.rpp` 763,334 B, `vocal-fx.rpp` 32,472 B, `template.kf`, 36 `.rows` and 14 `.png` scene renders). CLIs `dynamic-template` and `golden-session`. Used by 7 engine crates, patch-list, studio-panels and studio-ui | 2 tests, plus 4 orphaned insta snapshots and 3 `.snap.new` (the test file was deleted). The golden template is read by the arrangement and mixer extension tests | Every golden file is regenerated byte-equal by the new code. The scene renders compare equal (rows exactly, PNGs within a tolerance). The restored `multitrack_examples` suite passes against its snapshots | about 16k ported (the rules are data written as code) | track, routing, mixer | Medium: the plan has no home for it, and the view tests depend on its golden |

### 2.4 Devices (outside this slice, recorded so nothing falls between workers)

Device backends are not in `adapters`. They are in `crates/studio-engine/daw/{audio,midi,standalone}` and `engine-host/src/native/ios_audio.rs`, which belong to the project+engine worker.

- **Audio** (cpal 0.18):
  - Linux: the PipeWire host first (plus its own `duplex_pw` on a raw `pw_filter`), then JACK (feature), then ALSA.
  - macOS: CoreAudio.
  - Windows: cpal's default, WASAPI (inferred; there's no ASIO feature).
  - iOS: its own RemoteIO duplex plus AVAudioSession.
  - wasm: WebAudio.
- **MIDI**:
  - Linux: PipeWire.
  - macOS: CoreMIDI.
  - Browser: Web MIDI.
  - Windows: midir only when its feature is on, which the default `native` set doesn't do, so Windows gets no MIDI input by default (inferred).
- **midir** is also used by the keys and kontrol rigs, lighting and control-surfaces.

Details: Appendix D §5.

### 2.5 Not in this repository, and not ported

| What | Crates (code lines) | What Studio still needs from it |
|---|---|---|
| **Frame** | frame 76,744; frame-architect 2,038; frame-doc 1,748; frame-cli 9,817; frame-mcp 346 = **90,693** | The DAW views use only theme types (`Theme`, `Value`, `Rgba`, `Schema`) and `live::LiveSurface`; mixer-view is the biggest user, with 46 references. plugin-faces (another worker's slice) is the heavy user: 1,266 references to the document model and the surface kit. frame-editor and frame-view use the theme host, embed and the surface protocol. frame-architect's 8 THEME_*/VIEW_CAPTURE actions are registered in the app (Appendix E Part 3; Appendix C §3) |
| **Shell (app-shell + Drive)** | dock 6,950; studio-shell 3,068; library 7,174 (no dependents); patch-list 838; rig/setlist 29 = **18,059**, plus about 4.6k of studio-panels (song tabs, setlist navigator, set list, collaboration, versions/save, loading screen, app menu) | engine-host uses `dock` and `studio-shell` (log ring, crash and flight log, self-update). `apps/studio` already uses the external app-shell for its window. Setlists, songs, orgs and accounts are in `apps/studio` (26,367 lines, 41 STUDIO_* actions) on Drive and auth, **not in this slice and not in app-shell** (§5) |
| **REAPER** | 26 crates, **81,993**: daw-reaper 21,500; reaper-input 26,235; reaper-config 6,919; reaper-dioxus 3,313; swell-ui 2,104; reaper-hwnd 1,528; signal-extension 1,457; reaper-embed 1,399; daw-bridge 1,302; daw-audio-sync 1,066; fts-icons 926; reaper-launcher 881; signal-reaper-controller 877; daw-actions 723; reaper-kbd 700; daw-perf-test 672; daw-reaper-dioxus-ext 327; daw-extension-runtime 179; daw-reaper-xtask 114; reaper-input-config 91; daw-reaper-dioxus-ext-test 46; dynamic-template-extension 15; adapters/studio 7,172; themer 2,199; xtask devtools 169; xtask session-reaper 79 | Three things must be taken out before they go. (1) `daw-reaper/src/project_import.rs`, the format-to-project conversion for ALS, PT, AAF and DAWproject. (2) The key profiles in `reaper-input/config/config` and the REAPER id table, for key-bindings. (3) `dawfile-reaper`, which is ported. engine-domain's 28 uses of `studio::reaper::Reaper` (layouts, ExtState, setlist polling, colour) belong to the engine worker. **Every native engine build links daw-reaper today**: engine-domain takes `dynamic-template/reaper` unconditionally, though nothing outside the crate uses the REAPER-gated code (Appendix D §3) |
| **Dead, non-REAPER** | studio-views 386 (no dependents, not linked by `hosted.rs`); kit-sheet 0 (hosts a deleted test) | nothing |

## 3. The MCP and CLI surface

The rule: **programs depend on these names, and a rename is a break.**

### What has to be kept

- **studio-mcp**: all 39 tool names, the 4 flags, the socket search order, the wire protocol, and the script API.
- **The actions behind it**: the action ids the curated tools name, plus everything `actions` lists. These are declared in the engine (outside this slice) and in the slice: about 268 ids here (125 literal in studio-connect, 8 in frame-architect, 67 trait actions in the expression editor, 68 IGNITION_* in `actions.json`), and 41 STUDIO_* in `apps/studio`.

### What goes elsewhere

- **The `daw` CLI** (93 top-level subcommands, plus `actions` 11, `sync` 4, `reaper-config` 3) talks to a REAPER bridge socket. It goes with REAPER. Only `rpp-summary` and `combine` are file operations that `rpp` can keep (a recommendation, not a requirement).
- **frame-cli** and **frame-mcp** go to Frame.

What follows is the full inventory, unchanged from the research pass, with file:line for every name. Elsewhere in this file it's called **Appendix C**.


Paths are relative to the worktree root. "(inferred)" means read from names, docs or code shape and not traced end to end. Counts come from `rg` over the source, not from a build.

---

### 1. `studio-mcp` (crates/studio-connect/mcp)

Binary `studio-mcp` (Cargo.toml:17). Dependencies are only serde_json and rquickjs, so it speaks the control socket's protocol itself and does not link architect.

#### CLI flags (src/main.rs:24-49)

| flag | type | default | meaning |
|---|---|---|---|
| `--app NAME` | string | `studio` | socket name `<dir>/fts/<NAME>.sock` |
| `--socket PATH` | path | none | the socket path outright; env `STUDIO_MCP_SOCKET` |
| `--wait SECONDS` | f64, 0..600 | 20 | how long a call waits before it is answered as a job |
| `--budget BYTES` | usize, >=4000 | 24000 | largest answer before it pages |
| `-h`/`--help` | | | usage on stderr |

Socket path order (src/upstream.rs:78-101): `--socket`, then `STUDIO_MCP_SOCKET`, then `$FTS_CONTROL_DIR/<app>.sock`, then `$XDG_RUNTIME_DIR/fts/<app>.sock`, then `<tmp>/fts/<app>.sock`. When Studio is down, a call retries the socket for 15 s (main.rs:56).

#### Wire protocol to the app

- **Transport:** a Unix socket with one connection per call. The request is one line of JSON, `{"id":n,"method":m,"params":p}\n`, and the reply is one line (upstream.rs:166-200). The protocol is architect-control's (`architect-control/1`, Cargo.toml:13).
- **Methods the bridge uses:** `run {id,args[,ticket]}`, `describe {id}`, `actions {filter,category,effect}`, `batch`, `watch {since,max,wait_ms}`, `hello` (upstream.rs:58-60).
- **Server side:** `apps/studio/src/actions.rs:848-870` (`architect_control::server::Control::new(door_name(), Surface::new(..., list))`). Each caller is tagged `InvocationSource::Agent`.
- **The app's other doors:** an HTTP MCP via `architect_mcp::Server` on 127.0.0.1 with a random port and a bearer token, published in `~/.config/fts/studio-mcp.json` (actions.rs:880+). Luau goes through `architect_scripting` (`SCRIPT_RUN`).
- **MCP server side of the bridge:** `src/server.rs:74-85` handles `initialize`, `tools/list`, `tools/call`, `resources/list` (empty) and `prompts/list` (empty). It sends `notifications/tools/list_changed` and `notifications/progress` (server.rs:243, 320). `serverInfo.name` is `"studio"` and the default protocol is `2025-06-18`.
- **Schemas at runtime:** a curated action tool's input schema is fetched from Studio with `describe` (`takes`) at `tools/list` time (server.rs:109-152). The bridge then adds its own properties: `extras()` (tools.rs:323), always `wait`, and `if_revision` on non-read-only tools (server.rs:186-194). **No action schema is checked into the repo**, so the curated tools' arguments are defined by the engine actions listed below.

#### Tools (39 in total: 29 curated, of which 27 run one action and 2 are composites; 6 generic; 4 bridge)

Curated (src/tools.rs `curated()`, line 85):

| tool | action / exec | file:line | params (bridge-added) | required |
|---|---|---|---|---|
| session_tree | SESSION_TRACKS | tools.rs:89 | Studio schema + `view` enum tree/list/full, `fields` [str], `under` str, `wait` | from Studio |
| sections | SESSION_SECTIONS | tools.rs:94 | Studio schema + `wait` | from Studio |
| mix_state | MIX_STATE | tools.rs:99 | + `detail` summary/params/full | from Studio |
| signal_block | SIGNAL_CHAIN | tools.rs:104 | + `detail`, `block` str | from Studio |
| listen | LISTEN | tools.rs:110 | + `detail` summary/full | from Studio |
| block_measure | composite (LISTEN_BLOCK) | tools.rs:115; schema :509 | track str, block str, from str, to str, solo [str], exact bool, fresh bool, png bool, bands bool | track, block, from, to |
| listen_ab | LISTEN_AB | tools.rs:121 | + `detail`; `change` rewritten to [{action,args}] (fix_schema :370) | from Studio |
| listen_render | LISTEN_RENDER | tools.rs:126 | Studio schema | from Studio |
| listen_cache | LISTEN_CACHE | tools.rs:131 | Studio schema | from Studio |
| listen_hits | LISTEN_HITS | tools.rs:136 | Studio schema | from Studio |
| listen_align | LISTEN_ALIGN | tools.rs:141 | Studio schema | from Studio |
| mix_measure | MIX_MEASURE | tools.rs:146 | + `with_bands` bool, `detail` | from Studio |
| balance | composite (SESSION_TRACKS+MIX_MEASURE) | tools.rs:151; schema :589 | reference str, tracks [str], under str, depth int>=1, post_fader bool, from, to | reference, from, to |
| changes | SESSION_CHANGES | tools.rs:157 | Studio schema (since, offset, limit) | from Studio |
| track_set | TRACK_SET | tools.rs:163 | Studio schema + if_revision | from Studio |
| fx_params | FX_PARAMS | tools.rs:168 | + `choices` bool | from Studio |
| fx_set | FX_SET | tools.rs:173 | Studio schema + if_revision | from Studio |
| signal_block_set | SIGNAL_BLOCK_SET | tools.rs:178 | + `params` object | from Studio |
| signal_run | SIGNAL_RUN | tools.rs:183 | `args` rewritten to object (fix_schema :373) | from Studio |
| mix_snapshot | MIX_SNAPSHOT | tools.rs:188 | Studio schema | from Studio |
| mix_restore | MIX_RESTORE | tools.rs:193 | Studio schema | from Studio |
| mix_diff | MIX_DIFF | tools.rs:198 | Studio schema | from Studio |
| drums_level | DRUMS_LEVEL | tools.rs:204 | Studio schema | from Studio |
| drums_fundamental | DRUMS_FUNDAMENTAL | tools.rs:209 | Studio schema | from Studio |
| hits_list | HITS_LIST | tools.rs:214 | Studio schema | from Studio |
| hits_mark | HITS_MARK | tools.rs:219 | Studio schema | from Studio |
| session_mode | SESSION_MODE | tools.rs:225 | Studio schema | from Studio |
| session_open | STUDIO_SESSION_OPEN | tools.rs:230 | Studio schema | from Studio |
| engine_status | STUDIO_ENGINE | tools.rs:235 | Studio schema | from Studio |

Generic (`generic()`, tools.rs:244):

| tool | file:line | schema fn | params | required |
|---|---|---|---|---|
| actions | tools.rs:247 | :653 | filter str, category str, effect enum read-only/mutating/destructive | none |
| describe | tools.rs:253 | :664 | id str | id |
| run | tools.rs:259 | :672 | id str, args obj, ticket str, detail enum, if_revision int>=0 | id |
| batch | tools.rs:265 | :704 | steps [{id,args,ticket}] (max 64), stop_on_error bool, parallel bool, name str, if_revision | steps |
| script | tools.rs:271 | script.rs:71 | source str (JS async body), args any, timeout num 1..max, name str | source |
| watch | tools.rs:277 | :975 | since int, max int>=1, wait_ms int 0..30000 | none |

Bridge-only tools (`bridge_tools()`, tools.rs:287). These are not sent to Studio.

| tool | file:line | params | required |
|---|---|---|---|
| job | tools.rs:290 | job str, wait num 0..600 | job |
| jobs | tools.rs:295 | none | none |
| job_cancel | tools.rs:300 | job str | job |
| more | tools.rs:305 | result str, offset int>=0, limit int>=1 | result, offset |

**Script API** (script.rs:61-64, 199-201): `studio.<tool>` and its camelCase form (`studio.blockMeasure`, …), plus `studio.run(id,args)`, `studio.snapshot(name,opts)` and `studio.all([...])` (at most 8 at once).

**Bridge args stripped before Studio sees a call** (tools.rs:382): detail, view, fields, under, choices, with_bands, and `block` for SIGNAL_CHAIN.

#### Where the curated tools' actions are declared (engine, outside the slice)

| action | file:line |
|---|---|
| SESSION_TRACKS / SESSION_SECTIONS | crates/studio-engine/engine/studio-engine/src/actions/base.rs:72 / :197 |
| TRACK_SET | crates/studio-engine/engine/studio-engine/src/shared_actions.rs:15 (registered base.rs:1550) |
| MIX_STATE | crates/studio-engine/engine/engine-mix/src/mix_state.rs:27 |
| SIGNAL_CHAIN / SIGNAL_RUN / SIGNAL_BLOCK_SET | crates/studio-engine/engine/engine-mix/src/clap_host/signal.rs:31 / :40 / :49 |
| FX_PARAMS / FX_SET | crates/studio-engine/engine/engine-mix/src/fx_actions.rs:35 / :44 |
| MIX_SNAPSHOT / MIX_RESTORE / MIX_DIFF | crates/studio-engine/engine/engine-mix/src/mix_snapshot.rs:44 / :53 / :62 |
| LISTEN / LISTEN_HITS / LISTEN_RENDER / LISTEN_AB / LISTEN_BLOCK / LISTEN_CACHE / LISTEN_ALIGN | crates/studio-engine/engine/engine-listen/src/listen.rs:51 / 64 / 77 / 90 / 103 / 112 / 121 |
| MIX_MEASURE | crates/studio-engine/engine/engine-listen/src/mix_measure.rs:40 |
| SESSION_CHANGES | crates/studio-engine/engine/engine-collab/src/agent.rs:45 |
| DRUMS_FUNDAMENTAL / DRUMS_LEVEL | crates/studio-engine/engine/engine-edit/src/actions/edit.rs:23 / :225 |
| HITS_LIST / HITS_MARK | crates/studio-engine/engine/engine-edit/src/hits.rs:3243 / :3283 |
| SESSION_MODE | crates/studio-engine/engine/engine-runtime/src/client/actions.rs:13 |
| STUDIO_SESSION_OPEN / STUDIO_ENGINE | apps/studio/src/actions.rs:354 / :410 |

#### Tests (60 `#[test]` in total)

| file | tests |
|---|---|
| tests/bridge.rs | 10 (fake upstream; includes socket-path test :198) |
| tests/script.rs | 17 |
| tests/agent.rs | 5 |
| tests/live.rs | 1 (needs a running Studio; skipped otherwise) |
| src/shape.rs | 20 |
| src/page.rs | 7 |
| src/jobs.rs | 5 |
| src/tools.rs | 3 (names unique and short, descriptions small, bridge args never reach Studio) |
| src/script.rs | 3 |
| src/agent.rs | 2 |
| src/recall.rs | 2 |

There are **no golden or snapshot files of tool schemas**. The tool names are pinned only by the `tool_names_are_unique_and_short` test (tools.rs:1016). Docs: `apps/studio/docs/mcp.md`. It still says `features/agent-mcp`, a stale pre-monorepo path.

---

### 2. `daw` CLI (crates/studio-engine/adapters/studio)

- **Binary:** `daw`, `src/bin/daw.rs`, `required-features = ["cli"]` (Cargo.toml:93-96). It calls `studio::cli::cli_main` (src/cli/command.rs).
- **Mounting:** the same tree is mounted as `fts daw …` (inferred; the `fts` CLI is outside this repo).
- **Framework:** clap derive, `#[command(name="daw")]` at command.rs:35.
- **Global flags:** `--socket PATH` (REAPER bridge socket; auto-discovered from /tmp) and `--json` (command.rs:38-43).
- **Env:** `FTS_REAPER_CONFIG_REPO`, `FTS_REAPER_RESOURCES` (default `~/fts-dev`) for reaper-config (command.rs:1472-1481).

There are 93 top-level subcommands (kebab-case per clap); positional args and `--flags` are listed for each.

| subcommand | line | args |
|---|---|---|
| reaper-config {export,apply,diff} | 59 / 1452 | [resources] each |
| info | 64 | |
| tracks | 66 | |
| track | 68 | track |
| fx | 73 | track |
| params | 78 | track fx |
| last-touched-fx | 85 | |
| bypass-fx | 87 | track fx |
| enable-fx | 94 | track fx |
| fx-add | 101 | track name [--at u32] |
| fx-remove | 111 | track fx |
| fx-enable | 118 | track fx on/off |
| fx-move | 127 | track fx index |
| fx-set-param | 136 | track fx param(u32) value(f64) |
| fx-set-param-name | 147 | track fx param(str) value |
| fx-ui | 158 | track fx action |
| fx-preset | 167 | track fx action [--index] |
| transport | 179 | |
| play / stop / pause / record / play-pause / loop | 181-191 | |
| markers / regions | 193 / 195 | |
| plugins / loaded-plugins | 197 / 199 | |
| load-plugin | 201 | path |
| ping | 206 | |
| service-catalog | 208 | |
| call | 212 | target [--args JSON] |
| op | 220 | op |
| batch | 225 | program |
| launch | 231 | [--profile] [--config] |
| sync {spawn,connect,status,stop} | 245 / 653 | spawn: --count (2) --profile (fts-reaper) |
| profiles | 250 | |
| quit | 252 | [--pid] |
| projects / new-project | 258 / 260 | |
| select-project | 262 | guid |
| open | 267 | path |
| close | 272 | [--guid] |
| save / save-all / undo / redo | 278-284 | |
| run-command | 286 | command |
| add-track | 291 | [--name] [--at] |
| remove-track | 300 | track |
| mute / unmute / solo / unsolo / arm / disarm | 305-330 | track |
| select-track / deselect-track | 335 / 340 | track |
| track-rename | 345 | track name |
| track-color | 352 | track color |
| track-folder-depth | 359 | track depth |
| track-set | 366 | track field value |
| track-move | 375 | track index |
| track-ext-state | 382 | track section key [value] |
| track-ext-state-delete | 393 | track section key |
| audio-engine | 402 | |
| audio-engine-do | 404 | action |
| action (hidden) | 410 | action_id |
| action-lookup (hidden) | 416 | command_name |
| action-toggle (hidden) | 422 | command_name on/off |
| actions {list,sws,reaper,non-reaper,registered,aliases,exec-alias,lookup (alias `status`),exec (alias `run`),toggle,toolbar} | 429 / 673 | list…registered: --filter(all, list only) --section(main) --query --limit --columns(id,name,section,provider,description); exec-alias alias; lookup command_name; exec action_id; toggle command_name state |
| theme-reload | 437 | [path] |
| theme-paths | 442 | |
| toolbar | 444 | |
| toolbar-live | 446 | [--target] |
| toolbar-config | 452 | path [--target] |
| toolbar-add / toolbar-update | 460 / 485 | command_name label --target(main) --workflow(daw-cli) --position --icon --icon-kind(file-name) --flags(0) |
| toolbar-remove | 510 | command_name --target |
| toolbar-move | 518 | command_name position --target |
| toolbar-icon | 528 | command_name --target --icon --icon-kind --clear |
| screensets | 545 | |
| screenset-capture | 547 | id --name --description --kind(window/track-set/selection-set) --tag* --apply-action* --persist(true) |
| screenset-show / screenset-apply | 572 / 577 | id |
| screenset-delete | 582 | id --persist |
| rpp-summary | 592 | path |
| items | 597 | track |
| takes | 602 | track item |
| take-delete | 609 | track item take |
| take-preserve-pitch | 618 | track item take on/off |
| take-set-source | 629 | track item take path |
| combine | 640 | input [-o/--output] [--gap 0] |

CLI tests: `tests/profiles_cli.rs`, `tests/reaper_actions_cli.rs`, `tests/reaper_config.rs` (and convert, reified_ops, als_rpp_roundtrip).

---

### 3. Frame tools

#### xtask/frame-cli (19 binaries, hand-rolled argv parsing, all in src/bin/)

| bin | args |
|---|---|
| engine_probe | --url (ws://127.0.0.1:4040/vox) --rig (guitar or none) --set ADDR=VALUE --catalog-out FILE |
| export_markup | --out F --theme stage-dark/daylight |
| font_sheet | --out F --scale N |
| import_diagnostics | `<figma_export_or_api_json>` |
| render_diagnostics | `<figma_export_or_api_json>` |
| kit_sheet | --out --family knob/meter/button/switch/lever/panel/viz/material --only a,b --scale --swatch --fx gpu/fallback/off --save-markup F |
| load_profile | (input positional, inferred) --iterations N |
| make_lit_viz_examples | --out-dir (examples/surfaces) --bare DIR |
| make_viz_examples | --out-dir |
| make_rig_panels | --out-dir --time 1.28 |
| mock_engine | --port 4040 --rig guitar/none |
| render_png | `<json>` (inferred) --out --root FIGMA_ID --width --height |
| render_surface | --out --markup --catalog --theme --set addr=v* --text addr=str* --stream ID=V,..* --stream-file --level --demo-feeds --scale --fx --time --frames --fps --columns --gif --frames-dir --set-at T:addr=v* --stream-at T:ID=V* |
| render_svg | needs feature svg_export; argv handled by `frame::render::svg::run_cli` |
| svg_canonical_diff | (2 svg positional, inferred) --precision --json |
| svg_structure_diff | (2 svg positional, inferred) --abs-tol --rel-tol --json |
| visual_diff | `<actual.png> <expected.png> [threshold_percent]` |
| wgpu_preview | `<json>` (inferred) --root --width --height --title |

#### xtask/frame-mcp (stdio MCP; `serverInfo.name = "frame"`)

- **Flags:** `--file surface.frame`, `--engine ws://HOST:PORT/vox`, `--rig NAME`, `--library ws://…/vox`, `--surface ID` (main.rs:1-25, USAGE :46).
- **Rule break:** main.rs:36 `include_str!("../../../crates/studio-core/frame/frame/src/document/text/REFERENCE.md")` climbs out of the crate, against the AGENTS.md rule.
- **Tools:** 18 from `frame::design::session::tools()` (crates/studio-core/frame/frame/src/design/session/mod.rs:1103) plus `animate` (session/animate.rs:14), plus 2 of the bridge's own (`reference`, `refresh_catalog`, frame-mcp main.rs:~348-372), 21 in total.

| tool | file:line | params | required |
|---|---|---|---|
| describe | mod.rs:1108 | node | none |
| read | mod.rs:1114 | node | none |
| catalog | mod.rs:1120 | none | none |
| lint | mod.rs:1126 | none | none |
| write | mod.rs:1132 | parent, markup str, index int | parent, markup |
| replace | mod.rs:1141 | node, markup | node, markup |
| remove | mod.rs:1150 | node | node |
| move | mod.rs:1156 | node, parent, index | node, parent |
| add_control | mod.rs:1165 | parent, kind enum knob/fader/button/trigger/footswitch/meter/readout, bind, size enum small/medium/large/stage, name | parent, kind |
| components | mod.rs:1174 | family enum knob/meter/button/switch/lever/panel/material | none |
| fonts | mod.rs:1183 | none | none |
| add_component | mod.rs:1189 | parent, component, bind, size num, variant, legend, name, scale[], options[], ink, keep_case, sweep, touch, reverse | parent, component |
| bind | mod.rs:1198 | node, kind, source, slots obj | node |
| generate | mod.rs:1207 | theme enum stage-dark/daylight | none |
| set_theme | mod.rs:1216 | theme | theme |
| undo / redo | mod.rs:1226 / 1232 | none | none |
| animate | animate.rs:14 | node, add, set, remove, clear, preset, args, target, from, to | node |
| reference | frame-mcp main.rs:~348 | none | none |
| refresh_catalog | frame-mcp main.rs:354 | none | none |

#### crates/studio-core/frame/frame-architect (vox/architect RPC services)

| service | file:line | methods |
|---|---|---|
| `SurfaceEngine` (`#[architect::rpc]`) | src/engine.rs:21-36 | catalog, values, set_param(addr,value,phase), invoke(action), select(collection,index), request_feeds(requests), texts, set_text(addr,text); subscribe: param_changes, telemetry |
| `SurfaceStore` (`#[architect::rpc]`) | src/library/proto/mod.rs:410-438 | list(query), get(id,version), preview(id), publish(content,meta), catalogs; subscribe: updates(id), changes |
| ws transport | src/remote.rs:56,79,101; src/library/link/mod.rs:27,41,53 | connect_ws, connect_ws_stream, serve_ws (path `/vox`, inferred from the CLIs) |
| theme actions (ActionMeta) | src/theme.rs:58-95 | THEME_INSPECT, THEME_ERRORS, THEME_APPLY, THEME_EDIT, THEME_RELOAD, THEME_SAVE, THEME_REVERT, VIEW_CAPTURE (8) |

---

### 4. Other binaries in the slice

| bin (crate) | file | commands / args |
|---|---|---|
| dynamic-template | crates/studio-engine/adapters/dynamic-template/src/main.rs | `<input>...` -v/--verbose -t/--tree -j/--json -g/--golden; `--inspect <rpp>`; `--apply-buses <in.rpp>... [-o out]` (usage :128) |
| golden-session (same crate) | src/bin/golden-session.rs | `[FIXTURES_DIR]` |
| dynamic-template (2nd, reaper/adapters/dynamic-template-extension) | src/main.rs | inactive SHM guest stub. **Duplicate bin name** with the one above |
| fts-themer | crates/studio-connect/theme/themer/src/bin/fts-themer.rs | global `-t/--theme PATH`; info; colors [-f filter] [-g group]; set key=#rrggbb...; accents; add-accent name color [--from blue] [--keep-tone]; apply [from.styx] [--dry-run] [--set K=#..]* [--swell DIR]; restyle [from] [--dry-run]; generate [--dry-run] [--traced]; walter [--dry-run]; shot [-o out.png] [--profile] [--geometry 1920x1200x24] [--display :97] [--settle 14] [--plugin]* [--action]* [--window] [--full]; thresholds [--check] (11 subcommands) |
| daw-view-tools | crates/studio-connect/tools/daw-view-tools/src/bin/daw-view-tools.rs | gallery --pack <folder/owner/repo[@rev]/fts/reaper/ableton/none> [--theme] [--shot]* --out DIR; shots; verify |
| bench | …/bin/bench.rs | `[project]` (or env SESSION_DAW_PROJECT); size env (SIZE_ENV); `just daw-bench [tracks items]` |
| theme_export | …/bin/theme_export.rs | `[out.frame]` |
| blitz_shot | …/bin/blitz_shot.rs | `<song.rpp> <out.png> [scroll_x] [scroll_y]`; env FTS_BLITZ_WINDOW/LOG/DOCKED/FRAMES/EXPORT/LEVELS |
| theme_diff | crates/studio-connect/kit/daw-view-kit/src/bin/theme_diff.rs | `native.png themed.png diff.png [x0,y0,x1,y1]` |
| daw-theme | crates/studio-connect/theme/daw-theme/src/main.rs | check <pack> [theme]; list <pack>; spec |
| plugin-faces | crates/studio-connect/plugin-ui/plugin-faces/src/main.rs | `OUT_DIR [--only PREFIX…]` |
| frame-surface | crates/studio-connect/plugin-ui/frame-view/src/bin/frame-surface.rs | `--manifest`; env FRAME_SURFACE_DOCUMENT; otherwise started by a host |
| fts-icons | crates/studio-engine/adapters/reaper/adapters/fts-icons/src/bin/fts-icons.rs | search query... [--limit 48]; make id [--file --icon --bg --border --hover-icon --hover-bg --hover-border --clicked-icon --clicked-bg --clicked-border …] + out args; build config [--install] [--resource-path]* [-o out]; init [icons.toml]; paths |
| reaper-launcher | …/reaper-launcher/src/main.rs | no args: read launch.json, patch reaper.ini, exec REAPER; `install-icons --id <id> --rig-type <type> [--no-tint]` (feature icon-gen) |
| rpp_perf | crates/studio-engine/adapters/reaper/dawfile-reaper/src/bin/rpp_perf.rs | --fixture P --warmup N --repeat N --typed-mode full/summary -h |
| decode_domains | …/dawfile-reaper/src/bin/decode_domains.rs | --fixture P --repeat N -h |
| keybind-editor | …/reaper-input/src/bin/keybind-editor.rs | `[CONFIG_DIR]` (Blitz window) |
| mousemap | …/reaper-input/src/bin/mousemap.rs | `<file>` --all --table --settings-only -o/--out -h |
| zon2styx | crates/studio-engine/adapters/control-surfaces/src/bin/zon2styx.rs | `<files-or-dirs…>` > out.zones.styx |
| daw-reaper-xtask | …/daw-reaper/xtask/src/main.rs | [filter] --gui --keep-open |
| xtask-workflows | xtask/workflows/src/main.rs:186 | generate; check |
| fts-devtools | xtask/devtools | **library only**, no binary (install_plugin, install_extension, uninstall_extension, status) |
| fts-clap-host | xtask/clap-host/src/main.rs:~420 | `<bundle.clap or plugin name> [--index N] [--note-names] [--probe]` |
| session-reaper-xtask | xtask/session-reaper/src/main.rs | [filter] --gui --virtual --keep-open |
| fts-plugin-xtask | xtask/plugins/src/main.rs | delegates to `nice_plug_xtask::main()` (external; bundle-style subcommands, inferred) |
| kit-sheet | xtask/kit-sheet | **library only** (host of tests/plugin_knobs.rs) |
| kf | xtask/kf/src/main.rs | delegates to `keyflow_cli::cli_main` (also `fts keyflow`) |
| chart-import | xtask/chart-import/src/main.rs | --setlist F* --songs DIR [--map tsv] [--search DIR]* [--apply] |
| drum-corpus | crates/studio-connect/views/midi/expression-editor/src/bin/expression-editor-corpus.rs | probe path [--all]; sweep-midi/sweep-truth/sweep-wav [--out] [--spacings-ms a,b]; recall [--wav --truth --channel --min-spacing-ms 3 --threshold --tolerance-early-ms …]; enst (6 subcommands, clap) |
| viz | crates/studio-connect/views/lighting/viz/src/bin/viz.rs | 52 flags: --venue --view house/stage/top --snapshot --camera --cuelist --bpm --export --from-bar --to-bar --fps --width --height --haze --exposure --auto-exposure on/off --labels --select --loopback --body-glow --bench … (full list: --ambient --assets --bar --bench-snapshot --bench-warmup --canvas --cue --effect-name --effect-time --env-light --exclude --eye --gdtf-dir --grade --hide-props --house --look --look-name --max-universe --no-overlay --overlay --preview-effects --preview-frames --preview-looks --preview-macros --previews --recipes --screen-content --screens-off --settle-frames --show-props) |
| aimwash | …/lighting/viz/src/bin/aimwash.rs | `<fixtures.json> [--face M] [--min-tilt D] [--write]` |
| igcheck | …/lighting/viz/src/bin/igcheck.rs | `<show.ig-show>` or --venue DIR --profile F |
| ignition-pane | …/lighting/pane/src/main.rs | no args; architect extension guest (vox) |
| ignition-program | …/lighting/pane/src/bin/program.rs | `<ACTION_ID> ['{json}']` (runs IGNITION_* programming actions with no app) |
| studio-arrangement, studio-mixer, studio-lyrics, keyflow-extension, studio-navigator, studio-views | views/*/extension, views/navigator, features/studio-views | **no CLI args**; `architect_extensions::guest::Guest::extension(..).serve()`, protocol supplied by the host (inferred: stdio/env from architect-extensions) |
| studio-rig-{grid,status,setlist,switches,macros,browser}, studio-audio-settings, studio-keys | views/rig/*/src/main.rs | same: no args, `Guest::extension(..).serve()` (6-line mains) |

---

### 5. OSC

| finding | where | in slice? |
|---|---|---|
| **No OSC library** (`rosc` appears in no Cargo.toml or .rs), no UDP OSC sender or receiver, no `.ReaperOSC` files | whole worktree | n/a |
| REAPER kbd event syntax `osc:/msg[:f=Float\|:s=String]` parsed into `InputEvent::Osc{path,float_value,string_value}` | crates/studio-engine/adapters/reaper/adapters/reaper-input/src/input/event_parser.rs:8,23-28,93-94 | yes (adapters) |
| Cue `commands` strings `"osc /show/end"` (authoring), `"osc /clip/1 start"` (test). These are opaque host commands drained by `CuePlayer::drain_commands`, and the viz only logs non-camera lines, so nothing sends them | crates/studio-engine/lighting/daw/src/bin/authorshow.rs:1778; crates/studio-engine/lighting/show/src/cue.rs:203,5189; data crates/studio-engine/lighting/data/songs/bye-bye-bye.json; consumer crates/studio-connect/views/lighting/viz/src/camera.rs:985 | data/show: no; consumer: yes |
| REAPER's `OSC` resource folder copied into the test rig | crates/studio-engine/adapters/reaper/adapters/daw-reaper/xtask/src/main.rs:163 | yes |
| REAPER Preferences > Control/OSC/Web HWND ids | crates/studio-engine/adapters/reaper/adapters/reaper-hwnd/src/dialogs/preferences/control_osc.rs | yes |
| Comments only ("OSC/MIDI bridges") | daw-proto event_bus, daw/control event_bus.rs:9,83, daw-reaper control_surface.rs:52, daw-bridge lib.rs:680 | partly |
| Unrelated "OSC" means oscillator (synth, Omnisphere import) | signal/rigs/synth, sampler, signal-proto | no |

The repo defines **0 OSC address patterns** that it actually serves.

---

### 6. Control surfaces (crates/studio-engine/adapters/control-surfaces, package `control-surfaces`, doc name "daw-csi")

- **Devices:** Behringer X-Touch in Mackie Control mode. The MCU codec covers any MCU-compatible unit (8 strips + master). Ports are matched by a case-insensitive substring, `CsiConfig.device_match` = `"x-touch"` (driver.rs:50-61; midi.rs).
- **Features:** `default = ["midi-hardware"]`, and `midi-hardware = ["dep:midir"]` gates `driver` and `midi` (Cargo.toml).
- **Users:** none. It is declared in root `[workspace.dependencies]` (Cargo.toml:99) and is a workspace member, but no crate depends on it. **Unused** apart from its own example (`examples/xtouch_test.rs`) and the `zon2styx` bin.
- **Known gaps (lib.rs:43-45):** no meter bridge, no FX-param pages, no timecode, no hold/double-press.

MIDI map (src/mcu.rs:9-18, 48-200):

| control | MIDI in | feedback out |
|---|---|---|
| faders 1-8 + master | pitch-bend per channel 0-7, 8 = master, 14-bit | same (motor) |
| fader touch | note 0x68+strip (0x70 master) | |
| V-Pots | relative CC 0x10+strip (sign-magnitude) | LED ring CC 0x30+strip |
| V-Pot press | note (inferred 0x20+strip) | |
| strip buttons | REC 0x00-07, SOLO 0x08-0F, MUTE 0x10-17, SELECT 0x18-1F | note echo vel 0x7F/0x00 |
| assign keys | Track 0x28, Send 0x29, Pan, Plugin, EQ, Inst | LED |
| master section | BankL/R, ChannelL/R, Flip, GlobalView, Name/Value 0x34, SMPTE/Beats 0x35, Shift/Option/Control/Alt, F1-F8, Auto Read/Write/Trim/Touch/Latch/Group, Save, Undo, Cancel, Enter, Marker, Nudge, Cycle, Drop, Replace, Click, SoloGlobal, Rew, FF, Stop, Play, Record, Up/Down/Left/Right, Zoom, Scrub, jog wheel | LED |
| meters | | channel pressure `strip<<4 \| level` (not driven yet) |
| scribble strips | | sysex `F0 00 00 66 14 12 pos … F7` (7 chars/strip, rows at 0 and 56) |
| X-Touch strip colours | | sysex `F0 00 00 66 14 72 c0..c7 F7` |

- **Bindable actions:** 68 variants of `enum Action` in src/action.rs:25. Examples: TrackVolume/Pan/PanReset/Mute/Solo/RecordArm/Select/SelectAdditive/RangeSelect/TogglePolarity, FolderSpill, VcaSpill, Send*/Receive*, FxMenuSelect/Bypass, FxParam, Fx Next/Prev Preset, LastTouchedFxParam, the display widgets, MasterVolume, Play, Stop, Record, ToggleLoop, NudgePosition, JogPosition, Bank/BankSends/BankReceives/BankFxParams, ClearAllSolo, UnmuteAll, GoZone, SaveProject, Undo, Redo, Command, Add/Prev/NextMarker, Flip, Toggle, ToggleScrollLink, TrackAutoMode, CycleInputMonitor, ToggleMetronome, CycleTimeDisplay, NoAction.
- **Zones:** written in Styx.
  - The built-in file is `config/xtouch.zones.styx`, embedded with `include_str!` (zones.rs:47) and replaceable through env `FTS_CSI_ZONES=<path>` (zones.rs:327).
  - The schema is `config/zones.schema.styx`; `config/xtouch-csi.zones.styx` is a CSI port.
  - Built-in zones: home, folder (the boot zone), fxmenu, sends, receives, fx. Modifiers are shift/control/option/hold/flip.
- **Home zone bindings** (xtouch.zones.styx:26-85):
  - **Strips:** fader→TrackVolume, vpot→TrackPan, push→PanReset, rec→RecordArm, solo→Solo, mute→Mute, select→Select.
  - **Transport:** jog→JogPosition 1 s/tick, rew/ff→Nudge ∓5 s, cycle→ToggleLoop.
  - **Banking:** bank ±8, channel ±1.
  - **Zone changes:** global_view→folder, plugin→fxmenu, send→sends, eq→receives.
  - **Other buttons:** smpte_beats→CycleTimeDisplay, save, undo (shift = redo), marker→AddMarker, left/right→markers, click→metronome, auto_* buttons→TrackAutoMode.

---

### 7. Key bindings

| item | finding |
|---|---|
| Studio keymap format | `keymap.styx` in the **JSON subset of Styx**, decoded by `architect_input::KeymapConfig::from_json_str` (features/keybinds/src/defaults.rs:1-34) |
| Shipped default (Studio views) | `crates/studio-connect/features/keybinds/defaults/keymap.styx`: modes normal/insert/visual; keymap sections normal 17, insert 1, visual 3, editor 71 = **92 bindings**. Values are action ids (`FTS_EDITOR_VIEW_*`), `mode:`, `motion:`, `operator:` |
| User override | macOS `~/Library/Application Support/FastTrackStudio/keymap.styx`; Linux `$XDG_CONFIG_HOME` or `~/.config` + `/fasttrackstudio/keymap.styx`; none elsewhere (defaults.rs:82-101) |
| REAPER-format profiles (also embedded for Studio) | `crates/studio-engine/adapters/reaper/adapters/reaper-input/config/config/**.styx`, real Styx (`bindings ( {keys "<space>", action 40044, desc, mnemonic, why} … )`) |
| Profile files (64 .styx in total) | ableton 2 (2 bindings), fasttrackstudio 22 (173), logic 9 (123), pro-tools 2 (5), reaper 9 (162), overlays 3 (10: fast-slip-edit, quick-edit, tempo-map), workflows 15 (62: fast-slip-edit, midi-drums, mode-edit/live/master/mix/organize/produce/record/scoring/video/write, quick-edit, scroll-zoom, tempo-mapping), plus `config/input.styx` and `config/input.schema.styx`. **537 `{keys …}` bindings** in total |
| REAPER runtime config | `~/.config/REAPER/FTS/input.styx` (profile @FastTrackStudio/@Logic/@ProTools, enabled, eat_handled_keys, debug_logging; hot reload ~1 s) (reaper-input/src/config.rs:3); profile dirs `~/.config/REAPER/FTS/keybinds/<profile>` (keybind_config/loader.rs:20) |
| Rust-coded defaults (REAPER) | reaper-input/src/input/keybinds/defaults/{fast_slip_edit,logic,reaper,reavim,tempo_map}.rs |
| Embedding | `keybinds::embedded` has 5 profiles (ABLETON, FASTTRACKSTUDIO, LOGIC, PRO_TOOLS, REAPER; `PROFILES`, embedded.rs:15-300). Its `include_str!("../../../../studio-engine/…/reaper-input/config/config/…")` **climbs out of the crate into studio-engine**, against the AGENTS.md include rule (and a connect→engine file reach). `reaper-input-config` (build.rs) also embeds PROFILES/WORKFLOWS/OVERLAYS from `../reaper-input/config/config`. Workflows and overlays are not in keybinds::embedded |
| .kbd | `reaper-kbd` parses and serializes REAPER `reaper-kb.ini` (KEY/ACT/SCR lines), used by reaper-input. Only shipped file: `nix/reaper-config/reaper-kb.ini` |
| Mouse | reaper-input `mouse.styx`/`mouse-profile.styx` per profile; `mousemap` bin converts .ReaperMouseMap; daw-view-kit/src/mousemap.rs reads the same shape |
| Which-key overlays | `features/keybinds/src/dioxus/which_key.rs` (`WhichKeyOverlay`, `WhichKeyState`, `OverlayEntry`, feature `dioxus`); `kit/daw-view-kit/src/which_key.rs` (used by the arrangement view: views/arrangement/view/src/panel.rs:111,1118, widget.rs:3321); REAPER: reaper-input/src/input/which_key_overlay.rs + which_key_component.rs |
| Studio runtime loading | apps/studio/src/main.rs:301 calls `studio_panels::hooks::install()` (kit/panels/src/hooks.rs:9). (1) `key_profile::install()` takes `$FTS_INPUT_PROFILE` (a folder with profile.styx) via `keybinds::load_profile_dir`, else `keybinds::embedded::fasttrackstudio()`, else the kit's built-ins, then `daw_view_kit::keys::install_profile` (key_profile.rs:13-31). (2) Editor keymaps: `load_default_config()` + `load_user_config()`. (3) `daw_ui::keymaps` profile list from `keybinds::embedded::list()`. Actions carry a `shortcut` field in ActionInfo (hosted.rs:651) |
| Keybind editor | `keybind-editor [CONFIG_DIR]` (Blitz); reaper-input/src/keybind_config/{workflow_editor,composer,host}.rs |

---

### 8. Action declarations and counts

How the app's list is built:
- **Studio's own actions:** `apps/studio/src/actions.rs` `list()` (:754). There are 41 `STUDIO_*` ids, declared with a local `meta!(NAME,"ID",…)` macro (:113+). The list also gets the theme actions (`themes::install_actions`), self-update (`self_update.rs:114`), architect-scripting (`SCRIPT_*` and the saved scripts) and `EXT_VIEWS`.
- **Engine actions:** the engine's (daw extension) action list is fetched with `DAW_ACTIONS` and registered as forwarded through `DAW_RUN` (apps/studio/src/hosted.rs:579, 631-697; served by crates/studio-engine/extensions/daw/src/lib.rs:264,273). Agent calls to LISTEN, LISTEN_BLOCK, LISTEN_AB, LISTEN_RENDER, MIX_MEASURE and MIX_RENDER get `_origin: agent` (hosted.rs:599).
- **View actions:** registered by `studio_panels::hooks::register(daw_view_kit::actions::list())`.
- **Extension actions** (Keyflow, Ignition, rig views): they come through architect-extensions (inferred).

Declaration forms, counted by `rg` over non-test .rs files:
- `meta("ID",…)` const constructors (379 call sites)
- `meta!(NAME,"ID")` macros
- `ActionMeta{id:"ID"}` struct literals
- `.action("ID",…)` extension builders (160 call sites)
- `#[architect::actions]` trait methods, whose ids are derived from method names (10 files)
- `actions.json` manifests: `crates/studio-connect/views/lighting/pane/actions.json` has 68 IGNITION_* programming actions

| area | unique literal ids |
|---|---|
| all crates + apps + xtask | **515** (+68 IGNITION from actions.json + SCRIPT_*/saved scripts + trait-macro ids ≈ the ~580 runtime figure) |
| crates/studio-engine (engine 261, extensions 59) | 320 |
| crates/studio-connect | 125 (daw-view-kit 82 sites: SESSION_*; views/chart/extension 33: KEYFLOW_*; lighting/pane 17: IGNITION_* viz/show; mixer/view 8; arrangement/extension 5; features/studio-views 5; frame-view 4; rig/* 1-2 each; panels 2; navigator 1; lyrics 1) |
| apps/studio | 49 (41 STUDIO_* in actions.rs; rest in themes.rs, self_update.rs, hosted.rs dev actions :300-334) |
| crates/studio-core | 23 (frame-architect theme 8; studio-proto, daw-view, signal-proto) |
| crates/studio-engine/adapters | 0 literal; `#[architect::actions]` trait impls: dynamic-template/src/daw_module.rs (71 `#[action]`), daw-actions/src/{lib,groups,preroll,record,take_ranking}.rs (traits in studio-proto/daw-proto), daw-reaper/src/action_registry.rs (2). These are REAPER-side `FTS_*` command ids, not Studio's list (inferred) |
| xtask | 0 |

Id prefixes (unique literal): SESSION 118, STUDIO 117, KEYFLOW 32, DRUMS 28, TRACK 23, MIX 19 (MIX_VARIANT* in crates/studio-engine/engine/engine-mix/src/mix_variants.rs:75-147), IGNITION 17, FX 14, HITS 13, THEME 12, SIGNAL 10, AUTOMATION 10, LISTEN 9, COMP 8, DAW 7, ROOM 6, POI 6, ZONES 4 (engine-edit/src/actions/edit.rs:1901, hits.rs:3316+), VOCAL 4, RIG 4, FRAME 4, ENGINE 4, EDIT 4, SEND 3, AGENT 3, others 1-2. QUANTIZE: engine-edit/src/actions/edit.rs:1892. SENDS_*: engine-mix/src/mix_sends.rs (declared in a form these patterns missed, inferred).

Other: `crates/studio-connect/views/midi/expression-editor/src/interact/actions.rs` has 67 `#[action]` trait methods (in the slice).

**Slice total:** 125 (connect) + 8 (frame-architect) literal + 67 (expression-editor trait) + 68 (lighting actions.json) ≈ 268 action ids live in this slice.

## 4. Platforms

Found by grepping each crate for `target_os`, `target_arch = "wasm32"`, `target_family`, `cfg(unix|windows)` and OS-specific dependencies (objc2, cocoa, winapi, x11, midir). The counts are cfg occurrences.

| Crate | Platform code | What it does | Builds and tests on Linux? |
|---|---|---|---|
| studio-shell | ios 7, macos 9, linux 1, android 1, unix 2, wasm 10; deps objc2, objc2-foundation, objc2-ui-kit (iOS) | iOS scene/window/pasteboard hooks; macOS bundle self-update (copy beside the installed app, mount point); native flight-log folder | yes, except the iOS paths (they need an Apple SDK to compile). Leaves with the shell |
| studio-view-link | wasm 7, ios 1, macos 1 | native = an extension process on the engine socket; wasm = linked in | yes (wasm with the wasm32 target) |
| mixer-view | wasm 2, ios 2 | iOS touch layout differences (inferred) | yes; iOS paths only on macOS |
| guitar-ui | wasm 28, ios 4, macos 1 | tablet (iPad) screens, web build | yes; iOS paths only on macOS |
| signal-widgets | wasm 16, ios 1 | web and iPad variants | yes |
| daw-view-kit | macos 2, ios 1, android 1 | Cmd instead of Ctrl on macOS (`ModKey`), touch detection | yes |
| studio-panels | macos 3, linux 2, wasm 4 | paths per OS (keymap and profiles) | yes |
| keybinds | macos 2, linux 2 | user keymap path: `~/Library/Application Support/FastTrackStudio` vs `$XDG_CONFIG_HOME/fasttrackstudio`; no path on other OSes | yes |
| studio-mcp | unix 7 | Unix-socket client; **no Windows transport** | yes. Not on Windows today |
| themer | unix 1 | REAPER theme tool | not ported |
| dock | windows 1 | | leaves with the shell |
| tone3000 | macos 1, windows 1, unix 2 | where tokens and captures are stored per OS (inferred) | yes |
| rig/link | macos 1 | rig engine discovery path | yes |
| lighting/pane | wasm 27, linux 2, macos 2 | process view vs embedded; GPU surface per OS | yes |
| lighting/viz, bevy_pbr | wasm 30 / 39, android 1 | web build of the stage | yes (Bevy needs Vulkan or a software adapter for render tests) |
| chart, lyrics, arrangement and mixer extensions, navigator, keyflow-ui, editor-keyflow, studio-ui, audio-controls, daw-ui, expression-editor, studio-views | wasm only | browser builds (`studio-web`) | yes |
| xtask/clap-host | macos 9; deps objc2, objc2-app-kit, block2 | opens a plug-in GUI in an AppKit window | **macOS only** as written |
| adapters/studio | linux 4, macos 2, unix 3, wasm 1 | REAPER resource paths, socket discovery | not ported |
| dawfile-reaper | macos 2, unix 1 | default REAPER resource paths (inferred) | yes (ported as `rpp`) |
| REAPER crates: reaper-embed, reaper-dioxus, swell-ui, reaper-input, daw-reaper, daw-audio-sync, reaper-launcher | macOS (cocoa/objc), Linux (x11-dl), Windows (winapi) windowing | overlay windows and HWNDs inside REAPER | not ported |
| xtask/devtools | linux 1, macos 1, unix 1 | REAPER UserPlugins paths | not ported |
| frame-doc | linux 1 | fontique on fontconfig | goes to Frame |
| control-surfaces | midir (all OSes) | MIDI ports | yes; needs no device for codec tests |

**macOS only**:

- **iOS**: building it and testing the iOS paths (studio-shell, guitar-ui, mixer-view, studio-view-link, signal-widgets).
- **xtask/clap-host**: macOS only as written.
- **The CoreAudio/CoreMIDI device backends**: outside this slice.

Everything else in the ported part of the slice builds and tests on Linux. The screens' "what it draws" tests need no GPU, because they test descriptions, not pixels.

**Windows** is not covered today: the MCP bridge is Unix-socket only, and there's no Windows keymap path and no MIDI input by default.

## 5. Frame and the app shell as separate repositories

| | Exists? | Tags | What Studio uses at `6985ad98f` |
|---|---|---|---|
| **FastTrackStudios/frame** | Yes, but **archived on GitHub** (read-only). Default branch at `5989775`, last pushed 2026-11-26 | `v0.1.0`, `v0.1.1` (2026-09-28), `v0.2.0` (2026-11-01), `archive/main-2026-03`, `pre-monorepo`. Main is 38 commits past v0.2.0 | **Not a git dependency.** Frame is in the tree: `frame = {path = "crates/studio-core/frame/frame"}` (root `Cargo.toml:72`), and frame, frame-architect and frame-doc are workspace members, as are the tools frame-cli and frame-mcp. The comment above that line and `docs/frame.md` still say "its own repo, pinned by rev". That was true before the monorepo import (2026-11-25) and isn't now. Studio's copy is **newer** than the repo: of 650 vs 689 files, one source file differs (`embed/cpu.rs`, moved to vello_cpu 0.3 in `0ba7fe57f`), plus Cargo.toml changes. The repo also has `tools/desktop` and `tools/library-server`, which Studio doesn't carry. frame-editor and frame-view (plugin-ui) declare frame by direct path instead of `workspace = true`, which AGENTS.md forbids |
| **FastTrackStudios/app-shell** | Yes, active | `v0.2.0`, `v0.3.0`, `v0.3.1` | `apps/studio/Cargo.toml:50-57` pins `app-shell`, `app-shell-native` and `app-shell-extensions` by **rev** `46a0d04`, which is 41 commits past `v0.3.1` and 1 behind main. **Not by tag.** app-shell is "windows, decorations, tabs, splits, docking and the switcher, with no storage or framework inside" (its README). It holds no accounts, organisations, setlists or songs |
| Dock | Two of them. app-shell's docking (used by `apps/studio`), and Studio's own `kit/dock` (6,950 lines; used by studio-shell, studio-ui and engine-host) with `studio-core/proto/dock-model` | app-shell's tags | |
| Setlists, songs, accounts, organisations | **No repository named for them** (`dock`, `setlist(s)`, `song(s)`, `accounts` and `fts-account` all don't exist under FastTrackStudios) | | They live in `apps/studio` (outside this slice: 26,367 code lines, 8,456 test lines, 203 tests). It has 41 STUDIO_* actions: ORGS, ORG_CREATE/INVITE/JOIN/MEMBERS/REMOVE/SWITCH, SIGN_IN, ACCOUNT, SETS, SET_CREATE/DELETE/UPDATE/PLAY/SONGS/SONG_ADD/SONG_KEY/SONG_MOVE/SONG_REMOVE, SETLIST_FILES/FILE_OPEN, LIBRARY, LIBRARY_SONG_PUT, SERIES_PUT and others. It runs on **Drive** (`drive-*` at rev `2d07bee`; Drive has CalVer tags `v26.11.0`–`v26.11.25` but is pinned by rev, and the root `Cargo.toml` comment "no tags yet" is stale) and on **auth** (`architect-auth`/`auth-client` at rev `39f4bf2`). Plus `features/library` (7,174 lines, no dependents) and `features/patch-list` in this slice |

**What `ui/kit` and the `studio` app would pin**:

- **`ui/kit` → `frame`**, the core crate only. Its features: `host-scene`, `live`, `theme` (today's session-ui set, per `docs/frame.md`; the DAW views need only the theme types and `LiveSurface`).
- **`studio` → `app-shell`, `app-shell-native` and `app-shell-extensions`** for the window and dock; **`drive-client`, `drive-dioxus`, `drive-spine`, `drive-files`** for setlists, songs and their files; and **`auth-client`** for accounts and organisations.

**This blocks step 3, plainly:**

- **Frame has no tag that matches what Studio runs.** The repository is archived; v0.2.0 is older than Studio's in-tree copy; and the code now lives in Studio's monorepo. For `ui/kit` to pin Frame by tag, someone has to un-archive `FastTrackStudios/frame`, bring the monorepo copy back to it (the `embed/cpu.rs` change and the manifests), and tag it, e.g. `v0.3.0`. That's a decision and a tag, and both are outside these workers' rules.
- **app-shell exists and is tagged**, but Studio pins an untagged rev 41 commits past the newest tag. A new tag on app-shell is needed before the rewrite can pin it by tag.
- **The plan's "app-shell holds the dock, accounts, organisations, setlists and songs" is not what exists.** The window and dock are app-shell's; setlists, songs and their files are Drive's plus `apps/studio`'s 26k lines; accounts are auth's. Either the plan names three external repositories (app-shell, Drive, auth) and `apps/studio`'s shell code goes somewhere, or someone builds a shell repository that doesn't exist yet. Until that's decided, step 3's "`studio` app pins the shell by tag" has nothing to pin.

## 6. What the plan gets wrong or misses (this slice)

1. **The third repository is really three, and the shell code is in Studio.** app-shell has no storage; setlists and songs are on Drive; accounts are on auth. And 26k lines of org, setlist and song screens and actions sit in `apps/studio` itself, a crate no worker's slice names (§5).
2. **Frame isn't a separate repository today.** It's archived on GitHub, and its live copy is in Studio's tree, newer than its last tag. "Depend on it by pinned tag" needs it re-published first (§5). The plan also counts Frame as leaving, but these crates stay needed (theme types, `LiveSurface`, and plugin-faces' heavy use), so the repository has to be kept building with Studio's Blitz, vello and wgpu pins (`docs/frame.md`: "a Frame bump that moves one of them must wait for Studio").
3. **"REAPER is out" would take three things Studio needs with it.**
   - **The format conversion.** `daw-reaper/src/project_import.rs` (2,242 lines) is the only code that turns ALS, PT, AAF and DAWproject into a project. `studio::file::convert` writes only `.rpp`.
   - **The key profiles.** 64 `.styx` files with 537 bindings live in `reaper-input/config` and are compiled into `keybinds`.
   - **The arrangement's REAPER action-id table** (`daw-view-kit/src/keys.rs:action_of`; Space = 40044 and so on).

   All three must move into `project/import` and `control/key-bindings` before the REAPER crates are dropped.
4. **Import lists only `rpp` and `dawproject`.** It misses Ableton (9.5k), Pro Tools (6.1k), Logic (1.0k) and AAF (in interchange): about 17k lines, 22 PTX/PTF/PTS, 2 ALS, 24 AAF and 2 Logic fixtures.
5. **No home for `dynamic-template`** (18k): organising by track names, the scene language, and the golden template that the arrangement and mixer pixel/frames tests read. Added here as `project/track-templates`.
6. **"Port the tests first" needs history.** The file-format suites were deleted in `b79cf3475` (2026-10-24). The MIDI editor's 1,041 tests weren't imported at all. Both have to be recovered from git history (`b79cf3475^`, and the editor's pre-monorepo repository) before those ports start. Otherwise the parity row has nothing to pass.
7. **No golden for the MCP or action surface.** The curated tools take their schemas from the running app, and nothing in the repository pins about 580 action names. The rewrite needs a dump of the old app's `actions`/`describe` output checked in on day one (§2.2).
8. **The views are mostly "rewrite", not "port".** The plan's `gesture::step` split fits. But the behaviour inside today's views is 33–60% of their code, and in guitar-ui (33k lines, 0 tests) it's mixed into about 28k lines of rsx. Reading it out is the work, and the estimates above (about 60–70k new against about 213k rewritten) carry ±30%.
9. **stage-viz is bigger than the plan says**: 17.5k + 6.0k, plus a 31.7k vendored bevy_pbr fork that has to travel with it (there's no FastTrackStudios/bevy fork yet).
10. **Missing folders**:
    - `music/lyrics` (lyrics-view, with its Audience, Performer and Confidence Monitor screens).
    - The **performer screen** in studio-panels.
    - `engine/devices`' settings view.
    - `instruments/rig-browser` and `instruments/neural-amps` (tone3000), already in "to add".
    - `ui/navigator` is "to add", but the set-navigator half of it is shell.
11. **The editing tools are inside the arrangement today**: hit flags (HITS_*), swipe comp, the vocal leveler lane, the tempo lane, take volume curves. The plan's "editing-tools (to add)" must say they're lanes of `timeline-view`, or the row is lost between two features.
12. **Dead code to drop instead of port** (with evidence in Appendices A–E):
    - **No dependents**: library 7,174; studio-views 386; themer 2,199; daw-actions 723; control-surfaces 3,599 (kept as a feature); drums-ui 610; synth-ui 1,902; ignition-live-ui 5,435; reaper-input-config 91; kit-sheet; daw-reaper-xtask; dynamic-template-extension.
    - **Never compiled for Studio**: 12,945 lines of the expression editor.
    - **Legacy, used only by engine-host's old workspaces**: most of daw-ui (10,217 lines of generated art among it).
13. **iOS is a platform today**: studio-shell, guitar-ui (the tablet), mixer-view, studio-view-link and signal-widgets carry iOS code. The plan's apps list has no iOS app.
14. **OSC doesn't exist today**, so `control/osc` is a new feature, not parity. Control surfaces exist but are wired to nothing.
15. **Repository rules already broken in this slice, to fix on the way**:
    - `include_str!` across crates: keybinds → reaper-input, and frame-mcp → frame.
    - Fixtures read by climbing paths: session-format → dawfile-reaper.
    - A dangling symlink: `adapters/studio/tests/fixtures`.
    - Two binaries named `dynamic-template`.
    - Stale docs: `docs/frame.md`; `apps/studio/docs/mcp.md` names `features/agent-mcp`; `docs/fx-view.md` says "not built yet".

## 7. Totals

```text
$ python3 proposals/studio/count.py --total crates/studio-connect/views crates/studio-connect/kit \
    crates/studio-connect/features crates/studio-connect/mcp crates/studio-connect/theme \
    crates/studio-connect/tools crates/studio-connect/client crates/studio-engine/adapters \
    crates/studio-core/frame xtask/frame-cli xtask/frame-mcp xtask/workflows xtask/devtools \
    xtask/clap-host xtask/session-reaper xtask/kit-sheet xtask/plugins
code    test    tests   total   path
214913  19168   560     308964  crates/studio-connect/views
73634   7307    178     108198  crates/studio-connect/kit
10692   1088    35      14600   crates/studio-connect/features
3722    1792    75      6356    crates/studio-connect/mcp
4202    570     29      6452    crates/studio-connect/theme
4946    190     8       6561    crates/studio-connect/tools
49      0       0       88      crates/studio-connect/client
143913  9772    68      207114  crates/studio-engine/adapters
80530   2314    41      96684   crates/studio-core/frame
9817    0       0       10376   xtask/frame-cli
346     0       0       407     xtask/frame-mcp
2943    105     3       4242    xtask/workflows
169     0       0       245     xtask/devtools
365     0       0       590     xtask/clap-host
79      0       0       129     xtask/session-reaper
0       0       0       1       xtask/kit-sheet
3       0       0       3       xtask/plugins
550323  42306   997     771010  TOTAL
```

**Sum of the crate table's code column: 550,323. `count.py --total`: 550,323. Equal.** Test lines (42,306) and test functions (997) are equal too. The table has 95 rows, one per `Cargo.toml` with a `[package]`.

| Verdict | Crates | Code lines | Test lines | Tests |
|---|---|---|---|---|
| rewrite | 36 | 212,896 | 14,779 | 308 |
| port | 16 | 96,440 | 18,425 | 510 |
| port as vendor (bevy_pbr) | 1 | 31,684 | 187 | 4 |
| port into kit | 2 | 10,283 | 0 | 0 |
| rewrite as tests (daw-view-tools) | 1 | 4,946 | 190 | 8 |
| new skeleton (CI generator) | 1 | 2,943 | 105 | 3 |
| not in repo: frame | 5 | 90,693 | 2,314 | 41 |
| not in repo: shell | 5 | 18,059 | 2,752 | 84 |
| not ported (26 REAPER + 2 dead) | 28 | 82,379 | 3,554 | 39 |
| **total** | **95** | **550,323** | **42,306** | **997** |

Expected new code for what's ported or rewritten in this slice is about 190–230k lines (inferred). That's the row estimates plus ports at about their old size, with the 31.7k vendored fork counted once. The large uncertainty is the rig views and the MIDI editor.

## What couldn't be determined

- **Where the MIDI editor's 1,041 tests are now.** ARCHITECTURE.md reports them; they aren't in this tree. Recovering them means reading the editor's pre-monorepo repository, which wasn't searched (no network beyond GitHub's API was used, and only for the Frame and app-shell checks).
- **The exact action count at run time** (about 580). Only literal ids were counted (515 across the repository), because counting the live list needs the app running, and nothing was run.
- **Per-function behaviour/drawing splits** for guitar-ui (about 28k mixed) and midi-editor (about half and half, not counted per function).
- **Whether Windows ever built.** Inferred from the cfgs: the MCP is Unix-only, and there's no Windows keymap path and no default MIDI input.
- **The 15 studio-assets fixtures** are missing locally, so they weren't inspected.


## Appendices: the behaviour inventories

These are the research passes' notes, unchanged. Paths are relative to the old worktree. They are the full lists the feature rows in §2 point to.

## Appendix A: Arrangement, timeline, view kit, MIDI editor


Source: `/Volumes/dev-drive/wt/studio-parity-6985ad98f` at 6985ad98f, read only.
Paths below are relative to `crates/studio-connect/` unless they start with `crates/` or `docs/`.
"(inferred)" marks a conclusion drawn from reading the code, not something a test or doc states.

**How lines were counted.** "Code lines" means non-blank lines that do not start with `//` (doc and line
comments excluded; block comments are rare and were counted). An inline `#[cfg(test)] mod x {` block
was cut from the code count and reported as test lines. awk over each file, summed. Raw `wc -l` is
given where it says so.

| Crate (package) | Path | Raw lines | Code lines | Test lines | `#[test]` fns |
|---|---|---|---|---|---|
| arrangement-view | views/arrangement/view | 29,276 | 21,066 (src) | ~1,206 | 32 (6 ignored) |
| studio-arrangement (ext) | views/arrangement/extension | 1,334 | 1,038 | in tests/ | 5 |
| timeline | kit/timeline | 5,948 | 3,129 | 1,087 | 77 |
| daw-view-kit | kit/daw-view-kit | 19,430 | 13,710 | 320 + tests/ | 28 |
| daw-ui | kit/daw-ui | 40,333 | 30,037 (10,217 is generated `art/generated.rs`) | 0 | **0** |
| audio-controls | kit/audio-controls | 9,631 | 6,894 | 0 | **0** |
| editor (expression-editor) | views/midi/expression-editor | 57,299 | 36,546 src + 1,712 examples | 0 | **0** |
| midi-editor | views/midi/view | 3,148 | 2,492 | 0 | **0** |

---

### 1. Pointer gestures and tools

#### 1.1 The arrangement's mouse map (the table every press goes through)

`kit/daw-view-kit/src/mousemap.rs:table()` (41 rows, default "FTS"), resolved by `resolve()`.
Modifier bits (`kit/timeline/src/input.rs:ModKey`): Shift=1, Ctrl=2 (Cmd on macOS), Alt=4.
A chord with no row falls back to the plain gesture's row (`timeline::mouse::lookup`).
`snap` for every row = `options::SNAP != shift` (Shift flips the toolbar's snapping). It is decided at the press and kept for the whole drag.
Armed Razor (toolbar, `options::RAZOR`) takes every **plain** drag on ArrangeView/item body/edges/fade before the table (`RazorTool::claims`).

| Context | Gesture | Mods | Action |
|---|---|---|---|
| ArrangeView (empty lane) | Click | none | SetEditCursor (also seeks the transport) |
| ArrangeView | Drag | none | MarqueeSelect |
| ArrangeView | Drag | Shift, Shift+Alt | MarqueeAdd |
| ArrangeView | Drag | any chord with Ctrl | RazorArea |
| Ruler | Click | none | SetEditCursor |
| Ruler | Drag | none | TimeSelection |
| razor-area (Custom) | Drag | none | MoveRazorArea |
| razor-area | Click | none | RemoveRazorArea |
| razor-edge (Custom, ±6 px `RAZOR_EDGE_PX`) | Drag | none | ResizeRazorArea |
| razor-edge | Click | none | RemoveRazorArea |
| MediaItemFade | Drag | none | FadeIn (the zone picks in or out) |
| MediaItemFade | Drag | any Ctrl chord | FadeShape (**no shape change is implemented**; see §6) |
| MediaItemBottomHalf (body) | Click | none | SelectItem |
| body | Click | any Ctrl chord | ToggleItemSelection |
| body | Drag | none | MoveItem |
| body | Drag | Ctrl, Ctrl+Shift | RazorArea |
| body | Drag | Ctrl+Alt, Ctrl+Alt+Shift | SlipItem |
| body | Drag | Alt, Alt+Shift | CopyItem |
| MediaItemLeftEdge | Drag | none | TrimLeft |
| MediaItemRightEdge | Drag | none | TrimRight |
| Left/Right edge | Drag | any Ctrl chord | RazorArea |

Hit geometry: `views/arrangement/view/src/arrangement.rs` `ItemZone {Body, LeftEdge, RightEdge, FadeIn, FadeOut, Volume}`. GRAB = 6 px around edges and fade handles. HANDLE_BAND = 10 px along the item's top (fade handles). Volume is the dial in the top-right corner.
Click vs drag: `timeline::gestures::SLOP` = 3 px. Double-click: within 400 ms (`timeline::input::DOUBLE`) and SLOP. A click is decided on release (`timeline::input::Clicks`).

#### 1.2 Arrangement gestures (where each is implemented)

The order of dispatch is `views/arrangement/view/src/widget.rs:handle()`: hit flags → band double-click → swipe comp → touch (`fingered`) or mouse (`took`). The editing state machine is `arrange_edit.rs:Editor::{press, moved, release, key}`. A gesture's edits are committed as one named undo step on release (`widget.rs:settle`/`carry_out` → `commit_edits`).

| # | Gesture | Input | Result (engine edit/action) | File:function |
|---|---|---|---|---|
| 1 | Place edit cursor | click empty lane or ruler bars | cursor at time (snapped if snap), `Transport(Seek)` | arrange_edit.rs:press (Target::Lane / Ruler On::Bars), `TimeSweep` |
| 2 | Time selection | drag on ruler bars | selection between snapped ends, drawn live | arrange_edit.rs:moved/release (TimeSweep) |
| 3 | Marquee select / add | drag empty lane; Shift adds | selects items touched; `ITEMS_SELECT` | arrange_edit.rs:marquee_moved/marquee_released; timeline::gestures::Marquee |
| 4 | Select / toggle item | click body; Ctrl toggles | SelectItem / AddToSelection | arrange_edit.rs:release → select; widget.rs:click_item |
| 5 | Move item | drag body | `MoveItem(guid, x0)`; start snaps (`SnapRule::AnchorStart`); never before 0; **time only, stays on its track** (inferred: `ItemClip::shifted` ignores rows) | arrange_edit.rs:moved/release |
| 6 | Copy item | Alt+drag body | `CopyItem` at the drop; original untouched | arrange_edit.rs:release, spread_item_copy |
| 7 | Slip contents | Ctrl+Alt+drag body | `SlipItem` (offset clamped at the source start; dx right → offset down) | arrange_edit.rs:moved (`press.slip`), spread_item_slip |
| 8 | Trim left/right | drag edge | `TrimItem(guid, x0, len)`; min 0.01 s; items butted at that edge are trimmed with it (`joined`) | arrange_edit.rs:press (edges_at), timeline::drag::trim |
| 9 | Fade in/out length | drag fade handle | `SetFadeIn/Out(guid, len, existing shape)`, clamped to the item | arrange_edit.rs:moved/release (fade_drag) |
| 10 | Item volume | vertical drag on the item's dial | `SetItemVolume` on release (dB from y) | widget.rs:took (ItemTurn), set_item_volume |
| 11 | Take volume curve | press line = add point and drag; press point = drag; Alt+press point = delete | `SetTakeVolume(points)` | widget.rs:take_pressed/take_moved/take_released |
| 12 | Razor draw | Ctrl+drag or armed Razor | zero width until moved; area per row | arrange_edit.rs:razor_pressed/razor_moved; timeline::razor::RazorGesture |
| 13 | Razor move / resize / remove | drag area body / drag edge / click | moves or resizes; click removes | arrange_edit.rs:razor_pressed; timeline/razor/mod.rs |
| 14 | Locked drag | any drag with `options::LOCKING` on | moves nothing; press still selects; touch drag scrolls | arrange_edit.rs:moved; widget.rs:fingered |
| 15 | Refused edit | edit on a ragged folded row | `Effect::Refused`, sentence drawn on the row; ghost springs back (160 ms `SNAPBACK`) | arrange_edit.rs (Effect::Refused, Snapback); notice.rs |
| 16 | Ruler marker / region drag | drag marker; drag region start/end/body | `MoveMarker`, `SetRegionBounds`; marks on the same boundary move with it | arrange_edit.rs:press/moved/release (RulerPress, carry_joined) |
| 17 | Ruler lane click/drag (new mark) | click or drag in marks/regions lane | click: `AddMarker` or `AddRegion` one bar long; drag: region from–to (marks lane: one marker) | arrange_edit.rs:release (On::Lane) |
| 18 | Double-click a ruler band | double-click a section/marks band | time selection = that band (shortest under the pointer) | widget.rs:band_gesture |
| 19 | Tempo lane | click empty = new change at current tempo; drag a change sideways = move (on grid); drag up/down = bpm ±1 (Shift: 0.1); press empty and drag vertically = new change at that tempo; click a change = menu | `ARRANGE_TEMPO`: SetTempo/MoveTempo/RemoveTempo/SetMeter; the first change (t=0) never moves and is never removed | tempo_edit.rs; widget.rs:tempo_pressed/moved/released/tempo_menu_pressed |
| 20 | Automation point | press ground = add point and drag; press point = drag; Alt+press point = delete | SetEnvelope (one undo step per gesture) | automation_edit.rs:press/drag; widget.rs:took (lane_drag) |
| 21 | Automation item | drag name bar = move; Ctrl = pooled copy (other lanes too); Alt = delete; drag edges = resize; Shift+drag ground = new item over the span | Add/Move/Delete AutomationItem, SetAutomationItemBounds | automation_edit.rs |
| 22 | Automation lane height | drag lane bottom edge | SetLaneHeight | automation_edit.rs |
| 23 | Automation header | cross = hide; mode = list menu (native) | ShowEnvelope / AUTOMATION_SET_MODE | automation_edit.rs; widget.rs:took (Spot::Mode) |
| 24 | Vocal leveler lane | header switch on/off; drag dial up/down; Alt+click dial = reset; cross folds the four stages into the items | leveler edits | automation_edit.rs |
| 25 | Kit hit flags (Edit mode) | click flag = select (Ctrl keeps marker only); drag flag = `HITS_PLACE` (several: together); drag its foot = `HITS_STRETCH`; Ctrl+drag = `HITS_MOVE` (marker only); Alt+click = `HITS_REMOVE`; Shift+click = `HITS_MARK approve`; double-click strip of one piece = `HITS_ADD`; drag on kit rows/comp strip = marquee over hits/comp spans (Shift adds) | engine HITS_* actions | widget.rs:hit_gesture, flag_at (FLAG_REACH 5 px, FLAG_SLOP 2 px) |
| 26 | Swipe comp | plain drag along a non-comp take lane on a row showing lanes; shut folder = every child with lanes | `TRACK_COMP_FROM_LANE` (too short = click on the take's item) | widget.rs:swipe_gesture; swipe.rs |
| 27 | Track panel buttons | click Mute/Solo/Arm/Phase | `TRACK_SET` mute/solo/phase, `TRACK_ARM`; predicted at once (`assume`) | widget.rs:act |
| 28 | Track volume/pan | vertical drag on knob (KNOB_TRAVEL 150 px; Ctrl fine) | TRACK_SET volume/pan; touch/release for Touch/Latch automation | widget.rs:took (turning), turn, touch, turn_released |
| 29 | Track select | click name or panel background | `SESSION_SELECT_TRACK` | widget.rs:act (Control::Name) |
| 30 | Rename track | double-click name, then type; Enter commits (empty refused), Esc cancels, Backspace/Delete/←/→/Home/End | `TRACK_SET {name}` | widget.rs:act, typed; rename.rs |
| 31 | Folder collapse | click folder mark in rail | `SESSION_FOLD` (view fold, rows replanned) | widget.rs:act (Control::Folder) |
| 32 | Fixed lanes | `+`/lane name = show all lanes; ◀/▶ = lane before/after plays | `TRACK_SHOW_LANES`, `TRACK_LANE_STEP` | widget.rs:act |
| 33 | Automation button / FX / routing | click | automation menu; `SESSION_CLOSEUP {chain}` / `{routing}` | widget.rs:act, open_automation_menu |
| 34 | Edge autoscroll | hold a drag within 24 px of an edge | scrolls 900 px/s (`timeline::scroll::EDGE_*`) | widget.rs:edge_scroll |
| 35 | Wheel | wheel = scroll; Shift = sideways; with `z` held = zoom time; `z`+Shift = zoom rows (notch 40 px ≈ ×½) | camera | panel.rs:handle (Wheel); arrange_camera.rs:wheel; timeline::gestures::wheel |
| 36 | Zoom tool | hold `z` and drag: right = time in, down = rows in (e^(px/200); Shift: /800 fine); Alt = sweep box framed on release | camera | panel.rs (Drag::Zoom), timeline::gestures::ZoomDrag |
| 37 | Hand | middle-button drag pans | camera | panel.rs (Drag::Pan) |
| 38 | Touch | 1 finger on lanes scrolls (fling on release); 2 fingers pinch-zoom time; sideways across the track panel = expand (right) or compact (left); tap = click; near the play-cursor handle = scrub | ScrollBy / Pinch / Shape | widget.rs:fingered; timeline/scroll.rs |
| 39 | Popup menus | an open menu takes the next press (choose or close) | | widget.rs:menu_pressed; daw-view-kit popup.rs |
| 40 | Snap | to grid lines (division in force from grid regions, through the tempo map), and magnets within 6 px (`MAGNET_PX`): markers, section bounds, hit marks (editing), edit cursor, time-selection ends | | timeline/snap.rs; widget.rs:gather_magnets, snap_grid |

No file drag-and-drop or cross-panel drop exists in arrangement-view, the timeline or daw-view-kit (grep for drop handlers finds none). daw-ui's media browser says "drag-to-arrange comes behind it": not implemented (inferred).

**Context menus (arrangement):**

| Menu | Opened by | Items | File |
|---|---|---|---|
| Automation (track) | automation button | heading Track; Volume, Pan, Width, Mute, Volume pre-FX (ticked when shown); "Item volume curves"; leveler; heading "Track mode" + 6 modes; heading Effects; one "more" entry per FX → its parameters (+ Back) | automation_menu.rs:top, params, act |
| Automation mode | lane header mode spot | Trim/Read, Read, Touch, Latch, Write, Off | automation_menu.rs:modes |
| Tempo change | click a tempo flag | heading "<reading> at <t> s"; Meter: 2/4 3/4 4/4 5/4 6/8 7/8 9/8 12/8; Tempo: Half time, Double time (only if within 10–400 bpm); "Remove this change" (not on the first) | tempo_edit.rs:menu, picked |

**Toolbar toggles** (`kit/daw-view-kit/src/toolbar.rs:Toggle`): Mixer (x), Compact track panel, Follow play cursor, Metronome (mutes the Click track), Auto crossfade, Item grouping, Ripple per track, Grid lines, Snap, Lock, Razor tool, Tempo lane. Defaults (`crates/studio-core/proto/daw-view/src/options.rs`): RAZOR off, SNAP on, GRID on, RIPPLE off, AUTO_CROSSFADE on, GROUPING on, LOCKING **on** outside tests (the shell sets it from touch detection).

#### 1.3 timeline (shared by both editors)

| Piece | Behaviour to keep | File |
|---|---|---|
| Clicks | click on release; double within 400 ms and 3 px; a third click is a double then a single; release > 3 px away = no click; focus loss cancels | input.rs:Clicks |
| AxisLock | `Commit` locks after 4 px to the dominant axis | input.rs:AxisLock |
| Zoom drag | right/down zoom in, e^(px/200), Shift ×¼ speed, Alt = sweep box | gestures/mod.rs:ZoomDrag |
| Wheel | see §1.2 row 35 | gestures/mod.rs:wheel |
| Marquee | Replace / Add / Toggle; 3 px slop | gestures/mod.rs:Marquee |
| Snap | toggle XOR Shift; magnets win within reach; `SnapRule::AnchorStart` | snap.rs |
| Adaptive grid | finest division with lines ≥ 8 px apart (`DEFAULT_MIN_PX`), scaled by powers of 2 so triplet/dotted survive | grid/mod.rs:Adaptive |
| Grid setting | coarser/finer/triplet/dotted/division/label | grid/setting.rs |
| Grid regions | per-span division (sections, fills) | grid/regions.rs |
| Razor set | draw, grab, edge resize (min width), hit with 6 px edges | razor/mod.rs, hit.rs |
| Fling / pinch / page / edge scroll | fling after a throw; pinch step (40 px span); page turn keeps the play cursor in view; edge scroll 24 px margin, 900 px/s | scroll.rs |
| Zoom history | back/forward, toggle frame | zoom/history.rs |
| Contextual zoom (MeMagic port, MIT) | result depends on pointer region | zoom/contextual.rs |
| Glyphs | Arrow, Crosshair, MarqueeAdd, MarqueeToggle, EdgeLeft/Right, StretchLeft/Right, Move, MoveH, MoveV, Copy, Pencil, Curve, Brush, Eraser, NoteEraser, Hand, HandClosed, Zoom, Playhead, Audition, Velocity, Scale + 7 note handles; painted, because Blitz has no custom cursor | glyph.rs, glyph/draw.rs |
| Actions | TIMELINE_GRID (11), TIMELINE_CURSOR (4), TIMELINE_VIEW (9), TIMELINE_RAZOR (4) | actions.rs |

#### 1.4 MIDI editor (crate `editor`, hosted by `midi-editor`)

Input routing: `views/midi/view/src/expression.rs:Expression::{press, moved, release, wheel, key, key_up}` → `editor/src/paint/interaction.rs:{pointer_down, pointer_move, pointer_up, wheel, key_down}`. A press resolves `MouseMap::resolve_for(context, gesture, mods, tool)` (`interact/mouse.rs`), then `run_action`. When the action is `ActiveTool` or `None`, `legacy_pointer_down` uses the armed tool.

Contexts (`interact/mouse.rs:Context`): PianoRoll, Note, NoteEdge, ZoneSplit, CcLane, CcEvent, Keys, Ruler, RazorArea, RazorEdge, Lane, Hit, LaneGutter.
Presets: FTS (default, `MouseMap::fts`), REAPER-like (75 rows), Drums, Riffer (Ample), Lyrics. A mode picks one: Drums → Drums, Guitar → Riffer, Vocals → Lyrics, others → FTS (`interact/mode.rs:default_mouse_preset`). The status bar cycles presets (`Button::MousePreset`).

**FTS map** (REAPER-like rows plus these changes; `interact/mouse.rs:fts`):

| Context | Gesture | Mods | Action |
|---|---|---|---|
| PianoRoll | Drag | none / Shift | MarqueeSelect / MarqueeAdd |
| PianoRoll | Drag | Alt | InsertNote (place at grid length and carry it) |
| PianoRoll | Drag | Shift+Alt | InsertNoteDragToExtend (size it); Shift mid-gesture switches phases |
| PianoRoll | Drag | Ctrl+Alt | InsertNoteNoSnap |
| PianoRoll | Drag | Ctrl / Ctrl+Shift | RazorCreate / RazorAddArea |
| PianoRoll | Drag | Ctrl+Alt+Shift | RazorMoveContentsNoSnap |
| Note, NoteEdge | Drag | Ctrl / Ctrl+Shift | RazorCreate / RazorAddArea |

**Kept from REAPER-like** (selection):

| Context | Gesture | Mods | Action |
|---|---|---|---|
| PianoRoll | Click | none | DeselectAll |
| PianoRoll | Click | Alt | MovePlayhead |
| PianoRoll | DoubleClick | none / Alt | InsertNote / InsertNoteNoSnap |
| PianoRoll, Note | RightClick | none | ContextMenu |
| PianoRoll, Note | MiddleClick | none | Pan |
| PianoRoll | MiddleClick | Shift | MovePlayhead |
| Note | MiddleClick | Shift | Audition |
| Note | Click | none / Shift / Ctrl / Alt / Ctrl+Shift / Ctrl+Alt | SelectNote / AddNoteToSelection / ToggleNoteSelection / ToggleNoteMute / SelectNoteAndLater / SelectNoteAndLaterSameRow |
| Note | DoubleClick | none | EraseNote |
| Note | Drag | none / Shift / Alt / Ctrl+Alt | MoveNote / MoveNoteOneAxis / CopyNote / MoveNoteNoSnap |
| NoteEdge | Drag | none / Shift / Alt | MoveNoteEdge / StretchNotes / StretchNotePositions |
| NoteEdge | Click / DoubleClick / Shift+DoubleClick | | SelectNote / DoubleNoteLength / HalveNoteLength |
| ZoneSplit | Drag / Alt+Click / RightClick | | ActiveTool / None / ContextMenu |
| CcLane, CcEvent | Drag | none / Alt / Ctrl | EditCcEvents (freehand) / DrawCcLine (ramp, reshaped by toolbar shape after release) / ScaleCcEvents (about a pivot) |
| CcLane | Click | none | EditCcEvents |
| CcEvent | Click | none | SelectNote |
| CcLane, CcEvent | RightClick | none | EraseCcEvents (restores the default) |
| Hit (stack) | Drag / Shift+Drag / DoubleClick / Click / RightClick | | MoveHit / MoveHitBothEnds / SnapHitToGrid / SelectLane / RemoveHit |
| Lane (stack) | Click / Alt+Click / Ctrl+Click | | SelectLane / AddHit / SplitTake |
| LaneGutter | Click | | OpenMicMenu |
| Keys | Click / Alt+Click | | SelectRow / Audition |
| Ruler | Click / Alt+Click / Drag | | MovePlayhead / MovePlayheadNoSnap / TimeSelect |
| RazorArea | Drag | none / Ctrl / Alt / Shift | RazorMoveContents / …NoSnap / RazorCopyContents / RazorMoveAreaOnly |
| RazorArea | Click / Shift+Click / DoubleClick / RightClick | | RazorRemoveArea / RazorAddArea / RazorDeleteContents / ContextMenu |
| RazorEdge | Drag / Shift+Drag | | RazorResizeArea / RazorStretchContents |

**Drums preset changes:** PianoRoll plain Drag = PaintNotes, Click = InsertNote, Shift+Drag = MarqueeSelect. Note Drag = EditNoteVelocity, Shift+Drag = MoveNote. NoteEdge Drag = EditNoteVelocity.
**Riffer:** PianoRoll Click = InsertNote, Drag = InsertNoteDragToExtend. Note DoubleClick = EraseNote, Drag = MoveNoteVertically, Ctrl+Drag = velocity, Shift+Drag = MoveNote, Alt+Click = ContextMenu. NoteEdge Ctrl+Drag = no-snap edge.
**Lyrics:** Note DoubleClick = EditLyric.

**Tools** (`interact/tools.rs:Tool`, 9; plain gestures only, `claims()`):

| Tool | Key | Claims | Behaviour (interaction.rs:legacy_pointer_down / pointer_move) |
|---|---|---|---|
| Select | `s` | nothing (map as is) | |
| Pen | `p` | roll+note drags | freehand expression curve on the selected notes (write_pen) |
| Curve | `w` | roll+note drags | shaped curve, restyled by toolbar Shape (write_curve, apply_shape) |
| Eraser | none | roll+note drags | erases expression |
| NoteDraw | `d` | roll drag | fills the grid division under the pointer; drag sets length; Shift sizes |
| NoteErase | `e` | roll+note drags | deletes notes swept |
| Zoom | hold `z` (spring) | roll+note drags | up/down zooms pitch, left/right zooms time; never edits |
| Razor | none (Ctrl is the razor) | roll, note, edge drags | area over rows × time; slices notes at edges |
| Velocity | hold `v` (spring) | note+edge drags | vertical drag sets velocity (selection if the note is in it) |

Also in `legacy_pointer_down`: right-drag pans with any tool; a split handle wins; Shift-drag transposes and Alt-drag scales (they outrank the drawing tool); a click on a selected note's active zone toggles zone/whole-note targeting.
Pitch handles: 7 vertical-drag handles per note (pitch, fine pitch, left/right slope, formant, amplitude, vibrato) on a whole note or a sub-range scope (`interact/handles.rs`, `interaction.rs:handle_press`).

| Topic | Behaviour | Where |
|---|---|---|
| Snap | grid (`tools::Grid`, adaptive/triplet/dotted). Toggle with `g g` or the toolbar SnapGrid. Shift reverses for CC gestures. NoSnap actions | interact/tools.rs; ops |
| Zoom H/V | Zoom tool; wheel with `z` (Shift = rows); `f` contextual (passage), `Shift+f` (whole part); `z x/i/n/c/t/b/r`; toolbar Zoom/Fit | interaction.rs:key_down; paint/keys.rs |
| Scroll | wheel scroll (Shift sideways); middle-drag or right-drag pan; Ctrl+Shift+wheel = `edit.nudge_time` (keymap `scroll.editor`) | expression.rs:wheel; paint/scroll.rs |
| Quantize | **no quantize command or gesture in the Studio MIDI editor** (inferred: no reference in `views/midi/view` or `paint/`). Quantize UI lives in `ui/quantize_panel_view.rs` (not compiled for Studio) | |
| Note context menu | Cut ⌃X, Copy ⌃C, Paste ⌃V, Delete (Del), Select All ⌃A, Select Measure, Copy Measure, Clear Expression, Mute (hint "M"), then per mode: Vocals "Edit Lyric…"; Guitar "Articulation…", "Next String", "Legato"; MPE "Reassign Channels"; pitched "Split Here", "Merge With Next"; then Properties | interact/menu.rs:note_menu |
| Razor context menu | Delete Contents (X), Duplicate (D), Split at Edges, Retrograde (R), Retrograde Pitches (Ctrl+R), Invert Pitches (V), Double Length, Halve Length, Select Contents (S), Unselect Contents, Clear This Lane, Full-Lane Area (F), Drop Areas (Esc) | interact/menu.rs:razor_menu |
| Drum stacked view | press near a hit picks it up (slip/stretch); press elsewhere selects the lane; gutter chip opens the mic menu; middle-drag pans; armed razor/Ctrl+click cuts (SplitTake) | paint/stack/interact.rs:press/moved/release |
| Multitool | zones over the selection, each a transform; shape and steepness change mid-gesture | interact/multitool.rs (UI only in `ui/multitool_ui.rs`, not compiled for Studio) |
| Audition | Keys Alt+click, Note Shift+middle | interaction.rs:audition → `AUDITION` sink, **never installed** (§6) |

---

### 2. Keyboard shortcut sources

| # | Source | Scope | Format | File |
|---|---|---|---|---|
| K1 | Built-in arrangement keymap (used only if no profile is installed) | arrangement/mixer windows | JSON in Rust | kit/daw-view-kit/src/keys.rs:BUILTIN |
| K2 | FTS input profile, embedded (Studio's real arrangement keys) | arrangement (REAPER action ids) | 22 `.styx` files, 1,335 lines | crates/studio-engine/adapters/reaper/adapters/reaper-input/config/config/fasttrackstudio/*.styx, compiled in by features/keybinds/src/embedded.rs |
| K3 | `FTS_INPUT_PROFILE` env dir (`profile.styx`) | overrides K2 | styx | kit/panels/src/key_profile.rs |
| K4 | REAPER/FTS id → window Action table | arrangement | Rust match | kit/daw-view-kit/src/keys.rs:action_of, shared(); crates/studio-core/proto/daw-view/src/zoom.rs:Command::of |
| K5 | Hardcoded widget keys | arrangement | Rust | views/arrangement/view/src/widget.rs:acted (Ctrl+Shift+K item words, Ctrl+Shift+J chords lane, Esc cancels a sequence), typed (rename field), released (`z` tool release) |
| K6 | Editor keymap: `keybinds` defaults, `editor` surface | MIDI editor sequences | JSON | features/keybinds/defaults/keymap.styx (`keymap.editor`, `scroll.editor`), installed by kit/panels/src/hooks.rs → editor/src/paint/keymap.rs |
| K7 | User keymap file | overrides K6 | | features/keybinds/src/defaults.rs:default_user_config_path |
| K8 | Hardcoded editor keys | MIDI editor | Rust match | editor/src/paint/interaction.rs:key_down, razor_mode_key; views/midi/view/src/expression.rs:key/key_up/spring_tool |
| K9 | Hardcoded drum-stack keys | stacked drum view | Rust | editor/src/paint/stack/interact.rs:key |
| K10 | Action declarations with shortcut hints (display only) | editor | `#[architect::actions]` | editor/src/interact/actions.rs (67 actions: GRID, CURSOR, CHORD, RAZOR, VELOCITY, VIEW, TAKES) |
| K11 | TIMELINE_* shared action ids | both | macro | kit/timeline/src/actions.rs |
| K12 | Mouse maps (not keys, but bindings) | both | Rust tables | kit/daw-view-kit/src/mousemap.rs; editor/src/interact/mouse.rs |
| K13 | daw-ui keymap profiles (profile picker) | legacy | | kit/daw-ui/src/keymaps.rs (installed in kit/panels/src/hooks.rs) |
| K14 | Mouse-profile config in the FTS profile | REAPER | styx | fasttrackstudio/mouse-profile.styx (395 lines; REAPER's, not read by these crates (inferred)) |

**K1 built-in arrangement defaults** (each key → id → window action):

| Key | Action |
|---|---|
| Space | 40044 PlayStop |
| Shift+Space | 40073 PlayPause |
| Enter, 0 | 40042 GoToStart |
| s | 40757 SplitAtCursor |
| d, Delete, Backspace | 40006/40697 DeleteSelectedItems (razor areas first, then ruler marks, then items) |
| Shift+d | FTS_TOGGLE_DOCKS |
| e | FTS_EXPRESSION_EDITOR_OPEN (ToggleEditor) |
| b | FTS_BROWSER |
| [ / ] | FTS_STEP_PREV / NEXT (BarStep) |
| Shift+{ / Shift+} / Shift+\| | POI prev / next / toggle |
| q / Shift+q / Alt+q / Alt+Shift+q | QuantizeDrums / QuantizePanel / RevertDrums / LevelDrums |
| Alt+l | ShowLanes |
| t / Shift+t / Ctrl+t / Ctrl+Shift+t | CompCycle +1 / −1 / CompBest / CompKeep |
| Escape | 40020 ClearSelection |
| Ctrl+a | 40035 SelectAllItems |
| ArrowLeft, h / ArrowRight, l | CursorBar −1 / +1 |
| Ctrl+h / Ctrl+l | CursorBeat −1 / +1 (to the next grid line) |
| ArrowUp / ArrowDown | FTS_TAKE_UPRANK / DOWNRANK |
| j / k | 40285/40286 TrackStep +1/−1 |
| Shift+j / Shift+k | TrackStep extend |
| , / . | 40172/40173 Marker −1/+1 |
| r | 1013 ToggleRecord |

action_of also maps (bound only in K2): 40057/40698 Copy, 40058/42398 Paste, 1157 ToggleSnap, 40078 ToggleMixer, 40026 Save, 40029/40030 Undo/Redo, FTS_TOGGLE_FX, FTS_FX_FULL, FTS_COMP_TAKE_n, FTS_TAKE_*RANK_MOUSE, FTS_GAIN_STAGE(_CLEAR), _FTS_SESSION_MODE_* (10 modes), FTS_SCENE_OVERVIEW(_TOP), FTS_VISIBILITY_MANAGER_*. Zoom ids: 40295 Project, 40848 Back, 40762 Forward, 1012/1011 time in/out, 40111/40112 rows in/out, _SWS_TOGZOOMTTMIN, _SWS_VZOOMFITMIN, _SWS_ZOOMSITMIN, _SWS_TOGZOOMIMIN, _SWS_ITEMZOOMMIN. An unknown id → `Action::Unbound(id)` (logged). A sequence's first key (`z`) shows the which-key popup (daw-view-kit which_key.rs). The window Action enum has 48 variants (`crates/studio-core/proto/daw-view/src/window_queue.rs`).

**K6 editor defaults** (`keymap.editor`):

| Keys | Action |
|---|---|
| z x/i/n/c/t/b/r | VIEW_MEMAGIC / FIT_ITEM / FIT_NOTES / CENTER / TOP / BOTTOM / RESET |
| a r, a Ctrl+r, a v, a x, a d, a s, a u, a f, a p, a c, a q, a 2, a h | RAZOR_REVERSE, REVERSE_PITCHES, INVERT, DELETE_CONTENTS, DUPLICATE, SELECT_CONTENTS, UNSELECT_CONTENTS, FULL_LANE, SPLIT, CLEAR_LANE, CLEAR, DOUBLE, HALVE |
| v u/d/s/a/c/e/r/f/p | VELOCITY_RAMP_UP/DOWN/SMOOTH, ACCENT, COMPRESS, EXPAND, HUMANISE, FLATTEN, PANEL |
| c 1–7 | CHORD_DEGREE_1–7 |
| c t/g, c s/a, c d/f, c i/u, c o/l | CHORD tonic up/down, mode next/prev, depth next/prev, inversion next/prev, octave up/down |
| g q/w/e/r/f and g 1–5 | GRID measure/half/quarter/eighth/sixteenth |
| g g, g d, g t, g a | GRID_TOGGLE, DOTTED, TRIPLET, ADAPTIVE |
| t a | TAKES_ALIGN |
| h / l | CURSOR left/right measure |
| Ctrl+h / Ctrl+l | CURSOR left/right grid |
| Ctrl+Shift+h / l | CURSOR left/right select |
| Shift+h / Shift+l | CURSOR notes shorten / lengthen |
| j / k | CURSOR track next / prev |
| scroll: ScrollY/X, Shift+Scroll, Ctrl+Shift+Scroll | vscroll, hscroll, hscroll, edit.nudge_time |

**K8 hardcoded editor keys** (`interaction.rs:key_down`, after the keymap):

| Key | Action |
|---|---|
| Esc | drop razor areas → leave Razor tool (resets sticky modes) → clear selection; also cancels a half-typed sequence or closes the menu |
| Ctrl+z / Ctrl+Shift+z, Ctrl+y | undo / redo |
| Ctrl+a | select all notes |
| f / Shift+f | contextual zoom: passage / whole part, anchored at the playhead or mid-view |
| Ctrl+x/c/v | Cut/Copy/Paste through `run_command` |
| Shift+2 | timing mode toggle |
| m (held) | MIDI reference to front (if a reference exists); release clears |
| i | sibilant editing (blob modes); in Razor mode: insert toggle |
| r (held, non-MPE) / Shift+r | references to front; in MPE `r` = AssignChannels |
| s / w / d / e / p | tool Select / Curve / NoteDraw / NoteErase / Pen |
| 1 / 2 / t | grid coarser / finer / triplet |
| q | add a zone split on the first selected note at mid-view |
| b | split the first selected note at mid-view |
| ←/→ (razor) | nudge by grid step (Ctrl: bar); Shift resizes |
| ↑/↓ (razor) | nudge a row; Shift resizes rows |
| Delete/Backspace | razor contents if any, else the selected notes |
| Razor mode (tool=Razor with areas): r, Ctrl+r, v, x, d, s, u, f, i, h, l | reverse, reverse pitches, invert, delete, duplicate, select, unselect, full lane, insert toggle, horizontal axis lock, vertical axis lock |
| Drums mode `f` | flam the selection (expression.rs:key) |
| Spring tools | hold `z` → Zoom, hold `v` → Velocity; tapped, they stay prefixes (expression.rs:spring_tool) |

**K9 stacked drum view:** `z` zoom tool (held), Esc cancel, `+`/`=` zoom in ×1.4, `-`/`_` out, `]`/`[` page bars, `\` frame bars, ←/→ nudge the selected hit by a division (Shift: 1 ms), Delete/Backspace removes it.

---

### 3. What each crate draws

| Crate | Elements |
|---|---|
| arrangement-view | Ruler: SONG/SECTIONS/MARKS/CHORDS/TEMPO lanes, bar numbers, grid lines (per frame, adaptive), POIs, a selected track's own marks strip. Lanes: items (waveform, fine detail and sample dots when zoomed in, MIDI preview, title, take-coloured outline, fade shading and handles, item volume dial, take volume curve, stretch tint/strip, cuts, gaps), folder items (kit pieces in role colours, stereo sides), fixed-lane stacks (comp lane, take lanes, comp strip, rank star/marks, swipe stretch), record preview on shut folders, drum hit flags/feet and hit marquee, selection, razor, marquee, slip and drag ghosts with snapback, play/edit cursors, time selection, automation lanes (headers, mode letters, curves, points, automation items with pool mark, leveler lanes), tempo flags, popups, refusal notices on rows, other peers' pointers (ghosts), painted pointer glyph. Track panel live pass: hovered/pressed controls, meters, record arms. DOM chrome: toolbar, which-key popup, scrollbars. |
| daw-view-kit | Track panel rows (tcp.rs, row.rs): name, M/S/R, phase, volume/pan knobs, FX, routing, folder mark, lane ◀ name ▶ +, automation button, track icon; mixer strips (strip.rs); toolbar; popup; which-key; quantize panel; take rating; bar step; perf meter / fps; dock and window chrome; skin/theme export (`skin/export.rs`, 1,616 lines); theme tokens; frames themes (`themes/*.frame`). |
| timeline | Pointer glyphs only (`glyph/draw.rs`, feature `paint`). |
| daw-ui | REAPER-shaped native panels: TCP, mixer, arrangement view (legacy), FX chain tree, FX parameter browser, media browser, toolbars; vector art for REAPER theme controls (`art/*`, generated 11k lines); theme import/export. |
| audio-controls | Knob, h/v slider, mixer, block view, de-esser graph, trace; theming presets (minimal, SSL, vintage), MCP/TCP/envcp theming. |
| editor + midi-editor | Piano roll grid, key gutter (piano, drum names, strings), ruler, notes (pitch rows; diamonds in drum mode; frets/tab; lyrics), pitch blobs and expression curves (pitch/pressure/timbre dimensions plus overlays), 7 note handles, zone splits, CC/velocity strip, razor areas, marquee, selection, live curve/CC-line preview, playhead, time selection, MIDI references, toolbar and status bar (`paint/chrome.rs` Buttons: Mode, Tool, Dimension, Overlay, Spread, Channel±, BendRange, Shape, Stacked, Undo, Redo, Zoom, Fit, SnapGrid, GridCoarser/Label/Finer/Adaptive, Triplet, Key, StripLane, Strip, MousePreset, Selection), context menu, stacked drum view (role-lane waveforms, hit markers, trigger overlay, fills, density, gutter mic chip and menu), pointer glyph. Theme tokens `editor.*` (expression.rs:theme_tokens, look_fields: 32 colours). |

---

### 4. Tests

| Crate | File | `#[test]` | Notes |
|---|---|---|---|
| arrangement-view | src/widget/tests.rs | 6 | **5 `#[ignore]`**: "needs the engine's lane rules (TRACK_SHOW_LANES, TRACK_LANE_STEP) in daw-view" |
| | src/arrangement/tests.rs | 9 | rebuild-equals-fresh-build suite; 1 ignored timing test |
| | src/tempo_edit.rs | 6 | tempo lane gestures |
| | src/arrange_edit.rs | 4 | cursor/selection snapping, gesture splitting |
| | src/comp_predict.rs | 2 | |
| | src/arrangement/remix.rs | 2 | |
| | src/theme.rs | 2 | theme names vs spec |
| | tests/actions_everywhere.rs | 1 | no control bypasses the Action List |
| studio-arrangement | tests/parity.rs | 1 | pixel parity: in-app `paint_scene` vs layer-protocol pane, CPU raster, diff written to `target/parity/arrangement` |
| | tests/frames.rs, touch.rs, buttons.rs | 1, 1, 2 | |
| timeline | 17 files | 77 | input.rs 10, grid/mod.rs 9, razor 8, snap 7, time 6, gestures 6, rows/camera/grid lines 4 each, others 1–3 |
| daw-view-kit | 11 files | 28 | replan/tests.rs 6, frames/tests.rs 5, skin/uses.rs 4, theme_tokens 3, … tests/it/actions_everywhere.rs 1 |
| daw-ui, audio-controls, editor, midi-editor | | **0** | `editor`'s ARCHITECTURE.md reports 1,041 passing tests (2026-09-08, 57 binaries); none came across in the monorepo import (none in commit d7de09470) (inferred: dropped at import) |

Names of the 32 + 5 tests: listed by `grep -A1 '#\[test'`. Examples: `a_click_off_the_grid_only_moves_the_cursor`, `a_drag_selects_between_snapped_ends`, `a_change_dragged_across_moves_and_up_goes_faster`, `a_rebuild_after_a_hit_move_draws_what_a_fresh_build_does`, `a_swipe_draws_its_stretch_on_the_comp_lane`, `the_pane_shows_the_pixels_studio_s_window_paints`, `a_finger_swiped_across_the_track_panel_expands_it`.

Golden and fixture files (`ls -l` sizes):

| File | Bytes | Used by |
|---|---|---|
| crates/studio-engine/adapters/dynamic-template/fixtures/golden/template.rpp | 763k | extension tests (parity, frames, touch): "the golden template" |
| kit/daw-view-kit/src/test_song.rs (synthetic Unbreakable, ~160 tracks) | code | arrangement/replan tests |
| kit/daw-view-kit/themes/fts-dark.frame | 190,655 | theme |
| kit/daw-view-kit/themes/console/*.frame (7 files) | 1,385–71,459 | theme |
| kit/daw-ui/src/art/art.bin | 4,054,764 | art data (in git; over 1 MB) |
| kit/daw-ui/reference/tcp-ref.png, mcp-zoom.png | 85,128 / 17,735 | reference images (`tests/compare.sh`, `bands.py`) |
| editor fixtures/flam-recall-baseline.csv | 406 | corpus baseline |
| editor fixtures/annotation-format-sample.txt | 1,026 | ENST parser |
| editor tests/fixtures/*.gp3/gp4/gp5 (6) | 1,292–25,645 | Guitar Pro import (no test reads them now) |
| DejaVuSans.ttf ×3 (daw-view-kit, editor assets, editor ui-assets) | 759,676 each | fonts |
| editor spec/research/161-guitar-roll/*.png (7) | 170–254k | research screenshots |

No snapshot (`.snap`) or golden PNG files exist for these crates; parity.rs compares two live renders.

Spec traceability: `editor/spec/*.md` define 51 requirement ids `r[…]`. The code carries `r[impl …]` markers (e.g. drums.manual.add-remove ×10, drums.manual.slip ×9, drums.mouse.contexts ×7, flow.drums.comping.folder-items ×5). These are a ready-made parity checklist for drum mode.

---

### 5. Drawing vs behaviour vs wiring

Classes: **(a)** drawing, rendering, styling, layout, rsx. **(b)** gesture, editing behaviour, state logic (b2 = audio-analysis algorithms). **(c)** wiring to engine, session or host. **(x)** demos, examples, tools, importers.

#### 5.1 arrangement-view (21,066 code lines in src, tests excluded)

Big files were split by function (each fn's code lines; struct definitions go to the fn above them): widget.rs 5,428 → a 1,098 / b 2,924 (incl. 193 unattributed) / c 1,406. arrangement.rs 3,615 → a 2,798 / b 817 (hit, geometry, folding model). automation_draw.rs 978 → a 750 / b 228 (hit tests). panel.rs 841 → a 290 (rsx hook, take_rect, measure) / b 536 (camera, zoom, wheel, frame tick) / c 15.
In widget.rs, comp/rank/quantize/level/gain-stage/visibility functions (they compute a scope and run engine actions) are counted as **c**.

| Class | Lines | % | Files |
|---|---|---|---|
| a | 10,244 | 48.6% | arrangement.rs (2,798), arrangement/record.rs 1,755 (incremental scene recording), widget.rs draw/paint_* (1,098), automation_draw.rs (750), tcp_live.rs 734, folder_item/{mod 193, fold 298, draw 139, preview 82, cache 53}, ruler/{bars 347, lanes 181, tempo 140, mod 101, chords 94}, panel.rs (290), cursor.rs 226, ghost_paint.rs 211, marks_strip.rs 174, notice.rs 130, arrangement/remix.rs 122, theme.rs 120, lane_stack.rs 84, poi_paint.rs 51, take_window.rs 41, theme_tokens.rs 32 |
| b | 8,976 | 42.6% | widget.rs gestures/keys (2,924), arrange_edit.rs 2,372, arrangement.rs (817), automation_edit.rs 710, panel.rs (536), tempo_edit.rs 337, automation_draw.rs (228), automation_menu.rs 215, swipe.rs 210, arrange_camera.rs 158, rename.rs 133, comp_predict.rs 129, hit.rs 113, ruler/hit.rs 94 |
| c | 1,846 | 8.8% | widget.rs (1,406: constructors/with_*, resync/adopt/replan, commit, HITS_/COMP_/quantize action runners, frame recording), arrangement_host.rs 201, folder_item/load.rs 195, lib.rs 29, panel.rs (15) |

#### 5.2 editor / expression-editor (36,546 code lines in src; examples 1,712 more)

Classified by file (path rules; overrides named):

| Class | Lines | % of src | Live in Studio | Not compiled for Studio |
|---|---|---|---|---|
| a | 11,970 | 32.8% | 4,242 | 7,728 |
| b | 14,563 | 39.8% | 14,251 | 312 |
| b2 | 1,983 | 5.4% | 1,983 | 0 |
| c | 5,540 | 15.2% | 2,323 | 3,217 |
| x | 2,490 | 6.8% | 802 | 1,688 |
| **total** | 36,546 | | **23,601** | **12,945** |

Of the live 23,601 lines: a 18.0%, b 60.4%, b2 8.4%, c 9.8%, x 3.4%. "Live" = modules compiled with the features Studio enables (`audio, audio-daw, daw, paint` → also `ops, pitch`; set by views/midi/view, tools/daw-view-tools, kit/panels).

| Class | Files (code lines) |
|---|---|
| a, live | paint/paint.rs 962, paint/canvas.rs 909, paint/chrome.rs 614, paint/stack/paint.rs 522, paint/stack/geometry.rs 470, paint/guitar.rs 228, paint/theme.rs 174, paint/text.rs 118, paint/mod.rs 76, paint/stack/mod.rs 73, paint/stack/waveform.rs 68, paint/num.rs 28 |
| a, dead | ui/* (32 files, e.g. ui/stack/view.rs 758, ui/roll.rs 710, ui/toolbar.rs 706, ui/inspector.rs 537, ui/stack/markup.rs 406, ui/drawer.rs 396, ui/quantize_panel_view.rs 395, ui/multitool_ui.rs 348, ui/velocity_panel.rs 335), standalone/workstation.rs 759 + workstation/mixer.rs 71, harmony/chords/panel.rs 247 |
| b, live | paint/interaction.rs 2,186, model/edit.rs 1,039, interact/actions.rs 822, paint/stack/interact.rs 767, model/rows.rs 574, model/tracks.rs 562, model/doc.rs 545, interact/mouse.rs 438, editor/navigation.rs 381, interact/multitool.rs 342, interact/camera.rs 323, ops/quantize_panel.rs 322, interact/tools.rs 279, editor/instruments.rs 257, paint/keys.rs 240, interact/razor.rs 234, pitch/draft.rs 229, ops/note_shape.rs 226, editor/mod.rs 213, editor/commands.rs 201, editor/gestures.rs 201, ops/quantize.rs 184, pitch/modulation.rs 177, editor/workspace.rs 167, pitch/tuning.rs 163, harmony/mod.rs 159, interact/handles.rs 158, interact/menu.rs 153, ops/velocity/curve.rs 151, interact/cursor.rs 151, editor/razor_ops.rs 144, interact/mode.rs 143, ops/arp/mod.rs 142, model/cc.rs 141, pitch/blob.rs 128, model/timing.rs 118, kit/fills/flam (drums 342), ops misc, paint/scroll.rs 79, paint/cursor.rs 63, paint/stack/zoom.rs 40, … |
| b, dead | ui/drag.rs 211, ui/workflow.rs 95 (+ tiny) |
| b2, live | audio/dynamics.rs 305, audio/mod.rs 213, audio/quantize.rs 177, audio/onsets.rs 176, audio/align_hits.rs 142, audio/gate.rs 140, audio/lanes.rs 137, audio/detect.rs 131, audio/align.rs 119, audio/analyze.rs 100, others ≤ 89 |
| c, live | audio/session.rs 278, daw/fixture.rs 262, daw/state.rs 250, daw/midi_tools_sink.rs 206, daw/mod.rs 192, audio/apply_quantize.rs 186, audio/panel_bridge.rs 123, audio/retime.rs 120, daw/session.rs 104, audio/slip.rs 101, ops/*/session.rs (arp 100, velocity 80), ops/sink.rs 90, audio/write_dynamics.rs 88, audio/stretch.rs 74, audio/daw_bound.rs 26, daw/shapes.rs 22, paint/keymap.rs 21 |
| c, dead | standalone/{mod 560, practice 243, cli 195, library 115, probe 103, app 81, window_size 72}, host/* (11 files, 1,454), ui/host.rs 126, ui/velocity_sink.rs 147, harmony/chords/{daw 89, sink 28} |
| x, live | paint/demo.rs 802 (demo documents the MIDI editor opens with nothing selected) |
| x, dead | bin/expression-editor-corpus.rs 293, corpus/* 825, demo/* 319, guitarpro/* 251; examples/* 1,712 |

Within "b, live", much is compiled but never reached from Studio's MIDI editor (MPE channels, pitch blobs/Melodyne handles, guitar, lyrics, chord gun, arp, multitool) (inferred: nothing in views/midi/view drives them beyond the mode/tool buttons). A size estimate for a drum-and-piano-roll-only rewrite should discount them.

midi-editor (2,492 code lines): expression.rs 1,836 raw lines, about half themed painting (`themed_*`, `look_*`, palettes) and half input routing and take read/write. editor_view.rs is a Blitz widget with event translation, item following and an empty state (inferred split; not counted per function).

---

### 6. Dead or unreachable code (with evidence)

| Item | Evidence |
|---|---|
| editor features `ui`, `standalone`, `host`, `ui-host`, `webview`, `corpus`, `demo`, `guitarpro`, `chords`, `render` (12,945 code lines + 1,712 examples) | Only the crate's own `[dev-dependencies] editor = { path = ".", features = [...] }` enables them. Workspace consumers ask for `audio, audio-daw, daw, paint` (views/midi/view, tools/daw-view-tools) or `paint` (kit/panels). The crate has 0 tests, so only `--examples` and the `drum-corpus` bin build them. |
| editor `mouse::set_host_overlay` (reaper-mouse.ini overlay) | No caller in the tree (grep). The REAPER host it served is gone. |
| editor `paint::interaction::set_audition_sink` | No caller: Audition gestures (Keys Alt+click, Note Shift+middle) do nothing in Studio (inferred). |
| 21 editor mouse actions bound by no preset: SelectAllInMeasure, MarqueeToggle, SelectTouched, ToggleSelectTouched, InsertNoteDragToExtendNoSnap, InsertNoteDragToMove, InsertNoteDragToEditVelocity, PaintRowOfNotes, MoveNoteHorizontally, MoveNoteIgnoringSelection, CopyNoteNoSnap, EraseNotes, SetNoteChannelHigher/Lower, ScaleExpression, TransposeSnapped, CycleArticulation, CycleString, RazorMoveVertically/Horizontally, RazorClearAll | Each variant's name was searched for in `interact/mouse.rs` bindings: no row. With no host overlay they are unreachable by mouse. ScaleExpression, TransposeSnapped, CycleArticulation and CycleString also map to `None` in `interaction.rs:run_action` (no behaviour at all). |
| Arrangement `mousemap::Action::FadeOut` | No table row produces it (the fade handle row is `FadeIn`; the zone picks in or out). Handled only in `tool.rs` glyph choice. |
| Arrangement `Action::FadeShape` (Ctrl+drag fade) | Starts the same `FadeDrag` as FadeIn. `moved()` changes only `fade_in`/`fade_out` lengths, and release writes the existing shape: **the shape never changes** (functional gap, not dead). |
| editor `ui/theme_audit.rs` | 0 code lines (comments only). |
| daw-ui `layouts::daw_panels` (DawApplication, FxBrowserDockPanel) → `FxParameterBrowser` → `hooks::fx_browser` | 0 users outside daw-ui (grep); internal chain only. |
| daw-ui `components::media_browser`, `TrackPanel`, `ProfilePicker` | 0 users outside daw-ui. media_browser is used only by `main_window`. |
| daw-ui `ArrangementView`, `MixerPanel` | Used only by `crates/studio-engine/engine/engine-host` (`mixer_view`, `session_view`, behind feature `session`, which is a default) and daw-reaper-dioxus-ext test panels. Not Studio's arrangement (that is arrangement-view). Legacy (inferred). |
| editor key `m`: the menu hints "Mute (M)" | `key_down` binds `m` to "reference to front", not mute. The hint is stale (no mute key exists). |
| 6 ignored arrangement tests | 5 need engine lane rules in daw-view; 1 is a timing probe that asserts nothing. |
| Editor tests | 0 in tree, against 1,041 documented in ARCHITECTURE.md: regression coverage lost at import (inferred). |

Docs read: `views/midi/expression-editor/{ARCHITECTURE,README}.md`, `docs/MONOREPO-MIGRATION.md` §rename (`expression-editor` package `editor` clashes with the editor repo; a rename is pending), `docs/imported/daw-view-kit/docs/extraction-plan.md` (not needed in detail). `docs/imported/arrangement-view` and `docs/imported/midi-editor` hold only workspace Cargo.toml copies. `crates/studio-connect/docs/ui/*` covers Blitz workflow, not these gestures.

## Appendix B: Mixer, panels, kit, chart and lyrics, features, theme, tools


Worktree: `/Volumes/dev-drive/wt/studio-parity-6985ad98f` (commit 6985ad98f), read only.
Paths below are relative to `crates/studio-connect/` unless they say otherwise.

**How lines were counted.** `code` means non-blank, non-comment, non-test lines, from
`/Volumes/dev-drive/wt/rust-best-practices-parity-screens/proposals/studio/count.py`
(the same numbers as `crates.tsv` in this folder). `tests` is the number of `#[test]` and
`#[tokio::test]` attributes. "Users" comes from grepping every `Cargo.toml` in the worktree for
`<name>.workspace`, `<name> = { workspace` and `dep:<name>`. The root
`[workspace.dependencies]` entry is not counted as a user.

**Ownership key.** **AS** = belongs with the app-shell move (the window, the dock, accounts,
organisations, setlists, a song's files). **S** = Studio's own. **mixed** = both.

### 0. Summary table

| Crate (path) | Package | code | test lines | tests | Users (Cargo) | Owner | Dead? |
|---|---|---:|---:|---:|---|---|---|
| views/mixer/view | mixer-view | 23,884 | 1,555 | 55 | apps/studio, studio-panels, studio-mixer, daw-view-tools, engine-host | S | `balance.rs` dead |
| views/mixer/extension | studio-mixer | 797 | 753 | 6 | apps/studio | S | – |
| kit/panels | studio-panels | 9,063 | 98 | 5 | apps/studio, engine-host, link, navigator, lyrics ext, arrangement ext, mixer ext, daw-view-tools | mixed (~4.6k AS) | – |
| kit/studio-ui | studio-ui | 3,521 | 71 | 3 | studio-panels, engine-host | mixed | much of it (see §4) |
| kit/transport-ui | transport-ui | 885 | 0 | 0 | studio-ui | S | – |
| kit/dock | dock | 6,950 | 538 | 19 | engine-host (optional), studio-shell, studio-ui | AS | not used by apps/studio directly |
| kit/studio-shell | studio-shell | 3,068 | 1,504 | 46 | apps/studio, engine-host, studio-panels, library | AS | – |
| kit/midi-ui | midi-ui | 41 | 0 | 0 | keys-ui, synth-ui, drums-ui | S (rig) | – |
| views/navigator | studio-navigator | 283 | 0 | 0 | apps/studio | AS (setlist nav) | – |
| views/link | studio-view-link | 572 | 0 | 0 | apps/studio + 4 view extensions | S (engine attach) | – |
| views/lyrics/extension | studio-lyrics | 66 | 0 | 0 | apps/studio | S | – |
| views/lyrics/lyrics-ui | lyrics-ui | 846 | 108 | 4 | studio-ui | S | – |
| views/chart/editor-keyflow | editor-keyflow (also `keyflow-editor-lang`) | 1,156 | 782 | 44 | keyflow-ui, studio-ui (`chart-editor`) | S | – |
| views/chart/extension | keyflow-extension | 3,825 | 653 | 33 | apps/studio | S | – |
| views/chart/keyflow-ui | keyflow-ui | 5,080 | 928 | 23 | keyflow-extension | S | – |
| features/library | library | 7,174 | 710 | 19 | **none** | AS | **dead: no dependents** |
| features/patch-list | patch-list | 838 | 0 | 0 | studio-panels (`native`) | S (inferred) | – |
| features/studio-views | studio-views | 386 | 358 | 14 | **only itself** (dev-dep) | AS (toolbars) | **dead: not linked by apps/studio** |
| features/keybinds | keybinds | 2,294 | 20 | 2 | studio-panels, reaper-input | S (shared) | – |
| theme/daw-theme | daw-theme | 2,003 | 570 | 29 | apps/studio, daw-view-kit, daw-view-tools | S | – |
| theme/themer | themer | 2,199 | 0 | 0 | **none** | S (REAPER) | **dead in the app: CLI only** |
| tools/daw-view-tools | daw-view-tools | 4,946 | 190 | 8 | none (bins) | S (tool) | some bins are legacy (inferred) |
| client/engine-client | engine-client | 49 | 0 | 0 | studio-panels, link, navigator, lyrics/arrangement/mixer ext, apps/studio | S (setlist re-export is AS) | – |

### 1. mixer-view (`views/mixer/view`)

A view only: it draws the mixer strips, the Tone racks, the FX view, the close-ups, the
plugin faces, the macros and the rails over daw-view-kit's base, and hands the window its
views with `mixer_host::install`. The Cargo description says it is "Moving to
FastTrackStudios/mixer-view".

#### Public surface

| Item | File | What it is |
|---|---|---|
| `DawPanels`, `Mixer`, `WebDawPanels`, `WebMixer` (components) | mixer_panel.rs | Docked or alone mixer, desktop and web |
| `HostedMixer` (`new`, `key`, `simulate`, `hold_simulation`, `painted_levels`, `wheel`) | mixer_panel.rs | What extensions and tools host |
| `MixerWidget` (Blitz `Widget`, `paint_scene`, `event`) | mixer_panel.rs | Hit testing, gestures and painting |
| `mcp::Mixer` (`build`, `lay_out`, `record`, `replay`, `strip_at`, `visible`), `control_at` | mcp.rs | The strips as a recorded scene |
| `FxPanel { lanes }`, `DeviceRow`, `shot` | fx_view.rs | The FX view (device row) |
| `CloseupLayer`, `Closeup`, `Closeups`, `CloseupHandle`, `RackWidget` | closeup.rs | Any rack panel full screen |
| `RoutingCloseup` | routing.rs | Sends, receives and hardware outputs |
| fx_chain close-up components, plus `add_edits`, `remove_edits`, `move_edits`, `bypass_edits` | fx_chain.rs | The FX chain and its generic parameter panel |
| `SignalBlockCloseup`, `signal::view::Inserts`, `SignalSource` | signal/* | Signal CLAP blocks shown as inserts |
| `tone::{Tone, Store, Shared, Grip, Which, Rack, Panel, draw, record, drag, wheel, reset, dot_click, toggle, grip_at}` | tone.rs | The Tone rack model, painter and gestures |
| `mixer_actions::{MIXER_VIEW, FX_VIEW, SESSION_CLOSEUP}`, `MixerView`, `FxView` | mixer_actions.rs | View actions |
| `rails::{Action, draw, profile, mixer_right, main_toolbar}` | rails.rs | Side and top toolbars |
| `theme::USES` | theme.rs | Theme tokens the mixer declares (apps/studio themes.rs) |
| `app::install` | app.rs | The app's modes, scenes and phase for the mixer |

#### User gestures (file:function)

| Gesture | Where | Notes |
|---|---|---|
| Fader drag (volume) | mixer_panel.rs `pressed` → `moved` (`Hold::Turn`) → `released` | daw-view-kit `controls::drag` maps the drag through the fader taper (`gain_norm`/`fader_db`). A mouse grabs the whole column with travel = 0.4 × strip height. A finger must start on the cap (`on_cap`) and then moves 1:1 (`strip.travel()`). |
| Pan drag | same path, `Control::Pan` | Linear, worth 2× the fraction; clamped to -1..1 |
| Fine drag on strip faders | **not implemented** | `gesture::FINE = 0.25` is defined in daw-view-kit but unused. `moved` never reads modifiers. |
| Fine drag in the FX view | fx_view.rs `turn_strip` | Shift gives 1/10 travel ("a pixel is 1/200 of travel") |
| Fine drag on rack grips and faces | tone.rs `drag`/`wheel` via plugin-ui `eq_graph_interaction::fine_scale` | Shift is fine everywhere in the rack |
| Double-click to reset | mixer_panel.rs `rack_pressed_at` (same grip within `gesture::DOUBLE`) → tone.rs `reset`; closeup.rs `RackWidget` (line ~648) | Rack grips only. **Strip faders and pan have no double-click reset.** |
| Live preview, then commit | `flush_drag` sends `Edit`s once a frame; `commit_turn` runs `TRACK_SET {volume_db \| pan}` on release; `touch` sends `Edit::Touch` held/let go for Touch/Latch automation | A lost release is committed by `let_go`. A mouse release outside the panel ends the hold (`took`). |
| Mute / Solo / Rec-arm / Monitor | daw-view-kit controls.rs `click` | `TRACK_SET {mute\|solo\|monitor}`, `TRACK_ARM`. Monitor cycles off → on → auto and is only drawn when the track is armed. |
| Click on name, or on strip ground | `controls::select`; mixer_panel.rs `released` (`Hold::Press{spot:None}`) | Shift or Cmd adds to the selection |
| Rename by double-clicking the name | **not in the mixer** | The comment in controls.rs `click` says so. The mixer only reflects `Edit::Rename` and engine `Renamed` events (`predict`, `heard`). |
| Track colour | **no editor in the mixer** | Reflects `ColorChanged` only |
| Clip latch | `released`: `Control::Clip` clears the latch (`clips.clear`), otherwise the press acts as the fader under it | |
| Folder fold | `released`: `Control::Folder` runs `SESSION_FOLD {open}` and `folds::toggle` | |
| Routing widget / FX button | controls.rs `click` → `SESSION_CLOSEUP {routing\|chain}` | |
| Strips scroll | Finger drag past `touch::SLOP` → `Hold::Pan` with a fling; `HostedMixer::wheel` (either axis); overview band press/drag (`overview_to`); `commit_scroll` | The Locked option (`options::LOCKING`) turns fader drags into scrolls |
| Rail buttons | mixer_panel.rs `rail_act` (acts on release over itself) | Scene, Phase (`SESSION_PHASE` plus fold focus), FocusSelected, TakeFocusWidth, Audience (engineer/player), each through `MIXER_VIEW` |
| Rack grips | tone.rs `grip_at`, `drag`, `wheel`, `dot_click`, `toggle`, `reset`; `Grip::{Band, Threshold, Ratio, Attack, Release, Hold, Range, Drive, Bias, Tilt, Depth, Sharpness, Edge, Time, Feedback, Decay, Predelay, Mix, Choose, Preset, Knob, Family, Bypass, Phase, Zoom…}` | Wheel over the presets walks them. The EQ band wheel changes Q or slope; Cmd = gain, Alt = dyn range. Dot click: Alt = bypass, Alt+Cmd = cycle shape, Alt+Shift = cycle slope. The header click bypasses; the phase bar folds (`MIXER_VIEW {rack_fold}`); Zoom opens `SESSION_CLOSEUP`. Release commits `FX_SET` and `FX_ENABLE` (`tone::Shared::commit`). |
| Rack scroll | `Hold::RackScroll` → `MIXER_VIEW {rack_scroll}` | |
| Signal make-up drag | `Hold::SignalMakeup`; on release `SIGNAL_SET` Makeup | Previewed while it moves |
| Signal block switch, phase switch | signal/view.rs `hit`, `toggle_edit` → `SIGNAL_SET` | |
| FX chain: bypass, up, down, open, remove, add | fx_chain.rs (buttons ~771–846) → `FX_ENABLE`/`FX_MOVE`/`FX_REMOVE`/`FX_ADD` (desktop) or `Edit`s (page) | **Reorder is Up/Down buttons, with no drag and drop.** "+ CLAP" by name or path is desktop only. The parameter list has a name filter. Parameters use an `HSlider` with a typed value (`parse_value`). Stepped parameters cycle on press. |
| Routing: level, pan, mute, tap, remove, add send | routing.rs `RouteRow`, `handle`, `send_targets` → `SEND_SET`/`SEND_REMOVE`/`SEND_ADD` | HSlider defaults: unity for level, centre for pan (bipolar). Typed values work. Tap cycles the send mode. |
| Signal block close-up | signal/closeup.rs | Parameters → `FX_SET` on `clap_id`; remove, move, add after → `SIGNAL_BLOCK_*`; algorithm row → `SIGNAL_RUN` |
| FX view | fx_view.rs `press`/`moved`/`wheel`/`fold` | Strip select (Shift/Meta/Ctrl adds). Wheel scrolls sideways (dx, or Shift, or one lane). Group fold: Shift = solo, Alt = every lane (`FX_VIEW {fold}`). Rig block bypass → `RIG_BLOCK_SET`. Face edits use frame live modifiers (Shift fine, Ctrl/Meta alt, Alt option). |
| Close-up exit | closeup.rs `CloseupLayer` | Escape (winit `NamedKey::Escape`), Back button, swipe down 60 px (`SWIPE_CLOSE`), tabs (`shower.show`) |
| Context menus / right-click | **none in mixer-view** | |
| Meters | strip_overlay.rs `meter_apart`, `Clips`; tone.rs `Levels`/`Analyser`; simulate.rs (`FTS_SIMULATE=1`, `HostedMixer::simulate`) | |

Engine and view actions the crate runs (string ids): SIGNAL_SET (11), SIGNAL_INSERTS, FX_SET,
SIGNAL_RUN, SIGNAL_FEED, SIGNAL_CHAIN, SIGNAL_BLOCK_{ADD,REMOVE,MOVE}, SEND_SET, TRACK_SET,
RIG_BLOCK_SET, FX_{ADD,REMOVE,MOVE,ENABLE}, SIGNAL_SESSION, SIGNAL_EXPLODE, SIGNAL_ALGORITHMS,
SESSION_PHASE, SESSION_FOLD, SESSION_CLOSEUP, SEND_REMOVE, SEND_ADD, MIXER_VIEW, FX_VIEW.
TRACK_ARM and TRACK_SET (mute, solo) come through daw-view-kit `controls::click`.

#### Keyboard sources

| Source | Behaviour |
|---|---|
| mixer_panel.rs `took` | Beside an arrangement, KeyDown and KeyUp are pushed to `links.keys` and the arrangement's keymap handles them |
| mixer_panel.rs `HostedMixer::key` → daw-view-kit `window::key_alone` | Alone, Studio's keymap applies (Space plays, `x` toggles the mixer: REAPER 40078) |
| closeup.rs | Escape closes |
| studio-mixer host.rs:164 | Forwards KeyDown from the Architect pane |

#### What it draws

- Strips: name plate with ancestor shortening, fader and scale, pan, meters with a clip
  latch, the M/S/R/monitor buttons, a fold, routing and FX buttons, folder indent.
- Racks per phase: EQ curves and spectrum, the comp transfer curve and envelope, gate,
  suppressors, delay taps, reverb room, saturator ladder, presets, selectors, glyphs.
- FX view device row with frame faces and macros.
- Signal rows, rails, and the overview band.

#### Tests

| File | tests |
|---|---:|
| src/signal/tests.rs | 24 |
| src/fx_chain.rs | 11 |
| src/routing.rs | 9 |
| src/signal/engine.rs | 4 |
| src/theme.rs | 2 |
| src/mixer_actions.rs | 2 |
| src/rig.rs | 1 |
| src/signal/closeup.rs | 1 |
| tests/actions_everywhere.rs | 1 |
| **Total** | **55** |

- No snapshot or golden files.
- signal/fixtures.rs reads `fixtures/kick_kit.json`.
- The extension's tests/parity.rs compares the extension's pixels with the window's own
  paint at run time.

#### Dead or stale

- `balance.rs`: `pub mod balance` (91 code lines, volume balance groups) has no caller
  anywhere. `grep balance::|Groups::` finds only the module itself.
- `docs/fx-view.md` says "Status: design… Not built yet", but fx_view.rs (2,142 code lines)
  exists. The doc is stale.
- `docs/imported/mixer-view/` holds only `workspace.Cargo.toml`.

#### Drawing vs behaviour (code lines, test code excluded)

Method:
1. Use count.py's `is_code` (no blanks, no comments, `#[cfg(test)] mod` bodies and
   `signal/tests.rs` dropped).
2. Give every line of each source file a class by line range. Ranges follow function
   boundaries from a `grep` outline.
3. Whole-file classes apply where the file has one job. Mixed files (tone.rs,
   mixer_panel.rs, fx_view.rs, fx_chain.rs, routing.rs, closeup.rs, faces.rs, macros.rs,
   rails.rs, signal/view.rs, signal/closeup.rs, mcp.rs) are split at function level.
4. Boundaries are approximate (inferred), to roughly ±5%.

| Class | Lines | Share |
|---|---:|---:|
| (a) drawing, rendering, styling, layout, rsx | 10,596 | 44% |
| (b) gestures, editing behaviour, state logic | 7,964 | 33% |
| (b′) preset and default tables (tone.rs 6032–8331: delay/reverb/parallel/mod/pitch presets, placeholders) | 2,108 | 9% |
| (c) wiring to engine and session | 3,216 | 13% |
| **Total** | **23,884** | 100% |

Per file (a / b / c):

| File | a | b | c |
|---|---:|---:|---:|
| tone.rs | 3,678 | 1,991 + 2,108 presets | 399 (`Shared`, `Store`) |
| mixer_panel.rs | 843 | 1,227 | 200 |
| fx_view.rs | 1,333 | 809 | – |
| faces.rs | 714 | 298 | – |
| mcp.rs | 875 | 27 | – |
| strip_overlay.rs | 893 | – | – |
| fx_chain.rs | 327 | 265 | 253 |
| rig.rs | – | 728 | – |
| plugin_faces.rs | – | 682 | – |
| closeup.rs | 292 | 307 | – |
| routing.rs | 222 | 249 | 90 |
| signal/source.rs | – | – | 511 |
| signal/view.rs | – | 235 | 246 |
| rails.rs | 256 | 207 | – |
| signal/paint.rs | 424 | – | – |
| signal/chain.rs | – | – | 395 |
| tone_read.rs | – | – | 371 |
| signal/closeup.rs | 233 | 64 | 72 |
| simulate.rs | – | 327 | – |
| signal/engine.rs | – | – | 301 |
| live.rs | 270 (inferred: render cache) | – | – |
| macros.rs | 104 | 157 | – |
| tone_bind.rs | – | – | 248 |
| mixer_actions.rs | – | 228 | – |
| theme.rs | 132 | – | – |
| balance.rs | – | 91 (dead) | – |
| signal/mod.rs | – | 72 | – |
| app.rs | – | – | 52 |
| mixer_host.rs | – | – | 33 |
| lib.rs | – | – | 26 |
| signal/fixtures.rs | – | – | 19 |

Also: the strip gestures' core (`controls::click`/`drag`, `gesture`, 539 lines) lives in
daw-view-kit, outside this crate.

### 2. studio-mixer (`views/mixer/extension`)

- **What it is:** `studio.mixer`, the mixer and the inspector strip as Architect panes, over
  `HostedMixer`. It claims the window's actions from the engine (claim.rs).
- **Surface:**
  - `Mixer` (`linked::Extension`)
  - host.rs (pane events → Blitz, keys forwarded)
  - closeup.rs
  - claim.rs: `MIXER_VIEW`, the racks switch `STUDIO_MIXER_RACKS`, the toggle
  - web.rs
  - `[[bin]] studio-mixer`
- **Gestures:** none of its own. Touch is forwarded (tests/touch.rs). Panes offer Render and
  Export buttons (tests/buttons.rs).
- **Tests (6):**

  | File | tests | What it checks |
  |---|---:|---|
  | tests/parity.rs | 1 | Panes equal the window's pixels |
  | tests/closeup.rs | 2 | |
  | tests/buttons.rs | 2 | |
  | tests/touch.rs | 1 | |

- **Owner:** S.

### 3. studio-panels (`kit/panels`)

Studio's app panels around the DAW views. Features: `native` (default), `web`, `engine`,
`signal`.

| File | code | Owner | Components / surface | Gestures, menus, keys |
|---|---:|---|---|---|
| shell.rs | 1,270 | AS | TopBar, BottomBar, Modes, PhaseSwitch, PanelControls, LockButton, ChartPages, FolderSwitch, RackSwitch, SongTabs, ColorMenu, NavigatorColumn, OverviewLayout, PinnedProgress/Transport, Jobs, AudioBadge | View buttons: click shows the view. **Right-click a view button** gives a "Docked" menu (mixer pinned under the arrangement). Pin buttons for Transport and Progress. Mode picker → `SESSION_MODE`. Song tabs: click switches song; the colour dot opens ColorMenu (a colour per song, or back to the title's colour). |
| compact.rs | 523 | AS | CompactShell, SongLine, ViewControls, More, Tabs | Phone tabs, mode choice, lock toggle |
| web_host.rs | 784 | mixed | WebDemo, HostedView, SongViews, LoadMultitracks… | `SESSION_MULTITRACKS` ask, reopen |
| chart_panel.rs | 673 | S | Chart, WebChart, NoChart | Pan and zoom (inferred from doc) |
| collab_bar.rs | 617 | AS (accounts/sharing) | CollabBar, Avatar, PeerDots | Share, join (ticket input), shared-transport toggle, copy invite |
| patch_list.rs | 597 | S | Patch List view (uses patch-list) | – |
| setup.rs | 593 | AS (sets) / S (routing, settings) | SetupView, Routing, Settings, StreamingQuality, RenderAheadSettings, SongTable | Tabs, back to sets, toggles → `SESSION_RENDER_AHEAD`, `SESSION_STOP_BEHAVIOUR` |
| record_view.rs | 514 | S | RecordView, RatingPad, TakePrompt, RecordMixer… | Star or miss rating, take prompt, touch toggle |
| transport_bar.rs | 453 | S | TransportBar, WebTransportBar | Home, Play/Stop, Rec, Loop, End. **Right-click Stop** chooses what Stop does with the cursor (`SESSION_STOP_BEHAVIOUR`). Key picker → `SONG_KEY`. "More" menu (Home/End). |
| app_menu.rs + app_menu/bus.rs | 620 | AS | Global File/Edit/View menu from the Action List; dbusmenu export for the Loft shell | Shortcut labels |
| versions.rs | 336 | AS (song files) | Versions | `SESSION_SAVE` (Ctrl+S label), checkpoint name with Enter → `SESSION_CHECKPOINT`, switch version |
| chart_editor.rs | 286 | S | ChartEditor, EditorToggle | |
| performer.rs | 258 | AS (app-shell PerformerScreen mount) | SessionPerformer | |
| progress.rs | 245 | S | ProgressBar, TransportButtons | Tap a section to seek |
| browser.rs | 218 | S | BrowserColumn (`b`) | `RIG_LOAD`, `RIG_BROWSE`, `TONE_INSERT` |
| organize.rs | 201 | S | OrganizeToolbar | `FTS_SESSION_INSERT_*_REGION/_MARKER` (Shift modifies) |
| navigator.rs | 173 | AS | Navigator (setlist) | Press a song |
| hooks.rs, key_profile.rs, shows.rs | 187 | S | Keymap → `daw_view_kit::keys::install_profile` (keybinds) | **Keyboard source for the views** |
| loading.rs | 124 | AS | Loading, Sweep, HardwareNeeded | |
| lyrics_panel.rs | 111 | S | LyricsPanel, HostedLyrics | |
| collab_pointers.rs | 93 | AS | CollabPointers | |
| mix_guide.rs, instrument_rail.rs, lib.rs | 187 | S | Mix mode mutes the guide; instrument rail | |

- **Split:** about 4,607 code lines AS and 4,456 S (inferred, by file).
- **Tests (5):**

  | File | tests |
  |---|---:|
  | tests/actions_everywhere.rs | 1 |
  | compact.rs | 1 |
  | performer.rs | 2 |
  | shows.rs | 1 |

- **Fixture images, not tests:**
  - fixtures/patch-list.png (196,270 B)
  - fixtures/patch-list-overridden-stale.png (205,712 B)

  daw-view-tools bench.rs:2341 and :2370 reference them by the stale path
  `features/app/panels/fixtures/…`.
- **Dead:** none found.

### 4. Other kit crates

| Crate | What it is | Surface | Gestures / keys | Draws | Tests | Owner | Dead |
|---|---|---|---|---|---|---|---|
| studio-ui | The old Session UI's props-only components | PerformanceLayout/Sidebar, TransportPanel, SessionShell, ConnectionBadge, signals (`Session`, `ACTIVE_INDICES`, `SETLIST_STRUCTURE`…), event_bridge, chart_text, lyric_sync, section_progress, sidebar_items, take_review, mixer `MixerView` (981 lines), strip_width | shell.rs:75 onkeydown: Space, ←→↑↓ (song/section nav); take_review pointer drag; mixer.rs sliders | DOM performance layout, DOM mixer | 3 (components/mixer/tests.rs) | AS (setlist signals, layout) + S | **Unused outside the crate:** `MixerView`, `TakeReview`, `TransportStats`, `SongTitle`, `ConnectionBadge`; `SessionShell` (apps/studio defines its own). `PerformanceLayout` and `LyricSyncView` are used only by engine-host. |
| transport-ui | Song progress bar and transport controls (desktop, web, WASI island) | SongProgressBar, SegmentedProgressBar, TempoCard, TimeSignatureCard, TransportControlBar | Click a section to seek; transport buttons | Progress segments, markers, buttons | 0 | S | – |
| dock | Dock tree model and Dioxus dock host | Dockspace, layout, diff, history (undo/redo), presets/screensets, persistence (JSON), registry, workspace (multi-window); ui: dock_root, split_pane, tab_bar, panel_header, panel_context_menu, preset_bar, drag_ghost | Panel drag and drop (drop_zone, hit), split resize, tab drag, panel context menu (Esc closes), preset save/load (Enter), host.rs Code::KeyW (close, inferred), Esc cancels a drag, Shift key tracking | Docked panels and splits | 19 (tests/dock.rs) | **AS** | Not a dependency of apps/studio, which uses external `app-shell-native`. Reached through engine-host, studio-shell `ui`, studio-ui. |
| studio-shell | Shared FTS UI shell (ws package `app-shell`, path kit/studio-shell) | log_ring (flight/crash log), updates (self-update from signed releases), ios_scene, web_config (`/config.json` for Task/fts-auth), ui: frame, layout, form factor, performer screen + perform panels, playback, rig, registry, keyboard focus | frame sidebars (9 handlers), performer panels (22 handlers) | App bar, sidebars, performer screen | 46 (updates 12, performer_mounts 5, web_config 12, form 5, layout 2, log_ring 1, rig 1 + others) | **AS** | – |
| midi-ui | MIDI monitor panel for rig editors | MidiMonitorPanel, kind_color | – | Event list | 0 | S (rig) | – |

### 5. Views: navigator, link, lyrics, chart

| Crate | What it is | Surface | Gestures / keys | Tests | Owner | Dead |
|---|---|---|---|---|---|---|
| studio-navigator | Progress bar and set navigator as Architect panes | `Navigator`; ProgressPane, SongsPane, NavigatorPane (native/web); bin | Press a section to play from it; press a song (native.rs:173 `ask`) | 0 | AS (setlist) + S (progress) | – |
| studio-view-link | What each view extension is: a Studio window on the engine's socket | `attach*`, `use_song`, `current`, `run`, `surface`, input.rs (`modifiers`, `pointer`, `touch`, `key`: Architect pane input → Blitz events) | Translates keys (`Key::from_str`) and pointer/touch | 0 | S | – |
| studio-lyrics | Lyrics panel extension | `Lyrics`, LyricsPane | – | 0 | S | – |
| lyrics-ui | Lyrics panel (Audience, Performer, Confidence) + model | LyricsView, View, LyricsChoice, Words | View menu toggle, section rail click | 4 | S | – |
| editor-keyflow | `.kf` fences → SVG, highlighting, diagnostics, editor pane | fence, lang, preview, font_subset, view::{KeyflowEditor, control, palette} | Editor input via editor-view | 44 (src 35; tests fence_integration 3, native_caret_probe 1, native_input 1, view_smoke 4) | S | – |
| keyflow-extension | Chart pane extension (MuseScore-like note input) | `Keyflow`, input.rs `OP_ACTIONS` (KEYFLOW_*), tools, palette, selection, session_host, keep | **Keys:** A–G notes, 0 rest, ↑↓ semitone, ⌘↑↓ octave, ←→ next/prev, ⌘←→ bar, ⌥⌘←→ first/last, ⌫, Esc, ⇧A–G add to chord, W/Q double/halve, ⇧W/⇧Q, ⌥⌘1–4 voices, ⌘3 triplet, ⌥↑↓ quality, J respell, ⇧⌘I repitch, ⌥1–9 intervals; declared `[[keys]] when="view:chart"` in the manifest; zoom actions | 33 (tests/manifest.rs 5 + src) | S | – |
| keyflow-ui | Chart editor components, chart renderer, native paint view | chart_renderer, paint_view, selection, highlighted_editor, chart_editor layout, catalog (MusicXML), examples | Click selects; Shift-click extends; Cmd-click toggles (selection.rs); rubber-band press (paint_view `press`); wheel scrolls; Ctrl/Cmd+wheel zooms about the pointer (`zoom_about`) | 23 (tests: catalog_musicxml 2, runtime_layers 2, wheel_cost 1; src 18) | S | – |

- chart/extension/icons/*.svg are 18 SMuFL icons of 236–2,321 B. They are assets, not
  snapshots.

### 6. Features

| Crate | What it is | Surface | Gestures / keys | Tests | Owner | Dead |
|---|---|---|---|---|---|---|
| library | Library model (songs, arrangements, setlists, albums, projects, rigs) plus iPad library screens (`ui`) | model.rs, fixture.rs; ui: home, lists, song, setlist, album, project, session, player, talk, command | ⌘K command palette, ⌘O open by name, `?` shortcuts sheet, ⌘1–6 places, `[` back, Esc/↑/↓/Enter/Backspace in menus, Space (mod.rs:405), Enter sends comments | 19 (model 12, fixture 2, command 3, player 1, session 1) | **AS** | **Dead:** no Cargo user. The sampler and frame-architect matches are their own feature named `library`. Only consumer: examples/library_shot.rs. |
| patch-list | Album inputs by performer through a studio profile (`patch-list.styx`, `studios/<name>.styx`) | apply, discover, headphones, layer, list, profile, validate, performer_row | – (UI in panels/patch_list.rs) | 0 | S (inferred; touches album files → maybe AS) | – |
| studio-views | Toolbars that open Studio's views in Architect (views, arrangement, chart-editor) | `ext::StudioViews`, views model, chart transpose | Toolbar buttons (actions) | 14 (tests/it: views 4, extension 7, chart 3) | AS (toolbars/window) | **Dead (inferred):** only a dev-dep on itself. apps/studio hosted.rs's linked list omits it. The README points at the old `apps/desktop`. |
| keybinds | Keybind files on architect-input: styx/REAPER format, profiles, shipped defaults (`defaults/keymap.styx`, embedded.rs), which-key overlay, modifier visualizer | bridge, loader, defaults, embedded, proto, dioxus::{which_key, visualizer} | Keyboard/mouse visualizer (6 handlers) | 2 (embedded.rs) | S (formats: another worker) | – |

### 7. Theme, tools, client

| Crate | What it is | Surface | Tests | Owner | Dead |
|---|---|---|---|---|---|
| daw-theme | Theme spec (tokens, parts, fields), pack loader, install from link, check, fallbacks, live reload, gallery manifest; bin `daw-theme` | Pack, ThemeDef, Source, install, Tokens, Uses, Watch, check | 29 (gallery 8, spec 4, source 4, check 3, pack 3, tokens 3, view 2, library 1, watch 1) | S | – |
| themer | REAPER `.ReaperTheme` editor (write half); bin `fts-themer` | apply, generate, recolor, restyle, rtconfig, shot, thresholds, walter_colors | 0 | S (REAPER adapter, inferred) | **Dead for the app:** no dependents; mentions elsewhere are comments in daw-ui/daw-reaper |
| daw-view-tools | Headless tools: golden session, theme gallery, bench, blitz_shot, theme_export | lib: golden, gallery; bins daw-view-tools, bench (2,696 lines), blitz_shot, theme_export | 8 (golden/tests.rs 4, tests/gallery 2, verify 1, window_attach 1) | S | Golden data is generated in code, so there are no image files. bench refers to stale fixture paths. |
| engine-client | Re-exports of `engine_runtime::client` + `ReadOnlySet`, `use_song_modes` | setlist.rs, song_modes.rs | 0 | S (setlist part AS) | – |

### 8. Parity must-keeps (mixer, extracted)

1. The fader taper drag: `gain_norm` + fraction → `fader_db`. Mouse whole-column at 0.4 ×
   height; finger cap-only, 1:1.
2. Pan worth 2× the fraction.
3. One `TRACK_SET` on release. Live `Edit`s are throttled to once a frame. Touch held/let go
   for automation. Lost-release recovery.
4. The Locked option turns fader drags into scrolls.
5. A finger slop becomes a pan with fling. The overview band scrolls.
6. Click semantics:
   - M/S/R/monitor (monitor only when armed)
   - clip latch clear, falling through to the fader
   - folder fold → `SESSION_FOLD`
   - name or ground click selects (Shift/Cmd adds)
   - routing and FX buttons → `SESSION_CLOSEUP`
7. Rack gestures:
   - per-grip drag
   - wheel (preset walk; EQ Q/slope, Cmd gain, Alt range)
   - dot-click modifiers
   - double-click reset
   - header bypass, phase fold, zoom to close-up
   - Shift fine
   - commit on release (`FX_SET`/`FX_ENABLE`)
8. Close-ups:
   - Esc, Back, swipe-down 60 px, tabs
   - routing: level/pan sliders with typed entry, mute, tap cycle, remove, add send to
     non-feeding tracks
   - FX chain: bypass, Up/Down, remove, add engine FX or CLAP by path, filtered generic
     parameters
9. FX view: Shift = 1/10 fader travel; Shift = solo fold, Alt = every lane;
   horizontal wheel.
10. Keys: forwarded to the arrangement's keymap, or `key_alone` when alone (Space, `x`).
11. Known gaps to keep or decide on deliberately:
    - no fine drag or double-click reset on strip faders
    - no rename, colour or context menu in the mixer
    - no drag-and-drop FX reorder

## Appendix D: Adapters: file formats, fixtures, REAPER, devices


Worktree: `/Volumes/dev-drive/wt/studio-parity-6985ad98f`. Read-only research; nothing built.
"(inferred)" = read from code and comments, not run.

### 0. The 30 crates

All 30 are workspace members. LOC counts every `.rs` under the crate, including examples, benches and `tests/`.

| Path (under adapters/) | Package | .rs LOC |
|---|---|---|
| ableton | ableton | 12,377 |
| control-surfaces | control-surfaces | 4,740 |
| daw-actions | daw-actions | 988 |
| dynamic-template | dynamic-template | 25,580 |
| interchange | interchange | 8,015 |
| logic | logic | 1,826 |
| protools | protools | 15,410 (9,695 src + 5,715 in 68 examples) |
| reaper/dawfile-reaper | dawfile-reaper | 28,046 |
| reaper/adapters/daw-reaper | daw-reaper | 30,540 |
| reaper/adapters/daw-reaper/xtask | daw-reaper-xtask | 202 |
| reaper/adapters/daw-audio-sync | daw-audio-sync | 1,609 |
| reaper/adapters/daw-bridge | daw-bridge | 1,872 |
| reaper/adapters/daw-extension-runtime | daw-extension-runtime | 285 |
| reaper/adapters/dynamic-template-extension | dynamic-template-extension | 30 |
| reaper/adapters/fts-icons | fts-icons | 1,136 |
| reaper/adapters/reaper-config | reaper-config | 10,663 |
| reaper/adapters/reaper-dioxus | reaper-dioxus | 4,474 |
| reaper/adapters/reaper-embed | reaper-embed | 1,806 |
| reaper/adapters/reaper-hwnd | reaper-hwnd | 2,918 |
| reaper/adapters/reaper-input | reaper-input | 34,269 |
| reaper/adapters/reaper-input-config | reaper-input-config | 130 |
| reaper/adapters/reaper-kbd | reaper-kbd | 962 |
| reaper/adapters/reaper-launcher | reaper-launcher | 1,228 |
| reaper/adapters/signal-extension | signal-extension | 2,096 |
| reaper/adapters/signal-reaper-controller | signal-reaper-controller | 1,117 |
| reaper/adapters/swell-ui | swell-ui | 2,865 |
| reaper/adapters/tests/daw-perf-test | daw-perf-test | 857 |
| reaper/studio/daw-reaper-dioxus-ext | daw-reaper-dioxus-ext | 514 |
| reaper/studio/tests/daw-reaper-dioxus-ext-test | daw-reaper-dioxus-ext-test | 71 |
| studio | studio | 10,690 |

Total is about 207k lines.

### 1. File formats

The capability declarations are each crate's `feature_support()` (a `daw_proto::capability::FeatureSupport`).

#### Summary matrix

R = read, W = write, — = none, "decl" = declared in `feature_support()` and not checked further.

| Format | Crate / entry functions | R | W | → RPP via `convert` | Tests today |
|---|---|---|---|---|---|
| RPP (`.rpp`, `.RTrackTemplate`, `.RfxChain`, `.RPL`) | dawfile-reaper: `parse_rpp_file`, `ReaperProject::from_rpp_project`, `io::{read_project, parse_project_text, write_chunk, write_fxchain, daw_tracks_to_rpp_project_text}`, `rpp_tree::{read_rpp, write_rpp}`, `builder::ReaperProjectBuilder`, `setlist_rpp::{combine_rpp_files, combine_rpl, parse_rpl}`, `diff::{diff_projects, apply_diff}`, `scaffold::build_scaffold_rpp` | yes | yes | (target) | 13 unit (tokeniser) |
| RPP ↔ `.session` | dawfile-reaper `session` feature: `session::{from_rpp, to_rpp, to_rpp_patched}`, `ImportReport`, `ExportReport` | yes | yes (patch the original) | — | 2 unit, plus 15+15+7+5+4 in `studio-core/session/session-format/tests` |
| RPPXML | none. "rppxml" is only the Python reference the tokeniser tests copy (`src/tests.rs`) | — | — | — | — |
| Ableton `.als` / `.adg` / `.alc` | ableton: `read_live_set`, `parse_live_set_bytes`, `write_live_set`, `write_live_set_bytes`, `serialize_to_xml`; plus `setlist`, `tempo` | yes | yes (Live 12 XML, gzip) | yes (`daw_reaper::project_import::import_ableton`) | 12 unit; 3 round-trip tests in `studio/tests` |
| Pro Tools `.ptx` / `.ptf` / `.pts` (v5–12) | protools: `read_session(path, sr)`, `read_session_from_bytes`, `parse_raw` → `RawSession`, `check_round_trip`; writes with `write_session`, `set_track_color`, `set_track_mix_state`, `set_track_output`, `rename_track`, `rename_region`, `set_sample_rate`, `write::native::{write_single_track_ptx, write_session_ptx}`, `write::midi::inject_midi`, `write::from_rpp::rpp_to_ptx_via_converter` (shells out to an external converter binary) | yes | partial byte patching (tiers 1–2); tier 3 (adding blocks) not supported | yes (`protools_to_rpp`, `import_protools`); RPP→PT domain structs in `daw_reaper::project_export` (no bytes) | **0** |
| Logic `.logicx` (10.4–12) | logic: `read_session(bundle)`, `session_summary` | partial | — (TODO) | **no** (daw-reaper has no logic feature) | **0** |
| AAF | interchange `aaf` feature: `aaf::read_session`, `aaf::write_session`, `parse_session`, `feature_support` | yes | yes | yes (`import_aaf`) | **0** |
| DAWproject | interchange `dawproject` feature: `dawproject::{read_project, parse_project_bytes, write_project, serialize_project_bytes}` | yes | yes | yes (`import_dawproject`) | 1 fixture sweep (in `dawproject_bridge.rs`) |
| DAWproject ↔ `.session` | interchange `session` feature: `dawproject::session::{to_dawproject, from_dawproject, markers_not_carried}` | yes | yes | — | 7 + 5 + 4 |

#### Coverage by format

Each cell shows what the format crate models. A trailing "→RPP" in a cell means `daw_reaper::project_import` maps it into the RPP.

| Domain | RPP (dawfile-reaper) | RPP→.session (`from_rpp`) | Ableton | Pro Tools | Logic | AAF | DAWproject |
|---|---|---|---|---|---|---|---|
| Tracks | yes | yes (name, colour, vol/pan, mute/solo, phase, rec, automode, height, mixer visibility) | yes | yes (audio, MIDI, master) | names and kinds (partial) | yes (TimelineMobSlots) | yes |
| Folders | yes (ISBUS) | yes | group tracks | yes (`is_folder`, `folder_depth`) →RPP | summing groups (partial) | — | yes (group tracks) →RPP |
| Items | yes | yes (position, length, loop, mute, lock, colour, group, lane) | clips | regions | clips (partial) | clips, fillers | clips |
| Takes | yes | yes (name, vol/pan, offset, playrate, colour, source) | — | playlists → fixed lanes →RPP | take folders, comp ranges (types) | decl R | — |
| Fades | yes | yes (shape) | clip fades | `FadeRegion` →RPP (`pt_fade_curve`) | — | transitions | yes →RPP |
| Envelopes / automation | yes (track, FX, tempo, automation items) | yes; **automation items not modelled** (comment at import.rs:826) | per-track and clip; decl R only | volume, mute and pan breakpoints | TODO | TODO (ControlPoints) | yes (CC, pitch bend) |
| FX chains / plugin state | yes (VST, AU, CLAP, JS, LV2 chunks, containers, stock-FX typed params) | stored as opaque blobs, counted | devices (VST2/3, AU, M4L, built-in, racks); decl R only; built-ins mapped to Rea* →RPP | plugin list and plugin state blobs | — | — | metadata and raw state blobs; **FX does not cross to .session** |
| Tempo map | yes (`TEMPOENVEX`, oracle-calibrated) | yes | yes and automation | tempo and meter events | TODO (types exist) | decl R, "not yet parsed" | yes |
| Markers / regions | yes | yes | locators | markers | TODO | CommentMarkers | yes; **not carried to .session** (`markers_not_carried`) |
| MIDI | yes | source kind only | notes (velocity, probability) | events, regions (velocity read from the wrong offset: comment at write/midi.rs:110) | — | TODO | notes |
| Routing / sends | yes (AUXRECV) | receives resolved | sends, returns | I/O channels, routing entries, output | — | — | sends |
| Colours | yes | yes | colour index → RGB | colour byte → palette | — | — | hex; an unparsable colour is dropped |
| Editor state | yes | lanes, comping, selection | — | edit groups, stem mappings | — | — | **lost by design** (#157) |

Known gaps, as the crates state them:
- **Protools** `feature_support()` declares itself read-only, yet a writer exists (inconsistent).
- **Protools** tier-3 writes (adding or removing tracks, regions, blocks) are unsupported. `add_internal_track` and `remove_internal_track` are stubs (`_session`, `_name`).
- **Logic**: markers, tempo events, automation and write are TODO. There is no RPP conversion.
- **AAF**: automation, MIDI and nested compositions are TODO. Tempo is "not yet parsed".
- **DAWproject→.session**: drops editor state, FX and markers. It flattens item volume envelopes and exports no lane for overlapping items.
- **`studio::file::convert`**: output must be `.rpp`. Any other extension fails with `ConvertError::UnsupportedOutput`.

#### The `studio` crate's convert features

- `file` enables `dep:dawfile-reaper` and re-exports it as `studio::file::*`.
- `convert` = `file` + `reaper` + `daw-reaper/all-formats`, giving `studio::file::convert(in, out)` → `daw_reaper::project_import::convert_to_rpp`.
- Per-format variants: `convert-protools`, `convert-ableton`, `convert-aaf`, `convert-dawproject`.
- The pure parser re-exports have no REAPER dependency: `protools`, `ableton`, `logic`, `aaf`, `dawproject`, and `formats` (all five).
- **Conversion lives inside the REAPER backend crate** (`daw-reaper/src/project_import.rs`, 2,242 lines), so converting a file links reaper-rs.
- `daw-bridge/src/project_import.rs` (783 lines) is an older, diverged copy.

### 2. Fixtures and tests

#### Test files: 72 `#[test]` / `#[tokio::test]` in 23 files

| File | Tests | Kind |
|---|---|---|
| ableton/src/parse/tempo.rs | 1 | unit |
| ableton/src/setlist.rs | 5 | unit |
| ableton/src/tempo.rs | 6 | unit |
| dynamic-template/src/apply/mod.rs | 2 | unit |
| interchange/tests/composite_envelope.rs | 4 | integration; reads `fixtures/rpp/song_a.RPP` |
| interchange/tests/dawproject_bridge.rs | 7 | **round-trip** .session↔DAWproject, plus a sweep of every `fixtures/dawproject` file |
| interchange/tests/dawproject_overlap.rs | 5 | integration |
| reaper/adapters/reaper-dioxus/src/snapshot.rs | 1 | unit |
| reaper/dawfile-reaper/src/session/mod.rs | 2 | unit |
| reaper/dawfile-reaper/src/tests.rs | 11 | unit (tokeniser, mirrors rppxml) |
| studio/src/cli/cli_values.rs | 5 | unit |
| studio/src/cli/mod.rs | 1 | unit |
| studio/src/test/mod.rs | 6 | unit (harness) |
| studio/tests/als_rpp_roundtrip.rs | 3 | **round-trip** ALS→RPP→ALS (LucidDreaming, Farmhouse); `cfg(feature="file")`. The ALS↔RPP mapping is written inside the test, not taken from production |
| studio/tests/convert.rs | 2 | `cfg(feature="convert")`; HeyLady.ptx → RPP |
| studio/tests/profiles_cli.rs | 1 | CLI |
| studio/tests/reaper_actions_cli.rs | 0 `#[test]` + 2 `#[reaper_test]` | needs a live REAPER (`cli` + `test-harness`) |
| studio/tests/reaper_config.rs | 8 | includes 2 export→apply round-trips through a temp tree |
| studio/tests/reified_ops.rs | 2 | `cfg(feature="cli")`; op/call against an in-process Standalone |

Crates with **zero tests**:
- protools (15k lines)
- logic
- daw-reaper (30k)
- reaper-input (34k)
- reaper-config (10.7k)
- control-surfaces
- daw-actions
- fts-icons
- every other REAPER helper crate

`boundaries.toml [test] skip` excludes daw-perf-test and daw-reaper-dioxus-ext-test (they need a licensed REAPER).

**Why they are gone:** commit `b79cf3475` (2026-10-24, "cut tests to core (#203)") deleted 341,531 lines in 1,861 files. Among them:
- `protools/tests/{parse_fixtures, round_trip, round_trip_full, folder_hierarchy, fixture_summary}.rs`
- `logic/tests/*`
- `ableton/tests/{ableton_parse_fixtures, ableton_fixture_summary}.rs`
- `interchange/tests/{aaf_fixture_summary, dawproject_round_trip, dawproject_parse_fixtures, integration}.rs`
- about 22 `daw-reaper/tests/reaper_*.rs` suites, plus `pt_rpp_roundtrip.rs` and `pt_playlists_to_lanes.rs`
- dynamic-template's tests (the `multitrack_examples` test)

The fixtures stayed behind.

Other round-trip tests that exercise this slice from outside it:
- `crates/studio-core/session/session-format/tests/rpp_roundtrip.rs` (15)
- `session_roundtrip.rs` (15), `project.rs` (7), `fixed_lanes.rs` (5), `composite_envelope.rs` (4) in the same folder. They read dawfile-reaper fixtures by climbing paths (`../../../../studio-engine/adapters/reaper/dawfile-reaper/...`), against the AGENTS rule "fixtures live in the crate that reads them".

#### Project fixtures from other DAWs (`ls -l` bytes)

| Path (under adapters/) | Bytes | Used by |
|---|---|---|
| ableton/tests/fixtures/ableton/Farmhouse.als | 827,377 | studio/tests/als_rpp_roundtrip.rs, examples |
| ableton/tests/fixtures/ableton/LucidDreaming.als | 165,690 | same |
| interchange/tests/fixtures/aaf/*.aaf (24 files: DR_*, MC_* incl. TC 23.976/25/29.97 DF+NDF/30, Fades, Markers, Pan, Levels, PR_*, PT_*) | 200,704 – 713,728 each | **no test** (examples/aaf_tracks.rs only) |
| interchange/tests/fixtures/dawproject/Audio*.dawproject (14 files: RAW/WARPED × BEATS/SECONDS × Clipstart/Offset/WithFades, FILE_WITH_ABS/REL_PATH) | ~459,557–459,618 each | dawproject_bridge sweep |
| interchange/tests/fixtures/dawproject/MIDI-{CC1,PitchBend}-AutomationIn{Clips,OnTrack}.dawproject (4) | 798–850 | sweep |
| interchange/tests/fixtures/dawproject/test.dawproject, test-complex.dawproject | 957, 1,235 | sweep |
| interchange/tests/fixtures/dawproject/RoEx_Automix.xml | 11,279 | no reference |
| interchange/tests/fixtures/rpp/song_a.RPP | 3,732 | composite_envelope (duplicate of dawfile-reaper's setlist/song_a.RPP) |
| logic/tests/fixtures/logic/FileDecrypt.logicx (ProjectData 161,153; 10 backups 131,968–160,384; WindowImage.jpg 188,056; plists) | ~1.6 MB total | no test |
| logic/tests/fixtures/logic/Fire.logicx (MetaData.plist ×7, ProjectInformation.plist) | 1.2k–17k | no test; **`Alternatives/000–006/ProjectData` missing locally** |
| protools/tests/fixtures/protools/*.ptx/.ptf/.pts (21 files) | 18,103 (forArdour.pts) – 979,659 (studio-comp-session.ptx) | examples only; HeyLady.ptx by studio/tests/convert.rs |
| protools/tests/fixtures/protools/native-writer/baseline-single-track.ptx | 57,704 | `include_bytes!` in src/write/native.rs (production) |
| protools/tests/fixtures/protools/aaf/routing-examples.aaf | 281,600 | no test |
| reaper/adapters/daw-reaper/tests/reaper-assets/protools/folder-{nesting,siblings}.ptx | 103,323 / 112,355 | duplicates of the protools copies; their tests were deleted |
| reaper/adapters/daw-reaper/tests/reaper-assets/testing-stockjs-{guitar-rig,vocal-rack,keys-rig}.RTrackTemplate | — | suites deleted |

The 21 Pro Tools files in `protools/tests/fixtures/protools/`, by size:
- Damien_monos.pts 32,287
- Fa_16_48.pts 20,376
- forArdour.pts 18,103
- goodplaylists2.ptf 38,699
- midi345x.ptf 24,028
- HeyLady.ptx 241,144
- RegionTest.ptx 40,720
- TestPTX.ptx 56,505
- Verification.ptx 276,807
- dreamers-circus.ptx 35,533
- folder-nesting.ptx 103,323
- folder-siblings.ptx 112,355
- green-dolphin-street.ptx 115,194
- green-dolphin-street.bak.004.ptx 115,212
- green-dolphin-street.bak.013.ptx 112,487
- routing-examples.ptx 274,006
- studio-comp-session.ptx 979,659
- studio-session-2.ptx 940,724
- wonder-session.ptx 937,420

#### RPP fixtures and goldens

| Path | Bytes | Used by |
|---|---|---|
| reaper/dawfile-reaper/resources/Template-with-takes-lanes.RPP | 180,136 | session-format fixed_lanes.rs |
| reaper/dawfile-reaper/resources/{Basic Template (Tracks Only) .RPP 33,368; BeatPos Calculator Test.RPP 7,577 (+ _regions_markers.csv); Project Information Only.RPP 1,964; Region Test.RPP 4,387 (+ region_test.csv)} | — | **none** |
| reaper/dawfile-reaper/tests/fixtures/key-signatures.RPP | 11,359 | session-format fixed_lanes.rs |
| …/tests/fixtures/setlist/song_{a,b,c}.RPP (3,732 / 3,189 / 3,106), test_setlist.RPL | — | song_a: session-format; b, c and the RPL: none |
| …/tests/fixtures/tempo-calibration{,-edge}.RPP, tempo-map-advanced.RPP (3,629 / 3,133 / 5,327), 12 `tempo_*.tsv` oracles, `tests/reaper_tools/tempo_oracle_export.lua` | — | only `benches/parse_perf.rs` and `bin/rpp_perf` use tempo-map-advanced; **the oracle TSVs are used by nothing** |
| dynamic-template/fixtures/golden/template.rpp | 763,334 | golden (`just daw-template` regenerates it); read by arrangement/mixer `extension/tests/{frames,parity,touch,closeup}.rs` in studio-connect |
| dynamic-template/fixtures/golden/vocal-fx.rpp | 32,472 | golden |
| dynamic-template/fixtures/golden/template.kf | 401 | golden |
| dynamic-template/fixtures/golden/scenes/ (36 `.rows` + 14 `.png`) | — | golden scene renders (checklist.rs) |
| dynamic-template/tests/multitrack_examples/snapshots/*.snap (4) + *.snap.new (3) | 576–924 | **orphaned insta snapshots**: the test file is gone; `.snap.new` files are left over from a pending review |

The justfile says "a test fails while it is stale" for the golden session. No such test exists today (inferred: 2 tests in the crate, neither is it).

#### assets.txt

The root `assets.txt` holds only `rig-models` entries (guitar, bass). **Nothing in it points into adapters.**

The imported `docs/imported/studio-adapters/assets.txt` lists 15 studio-assets entries. They use the old `features/adapters/...` destinations and were **not carried into the root `assets.txt`**. None exist locally (there is no `.assets/` directory either). The 15 entries:

| Entry | Local state |
|---|---|
| logic/…/Fire.logicx/Alternatives/000–006/ProjectData (7) | missing |
| protools/…/aaf/lord-of-the-fight.aaf | missing |
| protools/…/choir-session.ptx | missing |
| protools/…/color-testing.ptx | missing |
| protools/…/GodnessOfGod.ptx | missing |
| protools/…/live-concert-session.ptx | missing |
| protools/…/orchestral-session.ptx | missing |
| protools/…/studio-tracking-session.ptx | missing |
| protools/…/worship-session.ptx | missing |

`protools/examples/{check_playlists,check_markers,dump_tempo}.rs` hard-code several of these missing files. `dawfile-reaper/benches/parse_perf.rs` defaults to a missing `tests/fixtures/local/Goodness of God.RPP`.

The symlink `adapters/studio/tests/fixtures` points to `../../../features/adapters/ableton/tests/fixtures/ableton` and is **dangling** (old layout). `als_rpp_roundtrip.rs` now joins `../ableton/tests/fixtures/ableton` itself.

### 3. REAPER crates (adapters/reaper/*)

| Crate | What it does | Dependents inside adapters | Dependents outside |
|---|---|---|---|
| dawfile-reaper | RPP parser/writer, `.session` bridge, peaks (`.reapeaks`, `.sessionpeaks`), setlist combine, diff, builder. **Pure Rust, no REAPER FFI** | studio, dynamic-template, ableton, logic, interchange, protools, daw-reaper, daw-bridge | keyflow-cli (xtask/kf, optional), daw-extension, studio-engine, engine-domain, engine-host, engine-core, engine-mix, engine-project, daw-standalone, ignition-daw, session-format (dev), keyflow (dev), editor (expression-editor) |
| daw-reaper | The REAPER backend of the DAW API (reaper-rs). Also holds `project_import` (format→RPP) and `project_export` (RPP→PT structs) | studio (`reaper`), daw-actions, dynamic-template (`reaper`, the default), daw-extension-runtime, daw-perf-test | engine-domain (optional, `reaper` feature) |
| daw-reaper-xtask | Boots a headless REAPER and runs the `daw-reaper/tests` suites. **Those suites no longer exist** | — | — |
| daw-bridge | cdylib: daw-reaper services over a Unix socket for out-of-process clients | — (cdylib) | built and installed by xtask/session-reaper and xtask/devtools |
| daw-extension-runtime | In-process REAPER extension runtime (LocalCaller) | signal-extension, daw-reaper-dioxus-ext, signal-reaper-controller, (dynamic-template-extension: doc only) | — |
| daw-audio-sync | REAPER audio hook, UDP multicast clock and playrate drift | daw-reaper, daw-bridge | — |
| reaper-dioxus | Dioxus/Blitz overlay rendering in REAPER windows | studio (`reaper-ui`), daw-reaper-dioxus-ext(-test), reaper-input, daw-bridge | — |
| reaper-embed | Transparent Vello overlay windows | reaper-dioxus, reaper-input | — |
| reaper-hwnd | Typed REAPER HWND ids and window classes | reaper-input | — |
| swell-ui | Typed SWELL Window/Hwnd wrappers | daw-reaper, reaper-input | — |
| reaper-input | REAPER input runtime (keybinds, modes, which-key), 34k lines; ships `config/config/**/*.styx` profiles | — | — (no Cargo dependent; its config files are `include_str!`-ed by studio-connect `keybinds/src/embedded.rs` via `../../../../studio-engine/adapters/reaper/adapters/reaper-input/config/...`) |
| reaper-input-config | build.rs embeds reaper-input's profiles as bytes | — | **none** (keybinds re-embeds the same files instead) |
| reaper-config | Typed reaper.ini and extstate mappings | reaper-input | — |
| reaper-kbd | `.kbd` keymap parser | reaper-input | — |
| reaper-launcher | reaper.ini patching and launching REAPER | studio (`test-harness`) | — |
| fts-icons | Toolbar icon generator CLI (Iconify) | — | — |
| signal-extension | Signal's in-process REAPER extension (cdylib) | — | — |
| signal-reaper-controller | CLAP plugin that manages Signal chains on a REAPER track | — | — |
| dynamic-template-extension | Binary that only logs "disabled" and exits | — | — |
| daw-perf-test | cdylib benchmark: reaper-rs vs RPC | — | — |
| daw-reaper-dioxus-ext | cdylib that mounts the DAW UI and test panels in REAPER | — | — |
| daw-reaper-dioxus-ext-test | Fixed test-panel cdylib for visual end-to-end tests (that test was deleted) | — | — |

The `studio` crate (umbrella, not under reaper/) re-exports daw-reaper as `studio::reaper` when the `reaper` feature is on.

#### Non-REAPER crates that depend on REAPER crates

dawfile-reaper is a file-format crate and needs no REAPER. It is left out here.

| Dependent (group) | REAPER crate / path | What is used |
|---|---|---|
| engine-domain (engine) | daw-reaper (optional), daw-actions (optional), `studio/reaper`, reaper-high/low/medium: all under feature `reaper` | `studio::reaper::Reaper` (28 uses). `modes.rs`: `apply_layout`, `save_layout`, ExtState get/set. `color/mod.rs` (15). `track_manager.rs`, `guitar_grow.rs`, `setlist/service/*` (polling, hydration, navigation, build, combined), `song/*`, `guide/mod.rs`. `daw_actions::` is **never used in code** |
| engine-domain (engine, native target, **unconditional**) | `dynamic-template` with `features=["reaper"]` → daw-reaper | It links daw-reaper on every native build. It uses only `dynamic_template::{apply, scenes, golden_session, track_schema, …}`, none of the REAPER-gated parts |
| studio-engine (engine) | feature `native` enables `dynamic-template/reaper` and `studio/cli` | So the native engine links daw-reaper and reaper-rs. Its source has no `studio::` or `daw_reaper::` use; the dependency is only there to switch features (inferred) |
| engine-host (engine) | feature `cli` → `engine-domain?/reaper`; `studio` with `cli` | `studio::cli` (9 uses), `studio::reaper` (1, a comment) |
| patch-list (connect) | `dynamic-template` with `features=["reaper"]` | Selector vocabulary (`scenes`); the reaper feature is not needed by the code (inferred) |
| engine-runtime, engine-project, engine-core (engine) | `studio` (umbrella, no reaper feature) | `studio::cli` (engine-runtime), `studio::file` (engine-project), nothing (engine-core) |
| themer (connect), session-reaper-xtask | `studio` `test-harness` (→ reaper, reaper-launcher) | `studio::test` |

Inside dynamic-template, the REAPER-gated code is:
- `daw_module.rs`: `daw_reaper::Reaper.all`, `DawMainThread`, `main_thread::run`, `track::*`
- `apply/live.rs`: `ReaperTarget = DawTarget<daw_reaper::Reaper>`

**Neither is referenced outside the crate.** The only mention is a doc comment in `studio-proto/src/track_template_actions.rs`.

### 4. dynamic-template, daw-actions, control-surfaces, `studio`

#### dynamic-template (25.6k lines)

"Organise a project by its tracks' names."
- **Classification:** monarchy `Config<ItemMetadata>`. The rules are Rust, not data files: `src/groups/**` (88 files, 3.8k lines) covers drums, bass, guitars, keys, synths, vocals, choir, orchestra, strings, horns, percussion, reference, sfx, stem_split, guide, plus vca, headphones and talkback.
- **Name parsing:** `metadata_patterns`, `song_name`, `tempo`, `protools` (strips PT markers), `item_metadata`.
- **Session layout:** `buses` (BUS_TREE), `colors`, `icons`, `layouts`, `visibility`, `track_schema`, `source_defaults`.
- **Scene engine:** `scenes/*` (language, selector, resolve, surface, follow, table).
- **Grouping:** `grouping/*` (gangs, slots, VCA, watch).
- **Applying:** `apply/{chunk (RChunkTarget over dawfile-reaper), dawfile, live (DawTarget), organize}`.
- **Golden template:** `golden.rs` builds `golden_template()` from the config; `golden_session/*` builds the maximal and vocal-fx RPPs plus scene renders (checklist, shape, media, perform).
- **Docs in the crate:** `NAMING_GUIDELINES.md` and `readme.md` (vim-style visibility keybind notes). `AGENTS.md` is stale (bd/btca, left over from the old repo).

**CLIs:**
- `dynamic-template` (`src/main.rs`, 848 lines, hand-parsed args, `required-features=["reaper"]`). Flags: `-g/--golden`, `--inspect <rpp>`, `--apply-buses …`, `-v`, `-t/--tree`, `-j/--json`, then input track names or files.
- `golden-session` (`src/bin/golden-session.rs`), run by `just daw-template`.

**Tests:** 2 (apply/mod.rs) plus orphaned insta snapshots. Dev-dependencies (insta, pretty_assertions, daw-standalone, tempfile) are now unused (inferred).

**Users:** studio-engine, engine-domain, engine-edit, engine-core, engine-mix, engine-project, engine-runtime, daw-view-tools, patch-list, studio-panels, studio-ui. The `studio-panels` and `studio-ui` edges sit on the boundaries allow-list.

#### daw-actions (988 lines)

- `#[architect::actions]` modules: `preroll`, `record`, `groups`/`group_manager` (128-slot partition from music-catalog), `take_ranking`; entry point `register_all_actions(backend, daw)`.
- Depends on daw-reaper (non-optional).
- Only dependent: engine-domain (optional), which **never calls it** (no `daw_actions::` in code).

#### control-surfaces (4.7k lines; another worker details it)

- CSI-style MCU/X-Touch driver: `mcu` codec, Styx zones (`config/xtouch*.zones.styx`, `zones.schema.styx`), `action`, `driver`, `shadow`, `navigator`, `taper`, `midi` (midir behind the default `midi-hardware` feature).
- Bin `zon2styx`.
- **No dependents. 0 tests.**

#### studio (adapters/studio, 10.7k lines)

The umbrella: `pub use daw::*` and `studio::init()` (REAPER CLAP host detection behind `reaper`).

| Feature | Gives |
|---|---|
| reaper | `studio::reaper` = daw-reaper, `main_thread_daw()` |
| file | `studio::file` = dawfile-reaper |
| convert, convert-{protools,ableton,aaf,dawproject} | `studio::file::convert` (→ .rpp only) |
| protools / ableton / logic / aaf / dawproject / formats | Parser re-exports, no REAPER |
| reaper-ui | `studio::reaper_ui` (reaper-dioxus dock, snapshot) |
| cli | `studio::cli` and bin `daw` (`src/bin/daw.rs`): about 114 clap subcommands against a running REAPER/daw socket over vox (info, tracks, FX add/remove/move/param/preset/ui, transport, markers, regions, plugins, projects open/save/undo, track mute/solo/arm/rename/color/folder/move/extstate, actions, toolbar, theme, audio-engine, `op`/`call`/`batch`, launch, sync, profiles, reaper-config) |
| test-harness | `studio::test`: `DawBackend`/`ReaperBackend`, `DawTestContext`, `run_daw_test`, `ReaperProcess`, `connect_daw`, and re-exports `#[daw_test]`/`#[reaper_test]` (needs reaper-launcher) |
| (always) | `studio::reaper_config` (versioning a REAPER resource dir: filter, merge, export/apply, theme) |

### 5. Audio and MIDI device backends (whole worktree)

Workspace pins: cpal 0.18, midir 0.11, coremidi 0.9, pipewire 0.10 (pipewire-sys patched to a git rev).

There is **no** direct use of alsa, jack, wasapi, asio, coreaudio-rs or portmidi crates; those come only as cpal hosts. ASIO appears only as REAPER HWND ids. WASAPI appears only in comments.

| Crate | Path | Kind | Linux | macOS | Windows | iOS | wasm |
|---|---|---|---|---|---|---|---|
| audio | studio-engine/daw/audio (`src/io/{host,device,open,monitor,duplex_pw,duplex_ios,ios_session}`) | audio devices (feature `io`) | cpal **PipeWire** host (always on for Linux; retried), then JACK (`jack` feature), then ALSA default; own `duplex_pw` (raw `pw_filter`) | cpal CoreAudio | cpal default = WASAPI (inferred; no ASIO feature) | own RemoteIO duplex (`duplex_ios`) + AVAudioSession (objc2) | — |
| daw-standalone | studio-engine/daw/standalone (`audio_engine/set_audio.rs`, `null_output.rs`, `mixer.rs`) | the engine's output stream | via audio/cpal; `pipewire` feature | cpal | cpal | via audio | cpal `wasm-bindgen` (WebAudio) |
| midi | studio-engine/daw/midi (`src/{pipewire,coremidi,webmidi,midir}`, `native.rs`, `hub.rs`) | MIDI input | **PipeWire** node | **CoreMIDI** | midir only if enabled (feature `native` does not include midir, so no Windows input by default, inferred) | — | **Web MIDI** |
| engine-host | engine/engine-host/src/native/ios_audio.rs | iOS session, Now Playing, remote commands | — | — | — | yes | — |
| web worklet | studio-engine/web/worklet | AudioWorklet engine (guitar, keys) | — | — | — | — | yes |
| signal keys rig | signal/rigs/keys (`backend.rs`, `examples/midi_probe.rs`) | MIDI in | midi `midir` + `pipewire` | midir | midir | — | — |
| kontrol | signal/rigs/kontrol (`output.rs`) | MIDI out (NI Kontrol) | midir | midir | midir | — | — |
| sampler | signal/sampler | cpal standalone; features `jack`, `pipewire` | yes | yes | yes | — | — |
| ignition-daw | lighting/daw (`beat_clock.rs`, `timecode.rs`) | MTC and MIDI clock (midir), LTC (cpal) | yes | yes | yes | — | — |
| control-surfaces | adapters/control-surfaces (`midi.rs`) | MCU MIDI I/O (midir) | yes | yes | yes | — | — |
| eq-standalone | plugins/fx/eq-standalone | cpal + pipewire standalone | yes | yes | yes | — | — |
| clap-host | xtask/clap-host | cpal test host | yes | yes | yes | — | — |
| swell-ui | adapters/reaper/swell-ui | (matched objc2 for windows only; not audio) | — | — | — | — | — |

### 6. Dead code, with evidence

| Item | Evidence |
|---|---|
| dynamic-template-extension | Description "currently inactive; awaiting port"; `main()` logs a warning and exits; no dependents |
| daw-reaper-xtask | Runs the `#[reaper_test]` suites in `daw-reaper/tests/`, which holds only assets; all suites were deleted in b79cf3475 |
| daw-reaper-dioxus-ext-test | Its only consumer, `tests/reaper_visual_e2e.rs` "(FastTrackStudios/studio-adapters)", does not exist here |
| daw-actions | Only dependent is engine-domain (optional), which has no `daw_actions::` use |
| reaper-input-config | No dependents; keybinds `include_str!`s the same files across crate folders instead (which breaks the AGENTS rule) |
| control-surfaces, fts-icons, signal-extension, signal-reaper-controller, daw-perf-test, daw-reaper-dioxus-ext | No Cargo dependents. They are cdylibs or binaries with no recipe found in the justfile (signal and dioxus-ext are loaded by REAPER; inferred live only for REAPER users) |
| reaper-input (34k) | No Cargo dependents; reaches the product only through its config files |
| `dynamic_template::daw_module`, `apply::live::ReaperTarget` | No users outside the crate. They are the only reason for the `reaper` feature that engine-domain, patch-list and studio-engine/native switch on |
| daw-bridge/src/project_import.rs | 783-line older copy of daw-reaper's 2,242-line importer (diverged) |
| `studio` dependency in studio-engine and engine-core | No `studio::` in their sources; feature switch only (inferred) |
| protools `add_internal_track` / `remove_internal_track` | Stubs that ignore their arguments |
| protools `round_trip.rs` docs | Refer to "the test that runs it over every fixture"; that test was deleted in #203 |
| Fixtures without a test | 24 AAF files, both Logic bundles, RoEx_Automix.xml, protools/aaf/routing-examples.aaf, the dawfile-reaper tempo oracles (12 TSV + lua + 2 RPP), resources/* except Template-with-takes-lanes, setlist song_b/c + RPL, daw-reaper reaper-assets (duplicate PTX + 3 RTrackTemplates) |
| dynamic-template tests/multitrack_examples/snapshots | 4 `.snap` + 3 `.snap.new`, no test file; `tests/example.md` also orphaned |
| studio/tests/fixtures | Dangling symlink to the old `features/adapters/...` layout |
| `#![allow(dead_code, unused)]` | At the crate root of ableton, protools, logic, dawfile-reaper and interchange's aaf/dawproject ("Lint debt … burn down separately") |
| dynamic-template AGENTS.md | Stale (bd/btca instructions from its old repo) |

## Appendix E: Rig views, lighting views, Frame


Source: worktree `/Volumes/dev-drive/wt/studio-parity-6985ad98f` (commit 6985ad98f), read only.
Lines = all lines of `*.rs` in the crate (`wc -l`). Tests = `#[test]` + `#[tokio::test]` occurrences.
"Users" = Cargo.toml files (outside the crate itself and the root `[workspace.dependencies]`) that declare the package.

### Part 1: rig views (`crates/studio-connect/views/rig/*`)

#### Overview

| Dir | Package | Lines | Tests | What it is | Users |
|---|---|---|---|---|---|
| audio-settings | studio-audio-settings | 857 | 5 (`src/engines.rs`) | Settings page + panes: audio device/rate/buffer for both engines, rig I/O routing, MIDI controllers | apps/studio |
| browser | studio-rig-browser | 65 | 0 | Pane wrapper: rig browser (blocks, modules, presets, captures, TONE3000) | apps/studio |
| drums-ui | drums-ui | 680 | 0 | Drum-rig editor (Dioxus half of `drums`) | **none** (possibly dead) |
| grid | studio-rig-grid | 113 | 1 (`src/lib.rs`) | Pane wrapper: DSP grid, FX row, Edit | apps/studio |
| grid-ui | signal-grid-ui | 4495 | 0 | Zoomable/pannable rig graph (`DynamicGridView`, `RigGridPanel`), inspector, knob | guitar-ui |
| guitar-ui | guitar-ui | 39153 | 0 (2 examples) | Guitar/bass rig editors: desktop, tablet (iPad), phone, remote | 8 rig pane crates (switches, setlist, status, macros, audio-settings, browser, link, grid) |
| keys | studio-keys | 451 | 1 (`src/shared.rs`) | Keys rig screens as panes (rack, keyboard viz, routing, MIDI monitor…) | apps/studio |
| keys-ui | keys-ui | 6475 | 0 | Keys rig editor (engines, layers, macros, routing, zoom) | link, keys |
| link | studio-rig-link | 611 | 1 (`src/bus.rs`) | Shared plumbing: find rig engine, one vox connection, `RigPane` scope | 8 rig pane crates |
| macros | studio-rig-macros | 43 | 0 | Pane wrapper: macro bar | apps/studio |
| perform-ui | signal-rig-perform-ui | 5674 | 0 | Shared perform screens: sidebar Preset/Profile/Setlist, song/set panels, menus, search | link, guitar-ui |
| setlist | studio-rig-setlist | 43 | 0 | Pane wrapper: setlist sidebar | apps/studio |
| shell | signal-rig-shell | 712 | 0 | iPad rig frame (top bar, side tabs, indicators, CPU, meters), tokens, keyboard | studio-shell (kit), perform-ui, guitar-ui |
| status | studio-rig-status | 59 | 0 | Pane wrapper: status bar, tuner, DI player | apps/studio |
| switches | studio-rig-switches | 43 | 0 | Pane wrapper: 10 footswitch scenes | apps/studio |
| synth-ui | synth-ui | 2267 | 0 | Synth rig editor (preset browser + control boxes) | **none** (possibly dead) |
| tone3000 | signal-tone3000 | 4138 | 1 (`examples/live_check.rs`) | TONE3000 online library: wire types, client/sign-in, browse UI | plugins/signal/nam, link, guitar-ui |
| widgets | signal-widgets | 4506 | 0 | Blitz-safe shared widgets: knob, arc, piano, picker, popup, preset tree, sound browser, switches, drag bus, touch | keys-ui, synth-ui, perform-ui, drums-ui, keys, guitar-ui |

Rig total: ~70k lines, **9 tests** (none in the big UI crates). The 7 small "pane wrapper" crates (browser, grid, macros, setlist, status, switches, keys) are Architect extensions (`ext.view(..)` + one `STUDIO_RIG_*_STATE` action) around guitar-ui/keys-ui panels; "nothing is redrawn" (macros/src/lib.rs doc).

#### Dead-crate evidence (drums-ui, synth-ui)

| Crate | Evidence |
|---|---|
| drums-ui | Only in root `Cargo.toml` members + `[workspace.dependencies]` (line 95) and `boundaries.toml:87`. No Cargo.toml depends on it; no `drums_ui::` in any `.rs`. `signal/rigs/drums` description still says "its editor is `drums-ui`". The iPad drum UI actually lives in `guitar-ui/src/tablet/drums.rs` (1170 lines). (inferred: superseded) |
| synth-ui | Same: root members + line 80, `boundaries.toml:127`; no dependents, no `synth_ui::` refs. `signal/rigs/synth` description names it as its editor. |

#### Gestures and shortcuts (from handler greps)

| Crate | Handlers (counts) | Gestures | Keys |
|---|---|---|---|
| audio-settings | onclick 10 | clicks/pickers | none |
| drums-ui | onclick 5, oninput 2, onchange 3 | sliders, buttons | none |
| grid-ui | onclick 24, onmousedown 8, onmousemove 2, onwheel 1, onkeydown 4, oncontextmenu 2 | `InteractionMode`: Pan, **BlockDrag** (drag-drop a block to a cell), **GroupDrag** (module drag; Shift held changes drop; target SwapWith/MoveDelta), **WireDraft** (draw a cable); wheel = pan, Shift+wheel = horizontal pan, Ctrl/Cmd+wheel = zoom 0.1–3x around cursor; right-click context menu; block picker; minimap | Space = toggle bypass of selected block/module; Esc closes picker/menu; Enter in context menu |
| guitar-ui | onclick 363, ondoubleclick 7, onpointerdown 31, onpointermove 11, onkeydown 18, oncontextmenu 13, oninput 19 | knob/macro drag (Shift = fine x0.1), double-click macro = reset, PHONES double-click = unity; footswitch tap / **hold layer** (row 2 = hold functions; stepping jobs: tap next, hold previous); preset step ‹ ›; library double-click to load; frame surfaces get `fine: shift`, `option: alt` (frame_surface.rs:393) | Cmd/Ctrl+P command palette; Cmd/Ctrl+L library; everything else via user keymap (`keymap.styx`, "ctrl+shift+x" combos, ctrl≡meta) → rig actions (remote.rs ~375-440); macro bar arrows ±0.01 (Shift ±0.002), Delete/Backspace; palette/library arrows, Enter, Esc |
| keys | onclick 5, onpointerdown 1 | clicks | none |
| keys-ui | onclick 34, ondoubleclick 3, onpointerdown 9, onpointermove 5 | knob/fader drag; double-click engine/layer = zoom into it (control.rs:643, 976) | Enter (perform rename) |
| perform-ui | onclick 71, onpointerdown 5, onkeydown 3, oninput 6 | menus, search | Enter/Esc in menus, Esc in search |
| shell | onclick 15, onpointerdown 3 | tabs, toggles | none |
| synth-ui | onclick 12, onpointerdown 8, onpointermove 1, oninput 5 | knob drag | none |
| tone3000 | onclick 13, onkeydown 1, oninput 1 | search, download tap | Enter = search |
| widgets | onclick 42, ondoubleclick 1, onpointerdown 11, onpointermove 3, onwheel 1, onkeydown 6 | Knob: vertical drag via window-wide drag bus, wheel ±0.02, **double-click resets to 0.5 midpoint** ("no default plumbed yet", knob.rs:200); no fine modifier in the shared knob | Esc/Enter/arrows in picker, popup, preset tree, sound browser |
| browser, grid, link, macros, setlist, status, switches | 0 | none (wrappers) | none |

#### What they draw (short)

| Crate | Draws |
|---|---|
| grid-ui | module containers, block cells, cables, ports, empty cells, minimap, block picker, inspector |
| guitar-ui | Control view, Perform 5x2 footswitch grid, macro bar, setlist/preset/module sidebars, library picker, palette, settings, meters, indicators, frame faces of blocks (rig_faces), comp/EQ editors (Vello), tablet layout (topbar, routing canvas on GPU, browser, setup, FX row, switches, macros, drums pads, splash), phone layout |
| keys-ui | engine rack, layer view, macro panel, routing, MIDI light, graphs, faders, meters |
| perform-ui | Preset/Profile/Setlist sidebars, song/set panels, menus, search |
| widgets | 270° knob, arcs, piano, pickers, popups, preset tree, sound browser, switches |
| shell | the iPad rig frame chrome |
| tone3000 | capture search/browse UI, account sign-in |

#### guitar-ui file classification (39,153 lines incl. 681 in examples)

| Class | Files | Lines |
|---|---|---|
| Drawing/styling | theme, icons, fx_viz, tablet/tokens, meters, indicators, face_chrome, eq_vello, time_face, preset_look, comp_surface, frame_surface, rig_faces, tablet/splash, tablet/routing_canvas | 6,785 |
| Behaviour (state, writes) | state, param_writer, wire_param, stable | 807 |
| Wiring/layout shells | lib, grid, tablet/dock_panels, tablet/mod, remote | 2,576 |
| Mixed screens (draw + behaviour inline, rsx with inline `style:`) | control (3964), tablet/browser (2703), library (2528), macro_bar (2012), tablet/setup (1887), tablet/routing_canvas excluded, perform (1705), phone (1479), module_sidebar (1292), setlist_bar (1188), tablet/drums (1170), phone_browser (1040), kit, sidebars, palette, settings, part_menu, preset_bar, chain, phone_audio, tablet/{edit,captures,player,tones,topbar,routing,macros,switches,fx_row} | ~28,300 |
| Examples | viz_gallery, rig_shot | 681 |

(inferred) The mixed screens dominate: behaviour (event handlers, rig calls) is inline with rsx; e.g. `style:` counts control.rs 171, library.rs 105, perform.rs 64.

### Part 2: lighting views (`crates/studio-connect/views/lighting/*`)

| Dir | Package | Lines | Tests | What | Users |
|---|---|---|---|---|---|
| live-ui | ignition-live-ui | 9,469 | 69 | Live/Program/Library views as a library (desktop Blitz + wasm): cuelist, faders, desk, patch, fixtures, cameras, operators, library; components `send` Commands and read `Playhead` | **none** (only root members/workspace dep and `boundaries.toml:100`); Cargo.toml says `ignition-live-web` mounts it, but no such crate exists in the tree; `viz/src/patch_edit.rs:119` keeps "a near-copy of `ignition_live_ui::PatchEdit` on purpose" |
| pane | ignition-pane | 7,344 | 12 | Architect extension "Lighting": the show in 3D as a pane, a process view drawn by the `ignition` program, follows Studio playback; also programming actions; bin `program` (`ignition-program IGNITION_SONG_LIST ...` from a shell) | apps/studio |
| viz | ignition-viz | 35,901 | 267 | Bevy 3D stage visualiser + venue/DMX plumbing | studio-engine/lighting/ignition, lighting/pane |
| vendor/bevy_pbr | bevy_pbr | 41,215 | 4 | Vendored Bevy `bevy_pbr` with 2 patches, put in via root `[patch."https://github.com/bevyengine/bevy"]` (Cargo.toml:1515-1519) | (via patch) |

live-ui test files: lib 6, desk 3, live 8, panes 5, pointer 2, cameras 4, faders 11, cuelist 4, patch 13, operators 4, program 1, library 6, fixtures 2.
pane test files: session 1, ext 2, lib 2, program/tests 4, cues 3.

#### viz

- Renders: venue (extracted venue JSON), fixtures spawned from GDTF/OFL profiles (geometry, meshes, gobos), analytic beams, haze/volumetric fog, screen canvases with video (HAP default; h.264/WebM behind `ffmpeg`), props/people, environment, gizmos, picking, overlays, cameras (named views). Optional `solari` raytracing spike.
- Inputs: **live DMX over sACN (E1.31, multicast per universe) and Art-Net (port 6454)** (`src/dmx.rs`); or its own playback: `show` plays a cuelist (`--cuelist data/songs/x.json --bpm`); renders dark with no console. Embedded mode (`embedded.rs`): host owns window + wgpu device, Bevy renders into a texture on it (wgpu 30 shared with Architect); host feeds universes and pointer input. Session link is through pane/ignition (inferred), not viz itself.
- Bins: `viz` (only `[[bin]]`; windowed, `--snapshot`, `--export mp4`), plus `src/bin/igcheck.rs` (is the set playable in this room) and `aimwash.rs` (re-aim washes at face height).
- Tests: 267 = 237 in `src/` + 30 in `tests/`.

| tests/ file | n | src file | n | src file | n |
|---|---|---|---|---|---|
| venue_round_trip | 7 | video/mod | 18 | haze | 8 |
| spatial_selection | 4 | gdtf_geometry | 17 | beams | 9 |
| venue_files | 3 | show | 17 | patch_edit | 7 |
| gdtf_generated | 3 | camera | 15 | venue_layer | 7 |
| dmx_loopback | 2 | fixture_profile | 13 | dmx | 7 |
| gdtf_coverage | 2 | venue | 12 | gobo | 7 |
| benchmark_cue | 2 | canvas | 12 | gdtf_assets | 6 |
| room138_patch | 2 | app | 11 | gdtf_import | 5 |
| clamp_at_output | 1 | spawn | 11 | picking | 5 |
| preview_aims | 1 | channel_map | 5 | budget, environment, fixture_library | 4 each |
| library_cooks | 1 | gizmos, num, canvas_material, ofl_import, view, video/hap, output, overlay, video/export | 3 each | props | 2 |
| embedded_resize | 1 | preview, playback, video/ffmpeg, venue_watch | 1 each | | |
| figure_reveal | 1 | | | | |

#### bevy_pbr patch (FTS-PATCH.md)

Bevy `main` at `948cc8270` (workspace pin) + 2 commits in `patches/`, both in volumetric fog (to be removed when the analytic beam renderer replaces fog):
1. `src/render/light.rs`: a point/spot light can be volumetric without a shadow map (upstream ties VOLUMETRIC flag to shadow maps; budget allows 12 maps, rigs have ~60 emitters).
2. `volumetric_fog.wesl`: inverse-square distance clamped to light radius (no singularity at the fixture).
Stands in for a not-yet-existing `FastTrackStudios/bevy` fork. Froxel volumetrics from the old 0.19.1 fork were dropped (`IGNITION_FROXEL` ignored).

### Part 3: Frame

#### Docs vs reality

- `docs/frame.md` is **stale**: says Studio consumes `frame` as a git dep by `rev` from FastTrackStudios/frame and carried a copy only 2026-10-12..11-17, and that `frame-architect` is not a dependency. At 6985ad98f, root `Cargo.toml:72` is `frame = {path = "crates/studio-core/frame/frame"}`, and frame, frame-architect, frame-doc, frame-cli, frame-mcp, frame-editor, frame-view are all workspace members (imported from frame `main` in the Nov 2026 monorepo migration; `docs/MONOREPO-MIGRATION.md`). Its paths (`features/ui/plugin-faces`, `session-ui`) are pre-monorepo.
- `docs/frame-themes.md`: plan/status for drawing arrangement, TCP and mixer from runtime-swappable frame theme documents; mixer strip themed (2026-10-02), rails/TCP/arrangement still native; performance gate.
- `docs/imported/frame/`: frame repo's README, AGENTS, docs, devenv, justfile, workspace Cargo.toml (reference).
- frame-editor and frame-view (plugin-ui) declare frame by `path = "../../../studio-core/..."` instead of `workspace = true` (against AGENTS.md rule).

#### (a) frame modules (`crates/studio-core/frame/frame/src`), code lines = non-blank, non-`//` lines

| Module | Files | Code lines | What |
|---|---|---|---|
| surface | 103 | 38,468 | Control surfaces: protocol (catalog, params, slots, bindings), runtime, widgets (`Builder`), kit (draw/place/materials/motion) |
| render | 32 (+14 shaders) | 14,931 | Scene → paint → Vello / SVG; WGSL effects stage (feature `render`) |
| embed | 13 | 5,047 | Surfaces embedded in a host's strip; CPU rasteriser (feature `embed`) |
| document | 16 | 4,500 | Document model + ops (proto), text markup, IO, bundles, Loro CRDT |
| theme | 15 | 4,078 | Theme expression language, runtime (`Theme`, `Value`, `Schema`), host (`ThemeHost`) |
| figma | 20 | 2,612 | Figma REST client, model, importer |
| motion | 6 | 2,151 | Animation timelines and runtime |
| design | 5 | 2,117 | Lint + the AI editing/tool session |
| feed | 15 | 1,861 | Live values: protocol, in-memory feeds, DSP meters |
| live | 2 | 968 | A surface live inside a host renderer (`LiveSurface`, feature `live`) |
| lib.rs | 1 | 13 | |
| **total src** | | ~76,700 | |

Others: frame/tests 810 (2 files), frame/examples 529; frame-architect 2,384 (SurfaceEngine vox service, mock/remote engines, libraries, theme); frame-doc 2,375 (convert, data, keys); xtask/frame-cli 9,817 (19 files: render_surface, render_png/svg, export_markup, diffs, mock_engine…); xtask/frame-mcp 346. Whole `studio-core/frame` tree ~96.7k lines of `.rs` (all lines).

#### (b) frame items used by dependents (counts = textual `frame::` path occurrences)

| Dependent | Features | Refs (files) | Items |
|---|---|---|---|
| daw-view-kit | host-scene, live, theme | 4 (3) + 2 brace imports | `theme::runtime::{AnyRender, Canvas, TextAlign, TextRun, Fields, Rgba, Schema, Theme, Value, layer}` |
| daw-theme | theme | 6 (4) | `theme::runtime::{Theme x3, Rgba, Value, Schema, layer}`, `document::proto::NodeKind` |
| daw-view-tools | host-scene, live, theme | 4 (3) | `theme::runtime::Theme(::from_markup)`, `live::{LiveSurface::open, face_paths}` |
| arrangement-view | host-scene, live, theme | 1 (1) | `theme::runtime::Theme` |
| midi-editor (views/midi/view) | host-scene, live, theme | 6 (1) | `theme::runtime::{Value (text, color), Rgba}` |
| mixer-view | host-scene, live, theme | 46 (6) | `theme::runtime::{Value::{Bool 15, text 8, Color 3, Num 2, truthy}, Theme 8, Rgba::from_rgba8 3}`, `live::{LiveSurface 3, Modifiers 2, face_paths}` |
| guitar-ui | host-scene, live | 9 (2) | `live::{LiveSurface x5 (incl. open), face_paths 2, Modifiers 2}` |
| frame-editor | theme (+embed dev) + frame-doc | 15 (6) | `theme::host::{ThemeHost, ThemeError}`, `theme::runtime::{Schema, Theme, Diagnostic}`, `document::proto::{Node, NodeKind, NodeId, Scene, Size, Color, Emission}`, `document::text::{parse, print}`, `surface::proto::{Binding, Control, ControlKind, Slot, SlotRole}` |
| frame-view | embed (no default) | 10 (6) | `embed::{Canvas, Pointer, Button, Modifiers, DocumentView, Embed, EmbedHost, EngineCall}`, `surface::runtime::Surface`, `surface::proto::{Catalog, EntryId, FeedKind, ParamAddr, ParamInfo, ParamValue, Range, Source, StreamFrame, StreamInfo, Unit}`, `document::text::parse`, `document::proto::model::Scene` |
| plugin-faces | io, render, runtime (dev: anyrender, design) | 1,266 (156 files), 144 distinct paths | by module: `document::proto` 489, `surface::kit` 344, `surface::proto` 275, `surface::widgets` 155 (`Builder` 150), `render::font_book` 1, `motion::runtime` 1, `document::io` 1. Top: `CornerRadii::uniform` 89, `NodeId` 83, `proto::motion` 52, `kit::draw` 34, `ParamInfo` 32, `Stroke` 58, `Range::linear` 27, `Scene` 22, `kit::place` 21, `materials::light::edge` 18, `TOUCH_MIN` 18 |

Summary: the DAW views use only `theme::runtime` (Theme/Value/Rgba/Schema/AnyRender canvas) and `live::LiveSurface`; plugin-faces is the one heavy user (document proto + surface kit/widgets); frame-editor/frame-view use theme host, embed and surface proto. Nothing outside frame's own tools uses frame-architect; frame-doc is used only by frame-editor.

#### (c) FastTrackStudios/frame vs studio's copy

- Separate repo exists: local clone `/Volumes/dev-drive/wt/frame-devenv`, origin `github.com/FastTrackStudios/frame`, on branch `chore/fleet-devenv` at `477840d` (2026-11-17, devenv shell only: 8 files, +87/-29 vs main). Local `main`/`origin/main` = `1f6311a` (2026-11-03, ThemeHost and live theme editor, #35).
- Tags: `archive/main-2026-03` (7975939, 2026-03-17), `v0.1.0` (88ade28, 2026-09-28), `v0.1.1` (5c4f53e, 2026-09-28), `v0.2.0` (95c5f99, 2026-11-01).
- `diff -rq` (frame-devenv vs studio):

| Crate | devenv files | studio files | Result |
|---|---|---|---|
| frame | 689 | 650 | 1 file differs (`src/embed/cpu.rs`); devenv only: `tools/` (39 files: cli, desktop, library-server, mcp) |
| frame-architect | 13 | 13 | only Cargo.toml (studio adds tokio `features=["full"]`) |
| frame-doc | 9 | 9 | only Cargo.toml (plugin-faces path; fontique `std`) |
| frame-editor / frame-view | (in crates/) | (in plugin-ui/) | Cargo.toml + `frame-view/src/bin/frame-surface.rs` differ |

- `cpu.rs`: studio's ports the CPU rasteriser to vello_cpu 0.3 (`PixmapMut`, `render_with`, `RasterizerSettings`); studio commit `0ba7fe57f` (2026-11-17, "the CPU rasteriser on vello_cpu 0.3, as Studio had it"). **Studio's copy is newer** (frame main + that fix + manifest tweaks); repo's only newer bit is the devenv branch (build infra). Repo tools moved to `xtask/frame-cli` and `xtask/frame-mcp` in studio; `frame-desktop` and `frame-library-server` were not brought over (no Cargo.toml in studio names them).

