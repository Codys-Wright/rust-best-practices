+++
title = "Builds, kache and CI"
weight = 2
+++

We build a lot: every agent works in its own worktree, several at once, and CI builds every pull request. What makes that affordable is **kache**, the fleet's Rust build cache. What decides how much kache can save is the **crate layout**. This page is why [Crate Layout](/getting-started/crate-layout/) is a rule and not a preference.

## How kache works

kache is Cargo's `rustc-wrapper` on every fleet machine, set by home-manager in `~/.cargo/config.toml`, so every `cargo` goes through it with nothing to set up per repo. For each crate it compiles, it computes a **key**: a hash of everything that decides the output, the source, the features and flags, the toolchain, build-script output, and **the keys of the crate's dependencies**.

- **A hit:** the key is already in the store, so the outputs are restored by reflink (btrfs) instead of compiled. A restore copies no bytes.
- **A miss:** the key is new, so the crate compiles and is stored.

The store is shared by every user on a machine: you, the agents and the CI runners. On THEBATTLESHIP it lives at `/run/media/Development/.kache`, on the same disk as every build tree, because a restore can't link across disks.

| Measured on THEBATTLESHIP (studio engine, `desktop-dev`) | Time |
|---|---|
| A fresh worktree, nothing cached | 417 s |
| A fresh worktree, everything restored by kache 2 (1,369 of 1,369 crates) | about 16 s |
| An agent's or a CI runner's first build, from entries someone else built | 95–97% hits |

So a new worktree costs seconds instead of minutes, and CI starts from what you and the agents already built, as long as nothing changed.

## Why the crate graph decides what kache can save

A crate's key includes its dependencies' keys. So when you change a crate, its key changes, which changes the key of every crate that depends on it, all the way up. **Every crate downstream of an edit is a miss**, however small the edit was, and kache can't do anything about it. Those crates have genuinely new inputs.

That makes the size of a rebuild a property of where the edited crate sits:

| What you edit | What kache can restore | What compiles |
|---|---|---|
| An implementation crate, in our layout | everything except the crate, the assembly and the binaries | 3 crates |
| A crate many others depend on | only what's below it | it and everything above it: 89 crates for `daw-standalone`, 70 for `keyflow-annotate` |
| A shared value type (`ProjectId`) | almost nothing | nearly the whole workspace |

A real case: during the MOJO horns work, two methods were added to the plugin trait in `daw-standalone`, which 89 crates sat above. kache was working, and every one of those 89 still had to compile, on a machine already at a load of 99 from other builds. The check took more than ten minutes. In our layout the same change touches a contract, the implementations of it and the assembly.

## Worktrees and agents

Every agent works in a worktree of its own, so a new worktree is the common case, not the exception. With stable keys, a fresh worktree restores the whole dependency graph in seconds and then compiles only what that agent changes. Two things undo that:

- **A change near the bottom of the graph.** The agent's worktree, every other agent's next build of that branch, and CI all compile everything above it. Crate layout prevents this.
- **Keys that differ between checkouts.** Then nothing hits across worktrees at all. The rules below prevent this.

## CI

The CI runners are self-hosted on THEBATTLESHIP and share the same kache store, so a pull request's build restores what was already built locally. Two more things keep CI fast, and both depend on the crate graph again:

- **Test selection.** `cargo-rail` runs the tests of the crates a change can affect: the changed crates and everything downstream of them. In our layout an implementation change selects that crate's tests and the app's. A change to a widely used crate selects most of the workspace.
- **One job per pull request, in one target directory**, so the dependency graph is built (or restored) once and fmt, tests and clippy reuse it, instead of three parallel jobs each building it.

So the same edit that rebuilds 3 crates locally also tests about 3 crates in CI, and one that rebuilds 89 crates locally tests 89 crates' worth in CI, on a machine everyone shares.

## The loop

1. **While iterating, test the crate you're changing:** `cargo test -p edit-engine`. It compiles the crate and the contracts it uses, never its dependents, and never the engine.
2. **Once that passes, build the app once:** `cargo build -p studio`, at low priority on a busy machine (`nice -n 19`).
3. **Before merging,** CI runs the selected tests and the workspace check.

Don't use `cargo check --workspace --all-targets` as an inner loop. It's the most expensive command there is, and it answers a question you only need answered once.

## Keeping keys stable

Each of these once broke cross-worktree hits in Studio:

1. **No absolute paths compiled in.** `env!("CARGO_MANIFEST_DIR")` in non-test code puts the checkout's path in the binary, so every checkout gets a different key. Find files at run time instead. (In tests it's fine.)
2. **No absolute paths, timestamps or git hashes in build-script output.** Write paths relative to `OUT_DIR`, or copy the file into `OUT_DIR` and include it by name.
3. **Name the target directory `target`**, or put it outside the checkout. Another name inside the checkout leaks into every workspace crate's key.
4. **Build one configuration.** Profile, `--target`, features and flags are all part of the key. Build the way the repo's dev loop does.
5. **Don't repeat a flag.** The same `-C` flag twice is a different key from once, so a CI-only config that repeats a repo flag splits CI from local.
6. **One toolchain**, the fleet's pin from devenv-fleet. Another rustc version never hits.

## Checking

```sh
kache stats --last-build     # hit rate of the last build; "0 B copied" means restores were links
kache explain                # misses grouped by reason, costliest first
kache explain <crate>        # why one crate missed
cargo tree -i <crate> --workspace -e normal --prefix none | sort -u | wc -l   # crates downstream of it
cargo build --timings        # long serial chains, in target/cargo-timings/cargo-timing.html
```

The number to watch when adding or moving code is the second-to-last one: **how many crates depend on the crate you're about to change.** For an implementation crate it should be one, the assembly.
