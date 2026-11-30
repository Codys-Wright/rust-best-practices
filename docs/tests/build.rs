//! One doc module per page in docs/content, so rustdoc tests every page's
//! Rust blocks. Regenerated whenever a page changes.

use std::{env, fs, path::Path};

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

fn main() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content").canonicalize().unwrap();
    println!("cargo:rerun-if-changed={}", content.display());
    let mut pages = Vec::new();
    walk(&content, &mut pages);
    let mut code = String::new();
    for page in pages {
        let rel = page.strip_prefix(&content).unwrap().with_extension("");
        let name: String = rel
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect::<String>()
            .split('_')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        code.push_str(&format!("#[doc = include_str!({:?})]\npub mod page_{name} {{}}\n", page.display().to_string()));
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("pages.rs"), code).unwrap();
}
