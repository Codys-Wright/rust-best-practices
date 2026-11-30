//! `cargo xtask layout`: check the crate layout from the style guide.
//!
//! Every workspace member declares its kind in its `Cargo.toml`:
//!
//! ```toml
//! [package.metadata.style]
//! kind = "contract"   # contract | impl | fake | library | assembly | ui | app | tool
//! ```
//!
//! and the check enforces, from `cargo metadata`:
//!
//! - a **contract** depends only on contracts and the external crates in
//!   `[workspace.metadata.style] contract-allow`, and its `lib.rs` has
//!   `#![no_std]` and `#![forbid(unsafe_code)]`;
//! - an **impl** or a **fake** depends on no impl, fake, assembly or app;
//! - only an **assembly** depends on an impl, and only through
//!   `[dependencies]` (an impl's own tests are inside it);
//! - a fake is used from `[dev-dependencies]`, or by an assembly;
//! - only an **app** depends on an assembly, and nothing depends on an app
//!   or a tool;
//! - a **library** depends on no impl, fake, assembly or app;
//! - a **ui** crate (shared screens) may use an assembly, and only apps use it.

use std::{collections::BTreeMap, fs, path::Path, process::{Command, ExitCode}};

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Contract,
    Impl,
    Fake,
    Library,
    Assembly,
    Ui,
    App,
    Tool,
}

impl Kind {
    fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "contract" => Kind::Contract,
            "impl" => Kind::Impl,
            "fake" => Kind::Fake,
            "library" => Kind::Library,
            "assembly" => Kind::Assembly,
            "ui" => Kind::Ui,
            "app" => Kind::App,
            "tool" => Kind::Tool,
            _ => return None,
        })
    }

    /// Kinds that only the top of the graph may depend on.
    fn is_wiring(self) -> bool {
        matches!(self, Kind::Impl | Kind::Fake | Kind::Assembly | Kind::Ui | Kind::App | Kind::Tool)
    }
}

#[derive(Debug, Clone)]
struct Crate {
    name: String,
    kind: Option<Kind>,
    /// (dependency, is a dev-dependency)
    workspace_deps: Vec<(String, bool)>,
    /// Normal dependencies from outside the workspace.
    external_deps: Vec<String>,
    /// For contracts: does lib.rs carry both attributes?
    no_std: bool,
}

/// The rules, as a pure function so they're tested without a workspace.
fn check(crates: &[Crate], contract_allow: &[String]) -> Vec<String> {
    let kinds: BTreeMap<&str, Option<Kind>> = crates.iter().map(|c| (c.name.as_str(), c.kind)).collect();
    let mut errors = Vec::new();

    for c in crates {
        let Some(kind) = c.kind else {
            errors.push(format!("{}: no `[package.metadata.style] kind`", c.name));
            continue;
        };
        if kind == Kind::Contract {
            if !c.no_std {
                errors.push(format!("{}: a contract's lib.rs needs `#![no_std]` and `#![forbid(unsafe_code)]`", c.name));
            }
            for ext in &c.external_deps {
                if !contract_allow.contains(ext) {
                    errors.push(format!("{}: a contract may not depend on `{ext}` (not in contract-allow)", c.name));
                }
            }
        }
        for (dep, dev) in &c.workspace_deps {
            let Some(Some(dep_kind)) = kinds.get(dep.as_str()).copied() else { continue };
            let edge = format!("{} ({kind:?}) -> {dep} ({dep_kind:?})", c.name);
            let allowed = match (kind, dep_kind, dev) {
                // Contracts see only contracts.
                (Kind::Contract, Kind::Contract, _) => true,
                (Kind::Contract, _, _) => false,
                // Fakes are for tests, and for an assembly that wants them.
                (_, Kind::Fake, true) => true,
                (Kind::Assembly, Kind::Fake, false) => true,
                // Only an assembly names implementations.
                (Kind::Assembly, Kind::Impl, false) => true,
                // Only an app, or the screens it shows, uses an assembly.
                (Kind::App | Kind::Ui, Kind::Assembly, _) => true,
                // Only an app uses shared screens.
                (Kind::App, Kind::Ui, _) => true,
                // Nobody else reaches the wiring kinds.
                (_, dep_kind, _) if dep_kind.is_wiring() => false,
                _ => true,
            };
            if !allowed {
                errors.push(format!("{edge}: not allowed"));
            }
        }
    }
    errors
}

