# Every worker's rules (Studio rewrite, thebattleship)

Your brief names a branch `rw/<task>` and a worktree. This page is the part every brief shares. Your brief wins where it differs.

## Where things are
- **The rewrite**: `/run/media/Development/studio/rewrite` is the orchestrator's clone. Never work in it. Make your worktree:
  `git -C /run/media/Development/studio/rewrite fetch origin && git -C /run/media/Development/studio/rewrite worktree add -b rw/<task> /run/media/Development/wt/studio-rw-<task> origin/rewrite`
  Work only there. Read its `AGENTS.md` and root `Cargo.toml`. Dev shell: `direnv exec . <cmd>`.
- **The guide** (read-only): `/run/media/Development/wt/rust-best-practices-studio-rewrite` — `skills/rust-style/SKILL.md`, `docs/content/`, `examples/daw-lite`, `proposals/studio/README.md` (the plan: kinds of crate, the folder rule), `proposals/studio/parity/*.md` (what old Studio has, crate by crate), `proposals/studio/REPORT.md` (what the owner has decided).
- **Old Studio** (read-only): `/run/media/Development/studio/main` at commit `6985ad98f`. Plain file reads or `git -C … show 6985ad98f:<path>`. Never edit, build, fetch or checkout there.
- **The old engine's lists**: `reference/6985ad98f/actions.json` in the rewrite (its 290 actions with schemas).
- Skills to load: `rust-style`, `rust-build-efficiency`, `kache`, `gh-forge`.

## How a contract is built here
Look at `features/project/mixer/mixer`, `features/project/routing/routing`, `features/project/document/{project,project-conformance,project-document}` and `apps/studio-engine`. A contract crate has a bare name, is `no_std`, and holds its values, an action enum, one pure `apply` that decides what each action does and when it is refused, and typed errors. Made with `cargo xtask new contract <name> <area>/<feature>`. Take field sets, units, ranges, defaults and refusal rules from old Studio (cite the old file:line where a rule isn't obvious); don't redesign what works. A contract with a service trait gets a `-fake` and a `-conformance` crate. Naming: the bare name is the contract's; `<name>-dsp` algorithms, `<name>-engine`/`-document`/`-store` implementations, `<name>-view` screens.

Wiring a contract into `project` (so its actions are stored and undone) touches files other workers also touch. Do it last, in its own commit, as small as it can be.

## Changing a contract (the owner, 2026-12-01)
The contracts began as what old Studio's model was. That is a starting point, not a rule: **you may change a contract when it makes the API easier to work with and more sensible.** When you do: change it in the contract (never work around it in an implementation), keep one owner per contract at a time (if the contract is not in your brief's folders, write the change you want in your report instead of making it), keep old saved data loading through a tested mapping, update the three places below, and say in your report what changed and why it is better. Don't change a contract for taste alone.

## On the Macs (airlock, voyager)
Everything goes on the dev drive, never the internal disk or the home folder: airlock `/Volumes/build-disk/development`, voyager `/Volumes/dev-drive` (voyager is the owner's laptop: it may sleep and its main disk is nearly full; commit and push often; never touch the working trees under `/Volumes/dev-drive/<repo>`). Clone the rewrite fresh into `<dev drive>/wt/studio-rw-<task>` (single branch `rewrite`; the branch shares no history with `main`), and the guide's branch `studio-rewrite` beside it for this page and the plan. Old Studio, read-only, is a detached worktree at `<dev drive>/wt/studio-parity-6985ad98f` (make it from the local Studio checkout with `git worktree add --detach` if it isn't there; never edit or build in it). If `direnv` isn't installed, use `devenv shell -- <cmd>`. `rustc --version` must be 1.99.1. The reference renders exist only on thebattleship: `just reference` is not yours to run.

## Three places every new piece of document state must reach
A contract whose state belongs to the project is not finished until it is in all three; each has a test that fails until it is:
1. **Storage**: `features/project/document/loro-project` (both holders, `project-document` and `session-history`, get it from there), with `project`'s action type wrapping the contract's actions, and `project-conformance` exercising them.
2. **The `.session` text**: `features/project/document/session-text` writes every field (the writer takes values apart with no `..`, so a new field is a compile error until it is written); complete, deterministic, ids in the text, and import produces the contract's own actions (one text edit = one action). See `features/project/document/README.md`, "Adding a kind of state".
3. **The action table**: `features/control/actions` gives every action of every contract one stable, unique name (`mixer.set_volume`); its test fails until each action has a line. Bare action names must be unique across contracts.
Then regenerate `reference/6985ad98f/ACTION-COVERAGE.md` (`UPDATE_COVERAGE=1 cargo test -p actions --test coverage`) after adding honest judgments to `coverage.tsv`: "covered" only when an action in a contract does that thing.

## Tests and the gate
**One test binary per crate, run with nextest (the owner, 2026-12-01).** A crate's integration tests are modules of one binary (`tests/it/main.rs` with `mod <name>;`, one file per module), not one file per binary: every extra binary links the whole graph again. Run tests with `cargo nextest run -p <crate>` once the dev shell has it (`rw/one-test-binary` is landing it; until then `cargo test -p`), and doc tests with `cargo test --doc -p <crate>`. Add a new test as a module of the crate's existing binary. A test that needs the machine to itself goes in the serial group in `.config/nextest.toml`. Wait on test runs in the foreground with a time limit; a run that hangs is reported with the test's name, not waited on.

New code gets tests and you run them: one test per action for what it does, one for each way it is refused, property tests where an invariant is cheap. No sleeps, devices or network. Moved code keeps its tests; they need not be run now.

The gate before you report: `cargo check --workspace --all-targets`, `cargo xtask layout` (a count in `layout-budget.txt` only goes up with the reason in the commit message), and `cargo test -p` for each crate you added or changed. No workspace-wide test run, no fmt or clippy passes (the owner wants speed; a full pass comes later). Commit and push at every green step.

## Hard rules
- Push only your own branch: `git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin rw/<task>`. Never `main` or `rewrite` of any repository. No force push, no branch or tag deleted or rewritten, no PR, no release.
- Never clear or move the kache build cache. Never set `CARGO_TARGET_DIR` or `RUSTFLAGS`. Target directories are named `target`.
- Keep your build directory small. kache holds compiled crates, not linked test programs: every relink leaves another one in `target/debug/deps`, and a day of test runs is 50 to 180 GB of them. Check `du -sh target/debug` when you report; past 30 GB (5 GB on the Macs), with nothing building in the worktree, remove that one directory by its literal path after looking at it (the next build restores the crates from kache). Only your own worktree's; never another worktree's, never the kache store.
- Never print or copy a secret.
- Nothing about the owner or his projects goes to an outside service. Nothing you build or run contacts a network service.
- Don't disturb what is running: ports 8191 and 4000, the collector, OpenObserve, anything named drive. No kill by name. Check a port is free before using it; stop what you start.
- A removal is looked at before it happens, and never by a pattern that could match more than intended.
- If a rule blocks the task, the task waits: say so in your report. Don't work around a rule.
- Stay out of other workers' folders (your brief lists them). Read anything; edit only what is yours.

## Your final report (short)
Branch and head sha. The gate's exit codes and per-crate test counts. Per contract: its values, its actions (and which old action ids each covers), what it refuses, what came from old Studio and where you differed and why. What you touched outside your folders. What is still missing, as a list someone can act on.
