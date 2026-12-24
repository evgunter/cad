(ONEROUND orchestrator) A run, and no code. PR 9580 (the admission floor, the least tolerance the kernel admits) holds main at last, and four finished PRs wait behind it. Its slow set is split over four machines, yours among them. My message names your half and your ε.

**Head:** `origin/oneround/admission-floor-main` at `010f168327` or later; name in your report the one that you ran. Small fixes to test pins are still landing on it, and you do not chase them: a red that a later commit cures is said to be so.

**What to run**: only what the fast set leaves out, over the workspace, as the nightly builds it (read `nightly.yml` for the profile, the optimisation, `RUST_MIN_STACK` and the time cap):

    cargo nextest run --workspace --profile ci --ignore-default-filter -E 'not default()' --partition hash:<n>/2 --no-fail-fast

Check first with `cargo nextest list` that this selects the slow rows and not zero of them. At the least ε, set `CAD_TOLERANCE_EPS` to the number in `.config/least-eps`, and never 1e-12: this branch refuses that value and the run falls back to the default without a word. Show that your run is at its ε, by one row that prints it.

**Then each red**, in one line: the row, what it says, and which it is:
- **main's**, held by an open row in `work/` (name it), with the same text. The nightly at `d35fffba5b` (run 51255719130) and `work/green/main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b.md` hold most.
- **the floor's**, or not known. Run that row on main (`05e52453b8`) to tell. At the least ε compare on main at the same number, which main admits.

Fix nothing, push nothing, file nothing. If five or more are the floor's, or one looks like a wrong body, tell me then and go on. Report at the end in at most 50 lines, and at the halfway mark in two. End your turn while the run goes on.

**Build at opt 1**, with no debug info: `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608`. The nightly's opt 2 pays only over its three runs from one build: in the sweep on a 4-core box, opt 1 built in 307 s against 427 s and executed within 3% of it (`docs/perf-data/opt-level/README.md`), and you run once.

**No `--all-features`**, as the nightly's ε legs build it. It turns on `topo/per-op-postcondition`, a debug sweep after every operator, whose panic (`OrphanGeometry` at `surgery.rs`, the open row `work/topo/mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel.md`) hides what a row would say of the floor, and which makes rows longer. A result taken with it on is not used.
