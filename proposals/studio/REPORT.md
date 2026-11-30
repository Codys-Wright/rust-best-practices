# Studio rewrite: the report

Kept current by the orchestrator. Last updated: 2026-11-30, 12:20 UTC (04:20 on thebattleship), just after the first workers were started.

## Where things stand

The groundwork is in place and verified: architect is published on its `lean` branch and tagged, Studio has an empty `rewrite` branch, and there is one line counter for old and new. Eight workers are running on the first independent tasks; **none of their work is verified or merged yet, and no Studio feature has been ported.** The swap has not happened and its gate is not close.

## Where everything is

| Thing | Where |
|---|---|
| This report, the parity files, guide changes | `Codys-Wright/rust-best-practices`, branch **`studio-rewrite`** (not `main`: see decision 1). On thebattleship: `/run/media/Development/wt/rust-best-practices-studio-rewrite` |
| The rewrite | `FastTrackStudios/studio`, branch **`rewrite`** (orphan, starts at `fbf640a`). On thebattleship: `/run/media/Development/studio/rewrite`. Workers use `rw/<task>` branches in worktrees under `/run/media/Development/wt/studio-rw-*` |
| Architect | `FastTrackStudios/architect`, branch **`lean`** (`860c453`), tag **`lean-0.1.0`**. On thebattleship: `/run/media/Development/architect-lean` |
| Today's Studio | untouched. Local checkout at `6985ad98f`; GitHub `main` is at `1dcad37` (it has moved on since the plan was measured) |

## Steps

| Step | State | Evidence |
|---|---|---|
| Publish architect (`lean`, tagged) | **done, verified** | `cargo test --workspace --all-features` in the lean checkout: 68 passed, 0 failed, 5 ignored. `git ls-remote` shows `refs/heads/lean` and `refs/tags/lean-0.1.0`; `main` unchanged at `7e36656` |
| One way to count lines | **done** | `proposals/studio/count.py`. On old Studio at `6985ad98f`: 1,361,314 non-test code lines, 218,700 test lines, 6,725 tests, 2,069,989 physical lines |
| 0. Workspace, layout check, generator, telemetry, CI | in progress (1 worker, thebattleship) | not verified |
| Spike: the typed-port processor graph | in progress (1 worker, thebattleship) | not verified |
| Conformance tests in daw-lite | in progress (1 worker, thebattleship) | not verified |
| Parity inventory (`PARITY.md`) | in progress (5 workers: 1 thebattleship, 2 airlock, 2 voyager) | not verified |
| 1 to 10 | not started | |

## Parity

`PARITY.md` doesn't exist yet; five workers are writing it by area. Until it does, the honest summary is: **0 features at parity.**

| Feature | Old lines | New lines | Tests | State |
|---|---|---|---|---|
| (none yet) | | | | |

Counted with `python3 proposals/studio/count.py <dir>` (the `code` column: non-blank, non-comment Rust lines outside tests).

## Recompile numbers

None yet: `rewrite` has no crates.

## Performance baselines

None yet.

## Decisions made tonight that you might have made differently

All reversible.

1. **The report and tonight's guide changes are on a branch, `studio-rewrite`, not on `main` of rust-best-practices.** The brief says to commit and push the report after every integration, and also that nothing is pushed to any `main`. The rule wins. Merge the branch when you've read it.
2. **The `lean-0.1.0` tag was pushed** to architect, as the brief directs, although rule 1 also says "no version tags". I read rule 1 as about releases of the products; the brief names this tag explicitly. It is an annotated tag on the orphan branch and touches nothing else.
3. **The lean architect is one workspace**: `crates/architect`, `crates/architect-macros`, `tools/layout` (the layout crate lost its own `[workspace]` line to join it). Nothing else changed from this repository's copy at `a0a8e04`.
4. **The Studio rewrite checkout is its own clone**, not a worktree of the old checkout, so nothing ever writes to the old checkout's `.git`.
5. **Line counts use non-test code lines**, not physical lines. The plan's "1.94 million" is physical lines; by this counter old Studio is 1.36 million lines of non-test code. Both numbers are kept.
6. **The processor-graph spike lives in `spikes/processor-graph/` on its own branch**, as its own small workspace, so it can't collide with step 0. Step 1 copies what it proves into `foundation/`.
7. **Parity is inventoried at `6985ad98f`**, the commit the plan measured, not at GitHub's newer `main`. Whatever landed on `main` since then has to be looked at before any swap.
8. Defaults from the brief are in force (track ids in `track`; sound split per family; processors static behind `dyn`; play rate on every item; the shell hands the engine a project).

## Blocked on you

Nothing yet.

## Added to the style guide tonight

- `proposals/studio/count.py`: one way to count lines.
- (in progress) conformance tests as a built pattern in daw-lite.

## The machines

| Host | What it is | Used for tonight |
|---|---|---|
| thebattleship | Linux, 32 threads, 186 GB, Rust 1.99.1, `gh` is fts-forge; 358 GB free on the dev drive; load about 13 from another workspace check when the night started | builds: step 0, the spike, conformance; one inventory |
| airlock | macOS (details arrive with its first worker's report) | two inventories (reading only) |
| voyager | macOS laptop, may sleep (details arrive with its first worker's report) | two inventories (reading only, pushed early and often) |

## What it cost

| Host | Threads started | Stopped by me | Running now |
|---|---|---|---|
| thebattleship | 4 | 0 | 4 |
| airlock | 2 | 0 | 2 |
| voyager | 2 | 0 | 2 |

All workers are `claude-opus-5-5`; effort `high` for step 0, the spike and conformance, `medium` for the inventories.
