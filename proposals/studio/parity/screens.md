# Parity: screens, control, adapters, Frame (draft, in progress)

Slice: `crates/studio-connect/` except `plugin-ui`, `crates/studio-engine/adapters`, `crates/studio-core/frame`, and `xtask/{frame-cli,frame-mcp,workflows,devtools,clap-host,session-reaper,kit-sheet,plugins}` of FastTrackStudios/studio at `6985ad98f9e3d481be7f26eb446b625ecda7abb1` (read from a detached worktree at that commit).

Draft: the crate table is final for counts; placements and the feature table are being filled in.

## 1. Crates

| # | old crate path (package) | code | test | #tests | what it is | where it goes | verdict |
|---|---|---|---|---|---|---|---|
| 1 | `crates/studio-connect/views/arrangement/extension` (studio-arrangement) | 425 | 613 | 5 | Arrangement as an Architect extension process (pane host) | apps/studio-screens (registration) | rewrite |
| 2 | `crates/studio-connect/views/arrangement/view` (arrangement-view) | 21057 | 1215 | 32 | The arrangement: scene, widget, editing, ruler, automation lanes, Organize tools | features/project/timeline/timeline-view (+ items/audio/audio-item-lane, items/shared/item-lane) | rewrite, old open |
| 3 | `crates/studio-connect/views/chart/editor-keyflow` (editor-keyflow) | 1156 | 782 | 44 | .kf fences to SVG + highlighting/diagnostics in the code editor | features/music/chord-charts/chord-chart-view | port |
| 4 | `crates/studio-connect/views/chart/extension` (keyflow-extension) | 3825 | 653 | 33 | Keyflow chart in a pane (extension process) | apps/studio-screens (registration) + chord-chart-view | rewrite |
| 5 | `crates/studio-connect/views/chart/keyflow-ui` (keyflow-ui) | 5080 | 928 | 23 | Chart editing components | features/music/chord-charts/chord-chart-view | rewrite, old open |
| 6 | `crates/studio-connect/views/lighting/live-ui` (ignition-live-ui) | 5435 | 1564 | 69 | Ignition live/programmer UI components | features/lighting/shows/lighting-programmer | rewrite (no users today) |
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
| 20 | `crates/studio-connect/views/rig/drums-ui` (drums-ui) | 610 | 0 | 0 | Drum rig editor | features/instruments/drums/drums-face (to add) | rewrite (no users today) |
| 21 | `crates/studio-connect/views/rig/grid` (studio-rig-grid) | 71 | 21 | 1 | Rig DSP grid pane (wraps guitar-ui) | features/instruments/shared/rig-view | rewrite |
| 22 | `crates/studio-connect/views/rig/grid-ui` (signal-grid-ui) | 3780 | 0 | 0 | Signal grid UI components | features/instruments/shared/rig-view | rewrite |
| 23 | `crates/studio-connect/views/rig/guitar-ui` (guitar-ui) | 32657 | 518 | 0 | Guitar/bass rig editors (Dioxus/Blitz/Vello) | features/instruments/shared/rig-view + amp-sim face | rewrite, old open |
| 24 | `crates/studio-connect/views/rig/keys` (studio-keys) | 338 | 19 | 1 | Keys rig panes | features/instruments/keys/keys-face | rewrite |
| 25 | `crates/studio-connect/views/rig/keys-ui` (keys-ui) | 5196 | 0 | 0 | Keys rig editor | features/instruments/keys/keys-face | rewrite |
| 26 | `crates/studio-connect/views/rig/link` (studio-rig-link) | 427 | 15 | 1 | Rig view extensions' shared link to the rig engine (vox) | apps/studio (wiring) | rewrite |
| 27 | `crates/studio-connect/views/rig/macros` (studio-rig-macros) | 29 | 0 | 0 | Macro bar pane (29 lines) | features/instruments/shared/rig-view | rewrite |
| 28 | `crates/studio-connect/views/rig/perform-ui` (signal-rig-perform-ui) | 5036 | 0 | 0 | Rig perform screen components | features/instruments/shared/rig-view | rewrite |
| 29 | `crates/studio-connect/views/rig/setlist` (studio-rig-setlist) | 29 | 0 | 0 | Rig sidebar: setlist/songs/sections (29 lines) | not in this repository (app-shell: setlists) | not in repo |
| 30 | `crates/studio-connect/views/rig/shell` (signal-rig-shell) | 490 | 0 | 0 | Rig shell chrome components | features/instruments/shared/rig-view | rewrite |
| 31 | `crates/studio-connect/views/rig/status` (studio-rig-status) | 43 | 0 | 0 | Rig status bar pane (43 lines) | features/instruments/shared/rig-view | rewrite |
| 32 | `crates/studio-connect/views/rig/switches` (studio-rig-switches) | 29 | 0 | 0 | Footswitch scenes pane (29 lines) | features/instruments/shared/rig-view | rewrite |
| 33 | `crates/studio-connect/views/rig/synth-ui` (synth-ui) | 1902 | 0 | 0 | Synth rig editor | features/instruments/synth/synth-face | rewrite (no users today) |
| 34 | `crates/studio-connect/views/rig/tone3000` (signal-tone3000) | 2549 | 270 | 0 | TONE3000 client, sign-in and browser UI | features/instruments/neural-amps (to add) | port |
| 35 | `crates/studio-connect/views/rig/widgets` (signal-widgets) | 3389 | 0 | 0 | Blitz-safe rig widgets: knob, arcs, piano | ui/kit | port into kit |
| 36 | `crates/studio-connect/kit/audio-controls` (audio-controls) | 6894 | 0 | 0 | Audio parameter widgets (knobs, faders, meters) | ui/kit | port into kit |
| 37 | `crates/studio-connect/kit/daw-ui` (daw-ui) | 26770 | 3267 | 0 | DAW views: mixer, track panel, arrangement, FX browser, theme | split: ui/kit, timeline-view, mixer-view, fx-view | rewrite, old open |
| 38 | `crates/studio-connect/kit/daw-view-kit` (daw-view-kit) | 13313 | 725 | 28 | What DAW views draw with: track panel, rails, rulers, mouse map, overlays, tokens | split: ui/kit, items/shared/item-lane, timeline-view | rewrite, old open |
| 39 | `crates/studio-connect/kit/dock` (dock) | 6950 | 538 | 19 | Dock tree model ops + Dioxus dock host | not in this repository (app-shell: dock) | not in repo |
| 40 | `crates/studio-connect/kit/midi-ui` (midi-ui) | 41 | 0 | 0 | MIDI monitor panel (41 lines) | features/engine/devices (midi-device view) | rewrite |
| 41 | `crates/studio-connect/kit/panels` (studio-panels) | 9063 | 98 | 5 | App panels: shell bars, chart, lyrics, performer, transport bar, setlist navigator, collab | split: transport-bar, chord-chart-view, lyrics-view, navigator; shell parts: app-shell | rewrite |
| 42 | `crates/studio-connect/kit/studio-shell` (studio-shell) | 3068 | 1504 | 46 | Log ring, crash/flight log, self-update, layout prefs | not in this repository (app-shell); log ring -> session/telemetry | not in repo |
| 43 | `crates/studio-connect/kit/studio-ui` (studio-ui) | 3521 | 71 | 3 | Presentation components: progress, lyrics, mixer, transport, chart editor, performance layout | split: transport-bar, navigator, lyrics-view, chord-chart-view | rewrite |
| 44 | `crates/studio-connect/kit/timeline` (timeline) | 3129 | 1104 | 77 | Pure time-editing core: grid, razor areas, view gestures, glyphs | features/project/timeline/timeline-view (gesture module) | port |
| 45 | `crates/studio-connect/kit/transport-ui` (transport-ui) | 885 | 0 | 0 | Song progress bar + transport controls | features/project/transport/transport-bar | port |
| 46 | `crates/studio-connect/features/keybinds` (keybinds) | 2294 | 20 | 2 | Keybind files (styx/REAPER), profiles, defaults, which-key | features/control/key-bindings | port |
| 47 | `crates/studio-connect/features/library` (library) | 7174 | 710 | 19 | Songs, arrangements, setlists, albums, projects, rigs | not in this repository (app-shell: setlists, songs) | not in repo |
| 48 | `crates/studio-connect/features/patch-list` (patch-list) | 838 | 0 | 0 | An album's inputs by performer via a studio profile | not in this repository (app-shell: songs/albums) (inferred) | not in repo |
| 49 | `crates/studio-connect/features/studio-views` (studio-views) | 386 | 358 | 14 | Views toolbar extension | apps/studio | rewrite |
| 50 | `crates/studio-connect/mcp` (studio-mcp) | 3722 | 1792 | 75 | studio-mcp: stdio MCP on the app's control socket | apps/studio-mcp | port (names are a contract) |
| 51 | `crates/studio-connect/theme/daw-theme` (daw-theme) | 2003 | 570 | 29 | DAW views' theme spec: tokens, parts, packs, live reload | ui/kit (part vocabulary); packs -> Frame themes | rewrite |
| 52 | `crates/studio-connect/theme/themer` (themer) | 2199 | 0 | 0 | Theme editor (fts-themer) | not in this repository (frame) (inferred) | not in repo |
| 53 | `crates/studio-connect/tools/daw-view-tools` (daw-view-tools) | 4946 | 190 | 8 | Golden session, theme gallery, frame-cost bench | tests of ui/kit + timeline-view + mixer-view; PERF baselines | rewrite as tests |
| 54 | `crates/studio-connect/client/engine-client` (engine-client) | 49 | 0 | 0 | Window side of the engine link (49 lines) | apps/studio (session/carriers) | rewrite |
| 55 | `crates/studio-engine/adapters/ableton` (ableton) | 9538 | 547 | 12 | Ableton .als read/write | features/project/import/ableton (to add) | port |
| 56 | `crates/studio-engine/adapters/control-surfaces` (control-surfaces) | 3599 | 239 | 0 | Mackie Control / X-Touch | features/control/control-surfaces | port (no users today) |
| 57 | `crates/studio-engine/adapters/daw-actions` (daw-actions) | 723 | 0 | 0 | Actions over daw-reaper + music-catalog | not ported (REAPER) | not ported |
| 58 | `crates/studio-engine/adapters/dynamic-template` (dynamic-template) | 17944 | 55 | 2 | Organise a project by its tracks' names | features/project/track-templates (to add) | port |
| 59 | `crates/studio-engine/adapters/interchange` (interchange) | 5266 | 430 | 16 | AAF and DAWproject | features/project/import/dawproject (+ aaf) | port |
| 60 | `crates/studio-engine/adapters/logic` (logic) | 1005 | 0 | 0 | Logic .logicx read | features/project/import/logic (to add) | port |
| 61 | `crates/studio-engine/adapters/protools` (protools) | 6116 | 4964 | 0 | Pro Tools .ptx read/write | features/project/import/protools (to add) | port |
| 62 | `crates/studio-engine/adapters/reaper/adapters/daw-audio-sync` (daw-audio-sync) | 1066 | 0 | 0 | REAPER audio hook clock sync | not ported (REAPER) | not ported |
| 63 | `crates/studio-engine/adapters/reaper/adapters/daw-bridge` (daw-bridge) | 1302 | 0 | 0 | REAPER bridge | not ported (REAPER) | not ported |
| 64 | `crates/studio-engine/adapters/reaper/adapters/daw-extension-runtime` (daw-extension-runtime) | 179 | 0 | 0 | REAPER extension runtime | not ported (REAPER) | not ported |
| 65 | `crates/studio-engine/adapters/reaper/adapters/daw-reaper` (daw-reaper) | 21500 | 2079 | 0 | daw over REAPER | not ported (REAPER) | not ported |
| 66 | `crates/studio-engine/adapters/reaper/adapters/daw-reaper/xtask` (daw-reaper-xtask) | 114 | 0 | 0 | REAPER test runner | not ported (REAPER) | not ported |
| 67 | `crates/studio-engine/adapters/reaper/adapters/dynamic-template-extension` (dynamic-template-extension) | 15 | 0 | 0 | Inactive SHM guest (15 lines) | not ported (dead: "currently inactive") | not ported |
| 68 | `crates/studio-engine/adapters/reaper/adapters/fts-icons` (fts-icons) | 926 | 0 | 0 | REAPER toolbar icon generator | not ported (REAPER) | not ported |
| 69 | `crates/studio-engine/adapters/reaper/adapters/reaper-config` (reaper-config) | 6919 | 0 | 0 | reaper.ini typed mappings | not ported (REAPER) | not ported |
| 70 | `crates/studio-engine/adapters/reaper/adapters/reaper-dioxus` (reaper-dioxus) | 3313 | 0 | 0 | Dioxus overlays in REAPER | not ported (REAPER) | not ported |
| 71 | `crates/studio-engine/adapters/reaper/adapters/reaper-embed` (reaper-embed) | 1399 | 0 | 0 | Vello overlay windows in REAPER | not ported (REAPER) | not ported |
| 72 | `crates/studio-engine/adapters/reaper/adapters/reaper-hwnd` (reaper-hwnd) | 1528 | 0 | 0 | REAPER HWND helpers | not ported (REAPER) | not ported |
| 73 | `crates/studio-engine/adapters/reaper/adapters/reaper-input` (reaper-input) | 26235 | 0 | 0 | REAPER input runtime | not ported (REAPER; no users) | not ported |
| 74 | `crates/studio-engine/adapters/reaper/adapters/reaper-input-config` (reaper-input-config) | 91 | 0 | 0 | Keybind profiles as bytes | not ported (no users) | not ported |
| 75 | `crates/studio-engine/adapters/reaper/adapters/reaper-kbd` (reaper-kbd) | 700 | 0 | 0 | REAPER .kbd parser | features/control/key-bindings (import) or not ported | not ported (see note) |
| 76 | `crates/studio-engine/adapters/reaper/adapters/reaper-launcher` (reaper-launcher) | 881 | 0 | 0 | Launches REAPER | not ported (REAPER) | not ported |
| 77 | `crates/studio-engine/adapters/reaper/adapters/signal-extension` (signal-extension) | 1457 | 0 | 0 | Signal REAPER extension | not ported (REAPER) | not ported |
| 78 | `crates/studio-engine/adapters/reaper/adapters/signal-reaper-controller` (signal-reaper-controller) | 877 | 0 | 0 | CLAP controller for REAPER tracks | not ported (REAPER) | not ported |
| 79 | `crates/studio-engine/adapters/reaper/adapters/swell-ui` (swell-ui) | 2104 | 0 | 0 | SWELL wrappers | not ported (REAPER) | not ported |
| 80 | `crates/studio-engine/adapters/reaper/adapters/tests/daw-perf-test` (daw-perf-test) | 672 | 0 | 0 | REAPER RPC benchmark | not ported (REAPER) | not ported |
| 81 | `crates/studio-engine/adapters/reaper/dawfile-reaper` (dawfile-reaper) | 20899 | 341 | 13 | RPP/RPPXML parser and writer | features/project/import/rpp | port |
| 82 | `crates/studio-engine/adapters/reaper/studio/daw-reaper-dioxus-ext` (daw-reaper-dioxus-ext) | 327 | 0 | 0 | REAPER Dioxus service cdylib | not ported (REAPER) | not ported |
| 83 | `crates/studio-engine/adapters/reaper/studio/tests/daw-reaper-dioxus-ext-test` (daw-reaper-dioxus-ext-test) | 46 | 0 | 0 | REAPER visual test cdylib | not ported (REAPER) | not ported |
| 84 | `crates/studio-engine/adapters/studio` (studio) | 7172 | 1117 | 25 | The `daw` facade crate + daw CLI + REAPER test harness | split: rpp/import parts -> project/import; CLI -> apps/studio-mcp; rest not ported | rewrite / not ported |
| 85 | `crates/studio-core/frame/frame` (frame) | 76744 | 1341 | 26 | Frame: documents, surfaces, motion, themes, render, Figma | not in this repository (frame) | not in repo |
| 86 | `crates/studio-core/frame/frame-architect` (frame-architect) | 2038 | 346 | 5 | Frame on architect: SurfaceEngine vox service | not in this repository (frame) | not in repo |
| 87 | `crates/studio-core/frame/frame-doc` (frame-doc) | 1748 | 627 | 10 | Frame document layer on figcraft | not in this repository (frame) | not in repo |
| 88 | `xtask/frame-cli` (frame-cli) | 9817 | 0 | 0 | Frame CLI: import, render, diff | not in this repository (frame) | not in repo |
| 89 | `xtask/frame-mcp` (frame-mcp) | 346 | 0 | 0 | Frame MCP server | not in this repository (frame) | not in repo |
| 90 | `xtask/workflows` (xtask-workflows) | 2943 | 105 | 3 | Generates .github/workflows from Rust | step 0 CI (new skeleton) | new skeleton |
| 91 | `xtask/devtools` (fts-devtools) | 169 | 0 | 0 | REAPER extension install, symlinks | not ported (REAPER) | not ported |
| 92 | `xtask/clap-host` (fts-clap-host) | 365 | 0 | 0 | Open a CLAP plugin's GUI in a window (macOS) | features/engine/plugin-hosting (dev tool) | rewrite |
| 93 | `xtask/session-reaper` (session-reaper-xtask) | 79 | 0 | 0 | REAPER session test runner | not ported (REAPER) | not ported |
| 94 | `xtask/kit-sheet` (kit-sheet) | 0 | 0 | 0 | Contact sheets of controls (0 code lines) | not ported (dead: empty src) | not ported |
| 95 | `xtask/plugins` (fts-plugin-xtask) | 3 | 0 | 0 | Plug-in bundler wrapper (3 lines) | apps/fx-plugins tooling | port |
| | **sum of rows** | **550323** | **42306** | **997** | | | |
