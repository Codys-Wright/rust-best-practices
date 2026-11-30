//! Every excerpt quoted from source still matches the source.
//!
//! A page quotes real code like this:
//!
//! ````text
//! ```rust,ignore
//! // examples/daw-lite/apps/ui/src/gesture.rs
//! pub fn step(...) -> Outcome
//! ```
//! ````
//!
//! The first line names the file. Every other line that isn't blank or a
//! comment must appear in that file, word for word (leading and trailing
//! space aside). Leave code out with a comment line such as `// ...`.
//! An excerpt that has drifted from its source fails here, with the page
//! and the line.

use std::{fs, path::{Path, PathBuf}};

fn pages(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir).expect("docs/content").map(|e| e.expect("an entry").path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            pages(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// The file an excerpt's first line names, if it names one that exists:
/// `// examples/daw-lite/apps/ui/src/lib.rs` (anything after the path,
/// such as ": the pump, whole", is a note).
fn named_file(root: &Path, first_line: &str) -> Option<PathBuf> {
    let rest = first_line.trim().strip_prefix("//")?.trim();
    let path = rest.split([' ', ':', ',']).next()?;
    let file = root.join(path);
    (path.contains('/') && file.is_file()).then_some(file)
}

#[test]
fn every_quoted_excerpt_matches_its_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("the repository root");
    let mut all = Vec::new();
    pages(&root.join("docs/content"), &mut all);

    let (mut checked, mut drifted) = (0, Vec::new());
    for page in &all {
        let text = fs::read_to_string(page).expect("a page");
        let lines: Vec<&str> = text.lines().collect();
        let mut at = 0;
        while at < lines.len() {
            if !lines[at].trim_start().starts_with("```rust,ignore") {
                at += 1;
                continue;
            }
            let Some(end) = (at + 1..lines.len()).find(|n| lines[*n].trim_start().starts_with("```")) else { break };
            if let Some(file) = lines.get(at + 1).and_then(|first| named_file(&root, first)) {
                checked += 1;
                let source = fs::read_to_string(&file).expect("the quoted file");
                let source: Vec<&str> = source.lines().map(str::trim).collect();
                for (n, line) in lines.iter().enumerate().take(end).skip(at + 2) {
                    let quoted = line.trim();
                    if quoted.is_empty() || quoted.starts_with("//") {
                        continue;
                    }
                    if !source.contains(&quoted) {
                        let page = page.strip_prefix(&root).unwrap_or(page).display();
                        let file = file.strip_prefix(&root).unwrap_or(&file).display();
                        drifted.push(format!("{page}:{}: not in {file}:\n    {quoted}", n + 1));
                    }
                }
            }
            at = end + 1;
        }
    }
    assert!(checked > 10, "found only {checked} excerpts: has the convention changed?");
    assert!(drifted.is_empty(), "{} quoted line(s) have drifted from their source:\n\n{}\n", drifted.len(), drifted.join("\n"));
}
