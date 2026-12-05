You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`), and this file is your brief: it authorizes you to commit and push to the ONE branch `boxfinish/arc-turn` (cut from today's `origin/main`) and, when the work is done, to open ONE pull request from it into `main`.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/implementer-discipline.md`: binding standing discipline (output discipline, verification, baselines, comment style, sweeps, filing, citations, tests).
- `memories/output-stability-as-justification.md`.
- Your unit, on `origin/boxfinish/orchestrator` if it is not yet on main: `work/boxfinish/a-validated-arcs-turn-is-a-sign-that-admits-zero.md`, whole file.
- `docs/DESIGN.md` `[unrepresentable]` (can the bad state be made unrepresentable; a signature is a claim), `[failure.taxonomy]` (row 0 before every other row; no plain `assert!` in non-test code), `[simple.checks]`.
- The code: `geom_core::arc` (`ArcSweep`, the two-valued sense PR 7686 landed, and how the profile's seven sites use it); `crates/profile/src/seg.rs` (`SegmentKind::Arc { turn: Sign, .. }`, `ArcGeom`, the classifier's `DegenerateTurn` refusals, `full_turn`); `crates/profile/src/validate.rs` (`BlendArc`, `ValidatedLoop::blend_arcs`); `crates/sweep/src/swept.rs` (`turn_negates` and every reader it serves: `turn_axis`, `arc_span`, `centre_on_material_side`, `Traversed::half_turn`); the revolve's tube, which passes a `Sign` it decided; every other reader of a validated turn in `profile`, `sweep`, `editor-core`, `viewer`, `pncad` and the value-channel digest (it hashes the turn).

## The unit
A validated arc's `turn` is a three-valued `geom_core::Sign`, while a classified arc's turn is never `Zero`: the classifier refuses it typed before an arc exists. Every reader then carries an arm for a value it cannot meet, and `sweep::swept::turn_negates` reads `Zero` as the positive arm on purpose. Make the state unwritable: the validated arc holds the two-valued `geom_core::ArcSweep`, and every reader loses its `Zero` arm and its convention.

The row names two more of the class, both in scope:
- `profile::BlendArc.kind` is a `SegmentKind` documented "always `SegmentKind::Arc` here", held by a filter: hold the arc's own fields instead, so a `Line` is unwritable there.
- `SegmentKind::Arc.turn` beside `arc.sweep`'s sign say one thing twice: with a two-valued turn, make them one (derive one from the other, or hold one), and say which and why. If a reader needs both because they can differ, that is a finding: tell me before building.

**Measure first** (a short interim note only if something contradicts the row):
1. Every site that constructs a validated turn, and for each the decision that proves it non-zero (so the conversion is at the classifier's refusal and nowhere else: no `Sign` to `ArcSweep` conversion that invents an arm for `Zero`).
2. Every reader of a validated turn, with what its `Zero` arm does today. A reader whose `Zero` arm is reachable today (through a public field write, a test-support door, the revolve's `Sign`) is a finding.
3. Whether the value-channel digest's bytes for a turn change (they are allowed to; a golden that moves is re-cut and said, never preserved by a special encoding).

**Build:**
- The type change through every reader, generic code keeping one sentence per admitted scalar where a doc states what a turn means.
- The revolve's tube: it decides a `Sign`; give it the same treatment at its own decision (refuse or branch where `Zero` is real, hold `ArcSweep` after).
- A `compile_fail` doc test, or a row, showing a zero turn cannot be written on a validated arc; the classifier's `DegenerateTurn` rows still red where they were.
- A two-tree differential (main against your head) over `profile`, `sweep` and `editor-core` at `f64`, and the tour: nothing reads differently; whatever moves (digest bytes, goldens) is listed with why.
- **Sweep** (discipline §5) for the shape: a field or parameter of type `Sign` whose `Zero` is excluded by its one constructor or by a comment ("never zero here", "total rather than loud"). The hit list with each disposition in the PR body; fix those on this record, file the rest on their owners' slates.

## The fence
`crates/profile/src` and `crates/sweep/src` where a validated turn is held or read, their rows, the readers in `editor-core`, `viewer` and `pncad`, pins that move. Not yours: what a validated segment's DIRECTIONS are (another lane is making a recorded direction a `UnitVec2` on the same record at the same time: `boxfinish/unit-vec2`; it changes `director` and `radials`, you change `turn` and `BlendArc`; a textual conflict between the two is routine, merge and carry on, and tell me if it is more than textual); the signed radius; the verbs' authoring `ArcSweep` beyond reading it.

## How to work
- Merge-only: never rebase, amend pushed commits or force-push. Commit and push after every coherent step.
- **NO Co-Authored-By trailer in your commits** (a process experiment's blinding overrides the harness convention). If one lands in a PUSHED commit, note it in the PR body and CARRY ON, never rewrite history. Do not name yourself, your model or any model anywhere: not in commits, the PR title or body, code, item files or your report. If the PR tool appends a generated-by footer or a session link to the PR body, remove it.
- Your checkout is shallow: `git fetch --unshallow origin` first.
- Local runs: `CARGO_INCREMENTAL=0` always; `CARGO_TARGET_DIR=/home/user/arcturn-target` (outside the checkout), a second tree for the merge base with its own target; CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug; `CAD_TOLERANCE_EPS=1e-12` picks an ε row. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or tests; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, then poll it in the foreground. Never end your turn with a job still running. **Do not poll hosted CI**: this PR is merged on your local runs and a review.
- **The lint job is more than fmt, clippy and one directory of gate scripts.** Read the `lint` job in `.github/workflows/ci.yml` and run every step it runs, `python3 scripts/slow_set.py --selftest` among them, before you report a head as gated.
- Private scratch: `/home/user/arcturn-scratch/`, never the session scratchpad.
- Reds that are not yours: do not fix or skip them; list each with the OPEN `work/` row that holds it and show your diff does not reach it; one with no row is filed on GREEN in this PR. `work/green/` holds main's standing reds (the `revalue_corpus` rows are held by `work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`).
- A NEW or edited test that costs 0.25 s or more alone on the gate's build goes in the slow set (`.config/nextest.toml`'s `ci` filter) in this PR; after any merge that touches that file, run the selftest.
- Public signatures change here (a validated arc's `turn`): before you push, `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the same in `demos/wild`, and the Python binding's census if a bound type moves.
- Shared ground: say so in the PR body under a "Territory" heading (`python3 scripts/work.py territory --base origin/main` after a fetch).

## The PR
When the work is done and pushed, open ONE non-draft PR `boxfinish/arc-turn` → `main`, titled `boxfinish: …` (what the change makes true). Merge `origin/main` first only if the branch conflicts with it. The body is the logical documentation of the change: what a validated turn was and is; the three measurements; what happened to `BlendArc` and to the doubled sign; each row and what it is red under; the differential and every pin that moved, with why; the sweep's hit list and blind spot; a Territory note; inherited reds with their rows; per head, what ran and what did not. Close nothing in the tracker. Do not merge the PR: a review follows.

## Report
Send your report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and print it as your final message: ≤150 lines; the PR number and head sha; the measurements; what you built; every deviation from this brief or the row, with its reason; what you ran locally on the final head and what you did not; rows filed and where; what you could not do. If the brief is wrong, you are blocked, or a measurement contradicts the row, send that instead, early. After the review you will be sent the findings for a fix pass in this same session.
