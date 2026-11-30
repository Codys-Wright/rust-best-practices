//! `cargo xtask layout`: check the crate layout from the style guide. The
//! rules live in the shared `layout` tool (`tools/layout` in this
//! repository), so every workspace that follows the guide runs the same
//! check. `cargo xtask layout --record` records how much each crate
//! recompiles; `--rebuilds` prints it.
//!
//! `cargo xtask new <kind> <name>`: add a crate of that kind to the workspace.
//!
//! `cargo xtask conformance`: check that every implementation of a contract
//! runs the contract's promises (see `conformance.rs`).

use std::{fs, path::Path, process::ExitCode};

use layout::Kind;

mod conformance;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["layout", ..] => layout::main(root, &args[1..]),
        ["conformance"] => conformance::main(root),
        ["new", kind, name] => match new_crate(root, kind, name) {
            Ok(path) => {
                println!("new: created {path} and added it to the workspace");
                ExitCode::SUCCESS
            }
            Err(why) => {
                eprintln!("new: {why}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask layout [--record | --rebuilds]\n       cargo xtask conformance\n       cargo xtask new <contract|impl|fake|library> <name>");
            ExitCode::from(2)
        }
    }
}

// ── new ──────────────────────────────────────────────────────────────────

/// The files of a new crate of `kind`: its manifest and its `lib.rs`.
fn crate_files(kind: Kind, name: &str) -> (String, String) {
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition.workspace = true\npublish.workspace = true\ndescription = \"\"\n\n[package.metadata.style]\nkind = \"{}\"\n\n[dependencies]\n",
        match kind {
            Kind::Contract => "contract",
            Kind::Impl => "impl",
            Kind::Fake => "fake",
            _ => "library",
        }
    );
    let lib = match kind {
        // A contract is values, rules and traits, and builds anywhere.
        Kind::Contract => "//! TODO: what this contract is.\n#![no_std]\n#![forbid(unsafe_code)]\n".to_string(),
        _ => "//! TODO: what this crate does.\n".to_string(),
    };
    (manifest, lib)
}

/// The workspace manifest with the crate at `path` added: to `members`, to
/// `default-members`, and to `[workspace.dependencies]`. A pure function,
/// so it's tested without touching a file.
fn add_to_workspace(manifest: &str, name: &str, path: &str) -> Result<String, String> {
    let member = format!("    \"{path}\",\n");
    let lists = manifest.matches("    \"xtask\",\n").count();
    if lists != 2 {
        return Err("expected `\"xtask\",` to end both `members` and `default-members`".into());
    }
    let with_members = manifest.replace("    \"xtask\",\n", &format!("{member}    \"xtask\",\n"));
    let header = "[workspace.dependencies]\n";
    if !with_members.contains(header) {
        return Err("no `[workspace.dependencies]` table".into());
    }
    Ok(with_members.replacen(header, &format!("{header}{name} = {{ path = \"{path}\" }}\n"), 1))
}

fn new_crate(root: &Path, kind: &str, name: &str) -> Result<String, String> {
    let kind = match Kind::parse(kind) {
        Some(kind @ (Kind::Contract | Kind::Impl | Kind::Fake | Kind::Library)) => kind,
        _ => return Err(format!("\"{kind}\" isn't a kind this makes: use contract, impl, fake or library")),
    };
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err(format!("\"{name}\" isn't a crate name: use lower case letters, digits and dashes"));
    }
    let path = format!("crates/{name}");
    let dir = root.join(&path);
    if dir.exists() {
        return Err(format!("{path} already exists"));
    }
    let workspace = root.join("Cargo.toml");
    let manifest = fs::read_to_string(&workspace).map_err(|e| e.to_string())?;
    let updated = add_to_workspace(&manifest, name, &path)?;

    let (crate_manifest, lib) = crate_files(kind, name);
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    fs::write(dir.join("Cargo.toml"), crate_manifest).map_err(|e| e.to_string())?;
    fs::write(dir.join("src/lib.rs"), lib).map_err(|e| e.to_string())?;
    fs::write(&workspace, updated).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_crate_is_added_to_both_member_lists_and_the_dependencies() {
        let manifest = "[workspace]\nmembers = [\n    \"crates/a\",\n    \"xtask\",\n]\ndefault-members = [\n    \"crates/a\",\n    \"xtask\",\n]\n\n[workspace.dependencies]\na = { path = \"crates/a\" }\n";
        let updated = add_to_workspace(manifest, "mixer", "crates/mixer").unwrap();
        assert_eq!(updated.matches("    \"crates/mixer\",\n    \"xtask\",\n").count(), 2);
        assert!(updated.contains("[workspace.dependencies]\nmixer = { path = \"crates/mixer\" }\na = "));
    }

    #[test]
    fn a_new_contract_starts_out_no_std() {
        let (manifest, lib) = crate_files(Kind::Contract, "mixer");
        assert!(manifest.contains("kind = \"contract\"") && lib.contains("#![no_std]") && lib.contains("#![forbid(unsafe_code)]"));
        assert!(!crate_files(Kind::Impl, "mixer-engine").1.contains("no_std"));
    }
}
