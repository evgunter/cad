You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9698 (`boxfinish/collapsed-side-lever`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**The setting.** PR 9650 (merged) made check 6 of the topology gate (`topo::validate`) read a spline face's `sense` bit against its loops' traversal. The traversal's side is the sign of the loops' signed area in the face's `(u, v)` chart (`topo::spline_trim::chart_side`). It is metered into metres and decided against the band through `loop_winding::winding_refined`. The meter was one lever, the least arm over the loops' window. On a wall with a collapsed side the arm at the apex is zero, so the face read `NoLever` and was exempt, and a pinned-corner or lune wall with its bit flipped passed check 6.

**The change.** The window is tiled from the chart's Bézier cells (`spline_trim::Tiling`). Each tile is read through `geom_brep::chart_stretch_inf` for a lower bound on the area element and upper bounds on `|S_u|`, `|S_v|`. Tiles not shown positive are quartered at each rung of the ladder. The margin is `2·t·(A ± B_t) / (sup_u·P_u + sup_v·P_v)`: a layer-cake floor on the metric area over a per-channel bound on the metric perimeter (Floater's bound on a rational Bézier's speed). It is claimed to be a sound lower bound on the region's metric mean width, decided through the same predicate. The body writes the argument out, reports the corpus re-take (`NoLever` 39 → 0 at `f64`, 4 → 0 at `Interval`, no sign changed), and gives a mutant table M1–M10.

**What is not under review.** The unit's design: check 6 reads a spline face's side from its chart area, metered against the band, and a side that does not read stays a named exemption. That is settled (PR 9650; `work/boxfinish/log.md`, entry "2026-12-20 08:30"). The row names per-cell metering as a means, not a ruling, so the author's choice of means IS under review, as is its proof.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[verdicts]`, `[loud-failure]`, `[failure.taxonomy]` (no plain `assert!` in non-test code), and what it says of tolerance and ε: a verdict that tightening ε can flip is a defect.
- `crates/topo/README.md`: the orientation and sense paragraphs, and check 6.
- The unit's brief, `probe/briefs/unit-collapsed-side-lever.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it.md`, on the head.
- `crates/topo/src/spline_trim.rs` on the merge base and the head. `geom_brep::chart_stretch_inf` and what it promises.
- The PR: its body (the bound, the re-take, the mutant table) and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **The area floor.** `A_m ≥ Σ e_k · area(R ∩ tile_k) ≥ t·(|A| − B_t)`.
   - Is `e_k` a lower bound on `|S_u × S_v|` over the WHOLE tile? Or is it read at points, at a corner, or on a hull that misses part of the tile? Read `chart_stretch_inf` and test it: sample the element densely on tiles of a collapsed-side wall, a lune wall and a strongly curved patch, and find a tile where the true element dips below `e_k`.
   - Does "the region lies in the window" hold for every honest face? Look at loops whose pieces bulge past their control-box hull's projection, a rational piece with a small weight, a periodic chart.
   - Is the window area no cell covers (`Tiling::uncovered`) computed as an upper bound?
   A DEMONSTRATED case where the floor exceeds the true metric area is a MAJOR.
2. **The length bound.** `P_m ≤ sup|S_u|·P_u + sup|S_v|·P_v`.
   - The sups are "taken over every tile". Do the tiles cover the whole boundary? Where the window reaches past the chart's cells (claim 5), what bounds the speed on the uncovered part?
   - Check Floater's bound as the code applies it: the coefficient sum `n·(w_max/w_min)²` per channel, against the reference (the NURBS Book is in `references/`; poppler is installed), and against a rational piece with extreme weights. A piece whose measured run exceeds `P_u` is a MAJOR.
3. **The sign.** "A decided side is `A`'s sign for any winding." Check it for loops that wind twice, for a figure-eight, and for a hole loop.
   - Separately: the chart's signed area gives the material side only if the surface's orientation (`S_u × S_v` against the face normal) does not flip inside the region. On a collapsed side, `S_u × S_v` vanishes at the apex. Can its direction reverse across the apex on a valid face (a fold), so that the chart sign and the material side disagree while the reading decides?
   - Is that assumption PR 9650's, unchanged here, or does tiling newly reach faces where it fails? Either answer is a finding if it is wrong.
4. **No honest body is refused.**
   - The author re-took `sweep`'s fast set and one slow slice. Re-take a slice of your own outside `sweep`: topo's spline and validate rows, an import or editor-core slice that builds spline faces, and the tour if cheap.
   - Find a read that changed sign, or a newly decided read that disagrees with a body known to be right.
   - Try ε at the default, 1e-6 and 1e-12: a side that flips with ε is a defect.
5. **The closed chart past its knot domain.** It is held sound but not exhibited on a real face. Build one if you can (a periodic or closed spline face whose loops' window crosses the seam) and say what it reads.
6. **Rounding and scalar posture.**
   - At `Interval` the element is read at its `lo`, the sups at their `hi`, and areas and runs are summed outward. Check each in the code.
   - The two mutants the body calls invisible on valid data (element `hi` for `lo`, sups `lo` for `hi`) are left uncaught. Build an `Interval` row whose margin sits at a band edge and reds under them, or show it cannot be built.
   - At `f64`, "the element and sups are the scalar's point values", as the old arms were. Is a point value over a TILE a bound at all? Compare what the old arms read: one point per cell, or an inf over the cell? If the new reading reads less at `f64` than the old one did, say so.
7. **The ladder and cost.**
   - `TILE_DEPTHS = [0, 1, 2, 4, 6]` quarters tiles up to `4^6` per cell. Find a face whose tile count or time explodes: many cells, a collapsed side on every cell, a near-degenerate element everywhere.
   - Is there a cap, and does a face past it refuse or exempt loudly?
   - Re-take the author's cost table on one slice.
8. **The mutant table.** Re-run three of M1–M10 of your choice, and mutants of your own:
   - drop the `± B_t` term's sign;
   - take `t` as the largest element instead of a level;
   - read the sups over the `≥ t` tiles only;
   - skip the uncovered area at `Interval` only.
   Name any mutant no row sees.
9. **The old gauge.** The body says `2·λ·A/P` was not a lower bound in general, with a counterexample. Is that right? If it is, did any merged reading rely on the old gauge's bound (a `Positive` that was wrong)? Say whether a row is owed.
10. **The sweep and the tracker.** Re-run the author's sweep for the same shape: one global inf-side floor over a window, where a zero anywhere discards the reading into a silent exemption. Do the row, the RESTFRONT drive-by edit, the renamed rows' docs and `crates/topo/README.md`'s check-6 text say what is true?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-csl-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-csl-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it).
- Mind memory: build ONE job at a time if a parallel compile is killed, and run tests with `--test-threads 4` or nextest `-j 4`. Reviewers in these containers have been OOM-killed.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading. Do not read other reviewers' branches or reports for this PR.
- Main's slow set is red today on `certified_endpoint_census` and on `a_revolves_latitude_identity_is_symbolic_without_a_registration`. A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-csl-weights-seal`, and name each with what it is red under.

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
