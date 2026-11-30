#!/usr/bin/env python3
"""Generate two workspaces that do the same thing with different crate shapes.

  facade/    Studio's shape today: features use a `daw` facade whose
             `standalone` feature re-exports the engine, and call services
             through generic bounds (`<D: Transport>`).
  services/  The service-crate shape: features depend on contract crates
             only and hold `Arc<dyn …>` handles; only `assembly` names the
             engine.

Usage: generate.py OUT_DIR [N_FEATURES]. Then `measure.sh OUT_DIR`.
"""

import pathlib
import sys

out = pathlib.Path(sys.argv[1])
n = int(sys.argv[2]) if len(sys.argv) > 2 else 8


def write(path, text):
    p = out / path
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text.lstrip("\n"))


def manifest(name, deps="", extra=""):
    return f"""
[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
{deps}
{extra}
"""


def path_dep(name, extra=""):
    return f'{name} = {{ path = "../{name}"{extra} }}\n'


ENGINE_BODY = """
/// The function measure.sh edits. Private, so the edit changes no API.
fn mix_gain(n: u32) -> u32 {
    n.wrapping_mul(3) // EDIT-ME
}
"""

# ── facade ────────────────────────────────────────────────────────────────

feat_names = [f"feat{i}" for i in range(1, n + 1)]
members = ["proto", "engine", "daw", *feat_names, "app"]
write("facade/Cargo.toml", '[workspace]\nresolver = "3"\nmembers = [' + ", ".join(f'"{m}"' for m in members) + "]\n")

write("facade/proto/Cargo.toml", manifest("proto"))
write("facade/proto/src/lib.rs", """
pub trait Transport {
    fn play(&self, n: u32) -> impl Future<Output = u32>;
}
""")

write("facade/engine/Cargo.toml", manifest("engine", path_dep("proto")))
write("facade/engine/src/lib.rs", ENGINE_BODY + """
pub struct Engine;

impl proto::Transport for Engine {
    async fn play(&self, n: u32) -> u32 {
        mix_gain(n)
    }
}
""")

write("facade/daw/Cargo.toml", manifest(
    "daw",
    path_dep("proto") + 'engine = { path = "../engine", optional = true }\n',
    '[features]\nstandalone = ["dep:engine"]\n',
))
write("facade/daw/src/lib.rs", """
pub use proto::*;
#[cfg(feature = "standalone")]
pub mod standalone {
    pub use engine::Engine;
}
""")

for f in feat_names:
    write(f"facade/{f}/Cargo.toml", manifest(f, path_dep("daw", ', features = ["standalone"]')))
    write(f"facade/{f}/src/lib.rs", f"""
use daw::Transport;

/// Generic over the transport, like `<D: Tracks>` in Studio.
pub async fn run<D: Transport>(d: &D) -> u32 {{
    d.play({f[4:]}).await
}}

/// A convenience that reaches through the facade, like `daw::standalone::` in Studio.
pub fn engine() -> daw::standalone::Engine {{
    daw::standalone::Engine
}}
""")

app_deps = path_dep("daw", ', features = ["standalone"]') + "".join(path_dep(f) for f in feat_names)
write("facade/app/Cargo.toml", manifest("app", app_deps))
write("facade/app/src/main.rs", "fn main() {\n    let e = daw::standalone::Engine;\n"
      + "".join(f"    let _ = {f}::run(&e);\n    let _ = {f}::engine();\n" for f in feat_names) + "}\n")

# ── services ──────────────────────────────────────────────────────────────

members = ["transport-api", "transport-engine", "transport-fake", *feat_names, "assembly", "app"]
write("services/Cargo.toml", '[workspace]\nresolver = "3"\nmembers = [' + ", ".join(f'"{m}"' for m in members) + "]\n")

write("services/transport-api/Cargo.toml", manifest("transport-api"))
write("services/transport-api/src/lib.rs", """
use std::{future::Future, pin::Pin, sync::Arc};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Dyn-compatible: boxed futures, because `async fn` traits can't be `dyn`
/// (checked on stable 1.99.1 and nightly 2026-11-28).
pub trait Transport: Send + Sync {
    fn play(&self, n: u32) -> BoxFuture<'_, u32>;
}

pub type TransportRef = Arc<dyn Transport>;
""")

write("services/transport-engine/Cargo.toml", manifest("transport-engine", path_dep("transport-api")))
write("services/transport-engine/src/lib.rs", ENGINE_BODY + """
use transport_api::{BoxFuture, Transport};

pub struct Engine;

impl Transport for Engine {
    fn play(&self, n: u32) -> BoxFuture<'_, u32> {
        Box::pin(async move { mix_gain(n) })
    }
}
""")

write("services/transport-fake/Cargo.toml", manifest("transport-fake", path_dep("transport-api")))
write("services/transport-fake/src/lib.rs", """
use transport_api::{BoxFuture, Transport};

/// Plays back what it was given.
pub struct Fake;

impl Transport for Fake {
    fn play(&self, n: u32) -> BoxFuture<'_, u32> {
        Box::pin(async move { n })
    }
}
""")

for f in feat_names:
    write(f"services/{f}/Cargo.toml", manifest(f, path_dep("transport-api"),
                                               "[dev-dependencies]\n" + path_dep("transport-fake")))
    write(f"services/{f}/src/lib.rs", f"""
use transport_api::TransportRef;

pub struct Deps {{
    pub transport: TransportRef,
}}

pub struct Feature {{
    deps: Deps,
}}

impl Feature {{
    pub fn new(deps: Deps) -> Self {{
        Self {{ deps }}
    }}

    pub async fn run(&self) -> u32 {{
        self.deps.transport.play({f[4:]}).await
    }}
}}
""")

asm_deps = path_dep("transport-api") + path_dep("transport-engine") + "".join(path_dep(f) for f in feat_names)
write("services/assembly/Cargo.toml", manifest("assembly", asm_deps))
write("services/assembly/src/lib.rs", "use std::sync::Arc;\nuse transport_api::TransportRef;\n\n"
      "pub fn build() -> usize {\n    let transport: TransportRef = Arc::new(transport_engine::Engine);\n"
      + "".join(f"    let _{f} = {f}::Feature::new({f}::Deps {{ transport: transport.clone() }});\n" for f in feat_names)
      + f"    {n}\n}}\n")

write("services/app/Cargo.toml", manifest("app", path_dep("assembly")))
write("services/app/src/main.rs", "fn main() {\n    let _ = assembly::build();\n}\n")