fn load(root: &Path) -> Result<(Vec<Crate>, Vec<String>), String> {
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("running cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let meta: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    let names: Vec<String> = packages.iter().filter_map(|p| p["name"].as_str().map(String::from)).collect();
    let allow = meta["metadata"]["style"]["contract-allow"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();

    let crates = packages
        .iter()
        .map(|p| {
            let name = p["name"].as_str().unwrap_or_default().to_string();
            let kind = p["metadata"]["style"]["kind"].as_str().and_then(Kind::parse);
            let deps = p["dependencies"].as_array().cloned().unwrap_or_default();
            let mut workspace_deps = Vec::new();
            let mut external_deps = Vec::new();
            for d in deps {
                let dep = d["name"].as_str().unwrap_or_default().to_string();
                let dev = d["kind"].as_str() == Some("dev");
                if names.contains(&dep) {
                    workspace_deps.push((dep, dev));
                } else if d["kind"].is_null() {
                    external_deps.push(dep);
                }
            }
            let manifest = Path::new(p["manifest_path"].as_str().unwrap_or_default());
            let lib = manifest.with_file_name("src/lib.rs");
            let src = fs::read_to_string(lib).unwrap_or_default();
            let no_std = src.lines().any(|l| l.trim() == "#![no_std]") && src.lines().any(|l| l.trim() == "#![forbid(unsafe_code)]");
            Crate { name, kind, workspace_deps, external_deps, no_std }
        })
        .collect();
    Ok((crates, allow))
}

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    if task != "layout" {
        eprintln!("usage: cargo xtask layout");
        return ExitCode::from(2);
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let (crates, allow) = match load(root) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("layout: {e}");
            return ExitCode::FAILURE;
        }
    };
    let errors = check(&crates, &allow);
    if errors.is_empty() {
        println!("layout: {} crates, every dependency edge allowed", crates.len());
        ExitCode::SUCCESS
    } else {
        for e in &errors {
            eprintln!("layout: {e}");
        }
        eprintln!("layout: {} problem(s)", errors.len());
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn krate(name: &str, kind: Kind, deps: &[(&str, bool)]) -> Crate {
        Crate {
            name: name.into(),
            kind: Some(kind),
            workspace_deps: deps.iter().map(|(d, dev)| (d.to_string(), *dev)).collect(),
            external_deps: vec![],
            no_std: true,
        }
    }

    fn graph(extra: Crate) -> Vec<String> {
        let mut crates = vec![
            krate("transport", Kind::Contract, &[]),
            krate("transport-engine", Kind::Impl, &[("transport", false)]),
            krate("transport-fake", Kind::Fake, &[("transport", false)]),
            krate("assembly", Kind::Assembly, &[("transport-engine", false)]),
            krate("app", Kind::App, &[("assembly", false)]),
        ];
        crates.push(extra);
        check(&crates, &["serde".to_string()])
    }

    #[test]
    fn the_intended_layout_passes() {
        assert!(graph(krate("edit-engine", Kind::Impl, &[("transport", false), ("transport-fake", true)])).is_empty());
    }

    #[test]
    fn only_the_assembly_names_an_implementation() {
        let errors = graph(krate("edit-engine", Kind::Impl, &[("transport-engine", false)]));
        assert_eq!(errors, ["edit-engine (Impl) -> transport-engine (Impl): not allowed"]);
        // Not even from tests of another crate.
        assert_eq!(graph(krate("edit-engine", Kind::Impl, &[("transport-engine", true)])).len(), 1);
    }

    #[test]
    fn fakes_are_for_tests() {
        assert_eq!(graph(krate("edit-engine", Kind::Impl, &[("transport-fake", false)])).len(), 1);
    }

    #[test]
    fn a_contract_sees_only_contracts_and_the_allow_list() {
        assert_eq!(graph(krate("edit", Kind::Contract, &[("transport-engine", false)])).len(), 1);
        let mut c = krate("edit", Kind::Contract, &[]);
        c.external_deps = vec!["tokio".into(), "serde".into()];
        assert_eq!(graph(c), ["edit: a contract may not depend on `tokio` (not in contract-allow)"]);
    }

    #[test]
    fn a_contract_must_be_no_std() {
        let mut c = krate("edit", Kind::Contract, &[]);
        c.no_std = false;
        assert_eq!(graph(c).len(), 1);
    }

    #[test]
    fn every_crate_declares_a_kind() {
        let mut c = krate("mystery", Kind::Library, &[]);
        c.kind = None;
        assert_eq!(graph(c), ["mystery: no `[package.metadata.style] kind`"]);
    }
}
