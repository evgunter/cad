You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`), and this file is your brief: it authorizes you to commit and push to the ONE branch `boxfinish/plain-box-lane` (cut from today's `origin/main`) and, when the work is done, to open ONE pull request from it into `main`.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/implementer-discipline.md`: binding standing discipline (output discipline, verification, baselines, comment style, sweeps, filing, citations, tests).
- `memories/refusal-text-is-not-cause.md`, `memories/output-stability-as-justification.md`.
- **The decision.** `git fetch origin boxfinish/ev-a-margin-reads-its-form` (`[ev]` PR 7852: Ev took both decisions on 2026-12-06; it merges within hours, and until then that branch holds the text). On that branch: `docs/ERROR-DESIGN.md` E1 and E6 (a value over a parameter box is a `Sym<Interval>`; no leaf is certified at `Interval` alone) and E12, `docs/DESIGN.md` `[scalars]` (the `Interval` scalar's three roles).
- Your unit, on that branch: `work/boxfinish/a-document-can-still-be-built-over-a-parameter-box-at-plain-interval.md`, whole file, and the closed row it came from, `work/boxfinish/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md` ("After Ev's question on PR 7852" carries what the designers agreed as a condition of the build).
- `docs/DESIGN.md` `[unrepresentable]` (a signature is a claim), `[simple.checks]` (no mode exists only so a check can read it), `[failure.taxonomy]`.
- The designers' lists of what the decision retires: `git fetch origin boxfinish/briefs`, `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md`. A site-by-site census is running (`boxfinish/reach-census`, `probe/reach-census.md`, section A: every build over a parameter box at a scalar that is not `Sym<Interval>`); I send you its section A when it lands (about 03:00 UTC). Do not wait for it: your own sweep is owed either way, and the census is the second pass shaped differently.
- The code: `crates/editor-core/src/drive.rs` (`SymbolicDials`, `SymbolicDials::off()`, `LeafLane::Numeric`, `LeafPrior::Numeric`, the leaf protocol), `AxisScalar` and its impls (`impl AxisScalar for Interval`, `Sym<T>`'s `axis`), `crates/geom-core/src/sym.rs` (`SymRules`, its dials and their differentials), the tests named in the row.

## The unit, in order
**1. Measure first: the differential.** `Sym<Interval>` with every symbolic rule off against plain `Interval`, on the M10-3 pins and on every document a `*_interval.rs` test or pin drives over a box: are the intervals the same bit for bit (every value a leaf's record holds, every verdict, every refusal's text and place)? Build it as a test-side comparison, not a mode in non-test code. Report per document: equal, or the first value that differs with both readings and what computes it.
   - Check before anything is deleted: whether `LeafPrior::Numeric` has a consumer at zero width, and whether `Sym<T>`'s `axis` builds its interval half through `T::axis` (if it does, making `Interval`'s `axis` refuse width refuses the pair too: say how that is avoided as a type and not a flag).
   - A second unit in flight (`boxfinish/read-door`, `geom-core`'s `sym`) puts a decision's read behind one door and folds `SymRules::decision_read` into it. "Every symbolic rule off" must still be spellable after it lands; I have asked that lane to say where its door sits among the dials. You are coupled there and nowhere else.

**Send me an interim note with the differential's result before you delete anything** (≤ 40 lines): the table; your answers to the two checks; and which final state it gives.
   - **If it holds:** nothing, shipped or test, builds a document over a parameter box of real width at plain `Interval`. `AxisScalar::axis` at plain `Interval` answers "this scalar cannot represent it" for a span of real width (not representable, rather than forbidden by a rule); the expression-off mode goes (`SymbolicDials::off()`, `LeafLane::Numeric`, `LeafPrior::Numeric` and whatever only they reach); the comparison rows are taken at the pair with its rules off.
   - **If it fails:** the plain box stays reachable through a door only test builds compile; say what that door is, and the row records why.

**2. Then the removal**, after my reply to the note.
- Every test, pin and bench on the retired lane (the row's list, and your sweep's): re-cut at the pair where its subject survives, deleted where its subject WAS the retired lane, one line each in the PR body with which and why. A re-cut pin's new numbers are re-measured once and listed with what moved; none is a target to preserve.
- The K-sweep CSV's numeric columns: say what they were for and whether the pair with rules off reproduces them.
- `a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off` loses its subject with the lane: close it in this PR, or say what of it remains true at the pair.
- Docs and code comments that describe the lane you removed are re-worded as fact in this PR; the list in `code-docs-and-design-pages-off-pr-7852s-diff-still-say-a-box-is-read-at-its-interval.md` names some.

**Rows**, each red on main or under a mutant you run and name: a document driven over a box of real width at plain `Interval` is refused at the axis door with a typed finding that names the scalar (or does not compile: say which, and why that one); zero width at plain `Interval` still builds (one real at a point is a kept role); the differential itself, kept as a row if it holds (it is the instrument's licence) and sized for the slow set. **A two-tree differential** over `editor-core`'s suite and the tour at `Sym<Interval>`: nothing at the pair moves.

**Sweep** (`docs/prompts/implementer-discipline.md` §5): the shapes are "a drive, a replay or an evaluation over a parameter box at a scalar that is not `Sym<Interval>`" and "a dial that turns the expression off". Put the hit list and each disposition in the PR body, say what your pattern could not match (a generic helper instantiated at `Interval` from a test in another crate; a bench; a demo; python), and look there.

## Shared ground, in flight
- `boxfinish/read-door` (above). `boxfinish/parted-gate` and `boxfinish/one-walk` also edit `crates/editor-core/src/drive.rs` (the names a record difference gets; one walk of a node's reads): logically independent of the dials; a textual conflict is routine, merge and carry on.
- PR 7723 (`boxfinish/gather-carries`) files `the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart`: the Boolean's gather census at plain `Interval` over a joint box. If your axis door makes that state unreachable, say so on that row once PR 7723 has landed; do not edit the gather.
Say in the PR body under "Territory" what `python3 scripts/work.py territory --base origin/main` names (after `git fetch origin main`).

## The fence
`crates/editor-core/src/drive.rs` at the dials and lanes, `AxisScalar`'s impls, the tests, pins and benches on the retired lane, their docs. Not yours: what a decision reads (`boxfinish/read-door`), `SymRules`' own dials, interval arithmetic, chart-coordinate boxes, anything at zero width.

## How to work
- Merge-only: never rebase, amend pushed commits or force-push. Commit and push after every coherent step. Merge `origin/main` only when GitHub shows a conflict or when PR 7852 lands (docs and rows only).
- **NO Co-Authored-By trailer in your commits** (a process experiment's blinding overrides the harness convention). If one lands in a PUSHED commit, note it in the PR body and CARRY ON, never rewrite history. Do not name yourself, your model or any model anywhere: not in commits, the PR title or body, code, item files or your report. If the PR tool appends a generated-by footer or a session link to the PR body, remove it. No email addresses or personal identifiers in anything you write.
- Your checkout is a shallow clone: `git fetch --unshallow origin` before any `git merge-base` or history search.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here): create the PR with `gh api repos/evgunter/cad/pulls -f title=… -f head=boxfinish/plain-box-lane -f base=main -F body=@file`.
- Local runs: `CARGO_INCREMENTAL=0` always; `CARGO_TARGET_DIR=/home/user/plainbox-target` (outside the checkout), a second tree for main with its own target; CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or tests; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, then poll it in the foreground. Never end your turn with a job still running.
- **Read your queue (ReadNotifications, if you have it) between steps of any chain longer than ten minutes**: a message from the orchestrator otherwise reaches you only when your turn ends.
- Private scratch: `/home/user/plainbox-scratch/`, never the session scratchpad.
- Reds that are not yours: do not fix or skip them; list each with the OPEN `work/` row that holds it and show your diff does not reach it; one with no row is filed on GREEN in this PR. Main is known red on the retry rows (`work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`), on ten `revalue_corpus` rows and `m10_p_lift`'s fixed box, and on some `editor-core` slow rows (`work/green/`).
- A NEW or edited test that costs 0.25 s or more alone on the gate's build goes in the slow set (`.config/nextest.toml`'s `ci` filter) in this PR.
- A finding off your fence is filed on the slate of the program whose ground it is, in this PR (`python3 scripts/work.py new …`; `python3 scripts/work.py lint` must pass).

## The PR
When the work is done and pushed: open ONE non-draft PR `boxfinish/plain-box-lane` → `main`, titled `boxfinish: …` (what the change makes true). The body is the logical documentation of the change: what could be built and cannot now, and what holds that (a type, a typed finding); the differential and its table; every test, pin and bench with its disposition; the sweep's hit list and blind spot; pins that moved; the territory; what you did not run.

## Report
Send your report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and print it as your final message: ≤150 lines; the PR number and head sha; what you measured and built; every deviation from this brief, with its reason; what you ran locally on the final head (fmt, clippy as CI spells it, `scripts/run-gates.sh`, the doc gate, `work.py lint`, the suites) and what you did not; rows filed and where; what you are least sure of. The interim note goes the same way, and so does a first line with your time estimate. After the report, hold: a review follows and its findings come to you in one message.
