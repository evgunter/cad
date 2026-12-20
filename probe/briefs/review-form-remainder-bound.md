You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9657 (`boxfinish/form-remainder-bound`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**The setting.** The read door (DESIGN E12) reads an expression over a box through a first-order form `c + Σkᵢεᵢ + r·δ` beside each node's range `v`. The two enclose one real, and the range learned from the form while the form never learned from the range. On a wall's aim step the range was sharp and the remainder wide. When the box parameter cancelled downstream, the wide remainder survived.

**The change.** The PR makes the form's one constructor (`make`, `sym/read.rs`) hold an invariant: the remainder never exceeds `rad(v) + Σ|kᵢ|`. Where it would, the form is re-centred on `mid(v)`, with that remainder and the same linear part.

**What is not under review.** Two designers decided the design (record: branch `analysis/design-fork/gap-a-read-encloses`). The decision is not under review; its implementation and its proof are.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md`: E12 (the read door), `[loud-failure]`, `[failure.taxonomy]` (no plain `assert!` in non-test code).
- `crates/geom-core/src/sym/read.rs`: its module doc and `Affine`, on the merge base and on the head.
- The unit's brief, `probe/briefs/unit-form-remainder-bound.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide.md`, on the head.
- The PR: its body and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **The invariant is sound.** At each member the real lies in `v`, and `Σkᵢεᵢ` lies in `±Σ|kᵢ|`, so the real minus the linear part lies within `rad(v) + Σ|kᵢ|` of `mid(v)`.
   - Find a node where `v` does NOT enclose every member's real when `make` runs. Look at: an older bracket's value channel entering `v`; a range intersected from a stale or memo-served form; an invalid operation; a `select`; an `abs`/`min`/`max` atom; a place node (PR 9653 is not merged, but read `sym/read.rs` for nodes with a held number); a NaN or infinite end.
   - A DEMONSTRATED counterexample, an enclosure that misses a member's value, is a MAJOR.
2. **Rounding.** `mid(v)` returns an outward bound on the half-width (`(hi−m)↑ ∨ (m−lo)↑` in `Interval`); `Σ|k|` is summed outward; the sum is read at `.hi()`. Check each in the code. Construct a case near the rounding edge, e.g. huge `|c|` with a tiny width, or subnormal `k`s, and show the enclosure holds.
3. **Only remainders shrink, and nothing becomes unsettled.** The author says re-centring can move a downstream enclosure "as well as shrink" (not monotone in containment), and that both are sound. Find a read that went from settled to unsettled, a verdict that moved, or a stored number that moved, outside the pins the body names: the census line in `sym/read.rs` (43/22 → 44/23) and the two closing rows. Re-take a slice of your choosing: geom-core whole, plus a topo and a sweep slice that read through the door.
4. **The new row can fail.** `sym::read::tests::a_clamps_remainder_does_not_outlive_its_range` is said to be Indeterminate `[−0.31, 0.81]` with the change reverted. Run it under the revert, and under mutants of your own:
   - `mid` rounded inward;
   - `Σ|k|` dropped;
   - re-centring on `v.lo`;
   - the `alt < r` test inverted;
   - `v` replaced by the form's own range.
   Say for each which row is red, and name any mutant no row sees.
5. **The closing test.** Both renamed rows assert all six aims at ±0.25: topo `a_lined_boxed_brick_reads_by_every_faces_own_ray`, and sweep `a_door_slab_reads_its_side_by_every_faces_own_ray_over_a_wide_box`. Is each red with the invariant reverted? Re-take one remeasure row at ±0.25 and ±0.3, and say whether the ±0.3 stop is as the body describes: the turn's `atan2`s, not READREACH's invalid-straddling row.
6. **Main's reds.**
   - The body calls `gate ok` red on main's reds alone: the endpoint census (`topo` `injective.rs` 438/183 vs a pin of 435/181) and `side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`.
   - The silhouette row was re-stated by PR 9660, merged at `eae39afde3`, after this branch's base. Check whether it is green on `origin/main` today. If so, the GREEN row this PR files for it is stale and should go.
   - Confirm the census red on the merge base.
7. **Cost.** PR 7852's bar is ≤1.1×. The author measured about 1.0× on `read_door_cost`'s four drives. Re-take one drive.
8. **The tracker and the text.**
   - READREACH's two rows (i) and (ii), the ±0.3 row, the log line, the closed BOXFINISH row and its correction (the turn binds first at ±0.12, before the gap): does each say what is true?
   - `Affine`'s doc states the invariant and its proof. Is the proof complete as written, with nothing load-bearing left to the PR body?
   - The doc claim that (ii) says `trig_closed` / `reductions` / `budget_*` share: is it right?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-formrem-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-formrem-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it).
- Mind memory: build ONE job at a time if a parallel compile is killed, and run tests with `--test-threads 4` or nextest `-j 4`. Reviewers in these containers have been OOM-killed.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main is known red on some rows (`work/green/`). A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-form-remainder-bound`, and name each with what it is red under.

## The report
- First, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- Then ONE message with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED or BY-INSPECTION, with its `file` and name;
  - spec deviations, reported vs silent;
  - the rubric: idiom/structure, test quality, doc/comment honesty, each 1–5 with one line of evidence;
  - a `## Style` section, per the style lane;
  - what you executed;
  - the rows you pushed.
- Then hold for a delta read.
