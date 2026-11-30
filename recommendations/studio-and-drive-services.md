# Service lists: Studio and Drive

Applies [service crates](../guides/service-crates.md) to both repos. Read on 2026-11-30 from Studio `origin/main` `6985ad98f9` (266 packages) and Drive `main` `3587ab0` (20 packages). Dependent counts come from `cargo metadata` over normal dependencies, **optional ones included**, so they're upper bounds (the same method the MOJO thread used).

## Studio

### What's there

Studio already has the right three groups, enforced by `just boundaries`: `studio-core` (shared contracts and formats), `studio-connect` (UI, which talks to the engine over a protocol and never links it) and `studio-engine`. It also already has about 100 service traits (`#[architect::rpc]`). The problems are how those traits are grouped and how they're consumed.

1. **One facade carries the engine everywhere.** `daw` has 50 direct dependents and an optional `standalone` feature that pulls in `daw-standalone`, the engine. Engine feature crates also reach into `daw::standalone::` directly: in `engine-edit` (27 files), `engine-core` (24), `engine-mix` (16), `studio-engine` (15), `engine-runtime` (12). Through that one edge, the engine and what it pulls in (`dawfile-reaper`, `daw-clap-ext`, `stretch-pv`) count about 90 dependents each.
2. **45 services live in one crate.** `daw-proto` has 109 transitive dependents, so adding a method to any of transport, tracks, FX, windows or toolbars rebuilds all of them. It also holds UI-shell services (`WindowManager`, `WindowGeometry`, `DockHosting`, `Screensets`, `Toolbar`, `UiDialogs`) that belong on the connect side. And it depends on two engine crates (`midi`, `daw-transport-sync`).
3. **Services are consumed generically** (`<D: Tracks>` ×20, `impl Transport` ×11), because `async fn` traits aren't dyn-compatible. Generic code is compiled where the concrete type is named, which pulls engine types into feature crates.

### The service list

Contracts in `studio-core/api/` (or kept under `proto/`, split), one crate per domain, grouping the existing traits. Which trait goes where should be checked trait by trait during the split.

| Contract crate | Existing traits it takes | Implementations | Fake |
|---|---|---|---|
| `transport-api` | Transport, TransportSync, SessionClock, PositionConversion | engine, REAPER | manual-clock transport |
| `project-api` | Projects, SongFiles, DawFileOps, ResourcePaths, ExtState | engine, REAPER | in-memory project store |
| `edit-api` | Tracks, Items, Takes, Regions, Markers, Midi, StretchMarkers, TempoMap, Automation, BatchExecution | engine, REAPER | in-memory timeline |
| `mix-api` | Routing, FxChains, FxParams, Effects, PluginLoading | engine, REAPER | in-memory mixer, no audio |
| `audio-io-api` | AudioEngine, AudioSettings, AudioAccessors, Peaks, Input, RecordControlService | cpal/PipeWire engine, web worklet | silent device with buffers you can inspect |
| `midi-io-api` | LiveMidi, MidiInput, MidiOutput, MidiPorts | OS MIDI, REAPER | scripted port |
| `render-api` | bounce and `MIX_RENDER` (today in `engine-listen`) | engine, offline render worker | returns the arrangement it was given |
| `session-api` | SessionService, DocSync, DocPresence, SessionModeService | `session-sync` (Loro) | in-memory doc |
| `setlist-api` | SetlistService, SongService, ProfileService | engine-domain | in-memory |
| `library-api` | ContentLibrary, PackLibrary, SampleSpace, BrowserService, Tone3000 | disk/Drive library, Tone3000 HTTP | fixture library |
| `rig-api` | RigCore, Rig, RigPerform, DrumRig, KeysRig, SynthRig, EkitRig | Signal rigs | rig that records the calls it receives |
| `chart-api` | Charts, ChartParsers, MidiCharts, Parsers | Keyflow | fixture charts |
| `analysis-api` | rhythm, pitch, tempo and stem jobs, TakeRankingService, Guides | ONNX models (`ort`) | fixed results, **no models or `ort` to build** |
| `lighting-api` | ignition-proto's services | Ignition engine | recorded DMX frames |
| `actions-api` | ActionRegistration, EventBus, Diagnostics, Health | architect's Action List | in-memory registry |
| `shell-api` (connect side) | WindowManager, WindowGeometry, DockHosting, Screensets, Toolbar, UiDialogs | app shell | headless shell |
| `platform-api` (shared with Drive) | Clock, Spawn, FileStore, ModelStore, AccountAuth | tokio, std fs or Drive, `fts-account` | manual clock, temp dir |

`analysis-api` shows the payoff best. Anything that uses analysis results (hit editing, take ranking, tempo maps) can be tested without compiling `ort` or downloading a model.

### The engine, split by contract

The engine isn't one service. It's the implementation of several contracts that share one realtime core:

```
daw-core/               the realtime core: audio graph, scheduler, voices (plain code, no services inside)
transport-engine/       impl transport-api on daw-core          deps: transport-api, daw-core
edit-engine/            impl edit-api                           deps: edit-api, transport-api, project-api, daw-core
mix-engine/             impl mix-api                            deps: mix-api, daw-core
…
apps/studio/assembly/   Engine::start() → one daw-core, handed to each *-engine constructor
```

With this split, editing how items are stored rebuilds `edit-engine`, the assembly crate and the binaries. The question from the MOJO thread ("why did two trait methods rebuild 89 crates?") goes away, because nothing but the assembly crate depends on any `*-engine` crate.

### Not services in Studio

- **The audio graph and `AudioNode::process`** (`daw-audio-graph`): realtime, concrete or generic. The repo's realtime rules already say so.
- **DSP and effect models** (`dsp`, `dsp-core`, the `fts-model-*` crates, `stretch-*`): libraries. A `Stretcher` trait for choosing an algorithm is a plain strategy trait in `dsp-core`, used generically, not a DI service.
- **`daw-transport-sync`, `midi`'s codec, `fts-sample`**: self-contained libraries. They sit low in the graph with ~110 dependents, and that's fine, because they rarely change shape. (`midi` also defines 4 I/O services. Those move to `midi-io-api` so the codec stays a pure library.)
- **Keyflow's parser and engraver, `session-format`, `music-convention`, `color-palette`**: data and pure functions.
- **The format importers and exporters** (`dawfile-reaper`, `ableton`, musx): functions `parse(bytes) -> Project`, called by `project-engine`. Today `dawfile-reaper` has 13 direct dependents, including `engine-domain`, `engine-mix` and `ignition-daw`. It should have one.
- **The `TempoMap` service, for reading**: a tempo map is a value. Views and the score generator should get a snapshot (`daw-timeline` already does this), not make a call per lookup.
- **Telemetry** (`studio-otel`): stays as `tracing`.

### Order of work

1. **Stop new damage.** A `boundaries.toml` rule: crates marked implementation have an allow-list of dependents (assembly crates, binaries, their own tests), with the count ratcheted from today's number.
2. **Dyn twins in architect**, so `TransportRef`-style handles exist (an architect release).
3. **Split `daw-proto`** into the contract crates above. Keep `daw-proto` re-exporting them for one release so callers can move gradually.
4. **Remove `daw`'s `standalone` feature**: build `apps/studio/assembly` and move `build_in_process_daw` there.
5. **Move the engine feature crates** (`engine-edit`, `engine-mix`, …) from `daw::standalone::` to the contracts, one crate per PR, each with a fake-based test.

Steps 3 to 5 cut across many shared crates. Your notes say work like that goes to one owner with a script, not parallel agents.

## Drive

### What's there

Drive's graph is shallow and healthy: no crate has more than 10 dependents, and the pure crates (`drive-spine`, `drive-files`, `drive-rules`, `drive-proto`, `drive-sidecars`, `drive-local`) use no tokio, iroh or axum. A few seams are traits already: `drive-sync`'s `Store`, `drive-client`'s `Transport`/`Connection`, `drive-graph`'s `Index`/`Embedder`, `drive-sites`'s `Source`/`Blobs`.

The cost is in the binaries:

| Crate | Lines | Shape |
|---|---|---|
| `drive-agent` | 31,653 | **binary only, no library target.** 401 direct filesystem calls, 68 clock reads, 46 spawns. The MCP tools share a concrete `Ctx` holding the `Agent`, the rules `Engine` and a `reqwest::Client` |
| `drive-node` | 12,695 | binary |
| `drive-app` | 9,785 | binary |

Every edit to any agent module recompiles all 31.6k lines. Its tests only run inside the binary crate. And nothing can fake the filesystem, the clock or the node, so tests use real temp directories and real listeners.

### The service list

| Contract | What it covers | Implementations | Fake |
|---|---|---|---|
| `platform-api` (shared with Studio) | Clock, Spawn | tokio | manual clock |
| `drive-fs-api` | LocalFs: read, write, metadata, list, watch, the 401 direct calls | std plus `notify` | in-memory tree |
| `drive-node-api` | NodeApi: what `Ctx` does today over `reqwest` | HTTP client, in-process node | in-memory node |
| `drive-docs-api` | Space: the space's documents (tree, spine, tags) the agent edits | `drive-native` over sync | in-memory Loro docs |
| `drive-index-api` | FileIndex: each device's file index (`index_db`) and lookups across devices | on-disk index | fixture index |
| `drive-transfer-api` | fetch bytes from peers (`Transfer`, `Blobs`) | iroh (`drive-transfer`) | in-memory blobs |
| `drive-graph`'s `Embedder` (exists) | embeddings for search | ONNX | fixed vectors |
| `drive-devices-api` | Devices, Disks, Places | OS probes | fixture devices |

Then `drive-agent` becomes a thin binary over feature crates that each take a `Deps` struct of those handles: `drive-mcp` (the MCP tools, with `Ctx` becoming `McpDeps`), `drive-adopt`, `drive-rules-runner`, `drive-apps`, `drive-indexer`, plus `drive-mount` (FUSE via `fuser` and the File Provider), the edge adapter.

### Not services in Drive

- **Rule evaluation** (`drive-rules`): already pure ("the rules document, the journal, and the plan"). Keep it that way, and feed it data. The *runner* that reads the filesystem and applies plans is the part that takes services.
- **`drive-spine`, `drive-proto`, `drive-files`' tree model**: data.
- **Sidecar derivation** (thumbnails, waveform peaks): functions from bytes to bytes.
- **Markdown link and tag extraction in `drive-graph`**: pure parsing. Only the index behind it and the embedder are seams.
- **FUSE callbacks**: `fuser`'s `Filesystem` trait already is the seam. Inside a callback, call the contracts directly; don't add another layer.

### Order of work

1. **Give `drive-agent` a library target with a thin `main.rs`.** Tests can then run with `cargo test -p drive-agent --lib`. A small, mechanical first PR.
2. **Add `platform-api` and `drive-fs-api`**, and move the direct filesystem and clock calls behind them, one module per PR. The MCP tests then run on an in-memory tree.
3. **Turn `Ctx` into `McpDeps`** (handles, not concrete types) and move `mcp/` into `drive-mcp`. It's the biggest module group and the one agents change most.
4. **Split the other module groups** into feature crates the same way.

## Shared

`platform-api` (Clock, Spawn, FileStore) is used by Studio, Drive and architect itself (`Schedule`'s clock). It belongs in architect as a tiny crate with no dependencies, versioned like `tower-service`: almost never changed.
