PR 8033 ADDENDUM review, FINAL. Head 70bacbec5e, which holds main at 56e1786ff69. Builds were in my own target dir outside the checkout.

VERDICT: APPROVE-WITH-FIXES. No MAJOR.
- The halved hull bound is sound on everything I drew.
- Against main, only projected-spline faces move.
- Every mutant I re-ran matches the table.
- Three things to fix:
  1. The piece-break cut is NOT dead (claim 4b), so its P4 deletion row is wrong.
  2. The frozen head is red on hosted CI (viewer job), and no other gating job finished on it.
  3. Two small PR-body corrections.

CLAIMS
1 HELD (executed).
- Turn sweep: one-span rational arcs at 20°, 60°, 90°, 120°, 160° and 179°. Each case was turned through 101 turns (96 even, plus 1e-9, 1e-6, 1e-3, π/2+1e-7 and π−1e-5). Cases: sphere parallels at z = 0, 0.5, 0.9, 0.99 and 0.9999; a cylinder; a cone; a tilted sphere circle (tangent to a parallel at its top); torus meridians at r = 0.5…1e-3 (R = 2) at 101 phases; torus inner parallels. Truth is the chart map's derivative at 4,001 points.
- Result: 0 answered asks under the true speed. Worst bound/true 1.579 (torus meridian, r = 1e-3), matching the survey's 1.582.
- A segment d = 1e-3…1e-15 off the axis on six charts: halving ends on the cap with the ratio open and reads exactly 2/d. Sound, under 1 ms.
- Float ends: scale 1e±150 sound; weights 1e-150/1e150 and scale 1e300 refuse NetUnbounded; a weight of 1e-300 is sound.
2 Mostly HELD.
- The clock is honest by margin: 5 ms against 2 s against 18.7 s without the budget. The no-budget mutant reds that row only (re-run). A seam that counts restrictions would hold it without a clock.
- 512 is a margin over 93 surveyed and 79 through the axis.
- The budget row that answers offsets its arc 1e-3 in z, where the box's z gap gives the tube lever exactly. The in-plane case (an arc in the core circle's plane, r off the core) spends the budget and refuses as an unminted one-piece image: R = 2, r = 1e-3 at every angle and r = 1e-2 at most, all 101 turns. Minted through `chart_pcurve`, it answers only because of the piece-break cut (claim 4).
3 HELD. Spread over 101 turns is at most 1.262 (sphere parallel z = 0.99, θ = 179°) across all the cases above. 2.0 is not reached on anything I drew; it reads as a margin, not a fit.
4 Table HELD; the second survivor CORRECTED.
- Re-run, each red exactly on the rows named:
  - no hull lever: quarter + 2/1000 arc;
  - depth 6: 2/1000 arc only;
  - no tube halving: tube quarter + meridian search;
  - tube on ρ only: tube quarter only;
  - no budget: the clock row only.
- **4(b) is false: the piece-break cut carries sound work that no row reads (MINOR, DEMONSTRATED).**
  - Probe: one-span rational arcs (10°–90°) of a thin ring's inner and outer equator, R = 2, minted by `chart_pcurve(… Surface::Torus { RingTorus::fixture(2, r) })`, asked over (0, 1).
  - Head: all answer.
  - Mutant `speed.rs:487` `.filter(|&k| k > lo && k < hi && false)`: r = 0.01 inner 90° and r = 0.001 inner at every angle, outer 30°–90°, refuse ThroughSingularSet.
  - Mesh consequence on a torus: UnsupportedCurve. A body that carries it: an imported thin ring whose equator edges are rational NURBS arcs.
  - So `tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads` (P4, "delete it with the surveys re-run") would regress this. What is owed is the row, and the P4 row re-pointed.
- Rows held one deep: the clock row is the one a refactor would plausibly drop (a timing assert). The others (2/1000 arc, tube quarter, range's ends) are ordinary static rows.
5 HELD against main, CORRECTED against e9e (executed: per-patch digest hook).
- Main 56e1786ff69: fast set 575/575. Head: all of mesh 590/590 at ε 1e-9, as the PR says. 281 common tests are byte-identical; only the 11 projected-spline rows differ (I left the quadric and reach spline rows out of the main run, where they refuse).
- Against e9e's own lever (this head rebuilt with depth 0 and the restricted box, no hull lever), on the 14 spline rows: the turned ball at δ 1e-3 moves on six op cells (2820→2818 ×2, 2666→2664 ×2, 2910→2908, 2576→2574). So does **cone × ball at δ 2e-4 on three cells (46956→46954 ×2, 44074→44072)**, which the PR's "four cells" omits.
- My earlier e9e run sat on old main and is confounded by PR 8301's moves, so I did not use it.
6 HELD.
- The ci filter line: against main it only renames `…_refuses_in_the_chord_pass`→`…_meshes` and adds the seven spline_section_trims rows. Nothing main removed came back.
- Nothing in the unit reads `grid_counts` or `loop_polygon`. Tracker sections: by inspection only.
7 Door right; loudness NO; hosted UNREAD.
- `kernel_limit::at_row(eps, &[1e-12])` stands down only at 1e-12 (within 1e-3 relative). It is the right door for an ε-keyed skip; `loud_skip_marker!` is per binary.
- But `vacuity::stood_down` is a `println!` that, by its own doc, gating jobs discard. Hosted, the four rows read PASS at 1e-12 with nothing in the log.
- The kept three are the cheapest at 1e-12 (171/461/548 s). The two near-pole rows, the lever's hard case, are among those dropped, by cost.
- Hosted run 47524623950 on this head was CANCELLED at 13:35 (superseded by 06c254b7). Kernel, app, demos and sym never finished, so no 1e-12 job and no hosted memory exist for this head.
8 Spot-checked HELD.
- Item 5: one charts home in speed_rows/rate_rows. Item 6: a sentence at each copy of the uneven net. Item 9: rate_rows' slope named. Items 1 and 11: the first-part-restriction mutant is now caught by the 2/1000 arc + searches.
- Items 7, 10 and 12–16: not checked one by one.
9 Re-read at depth 20: SAME.
- Weights 5e-324/1e-323/5e-324 refuse ThroughSingularSet on every chart with an axis, on (0,1) and (0.3,0.6). 1e-320 and up answer.
- `NurbsCurve3::new` admits them (`weight_in_regime` is >0 and finite), and my grep of step-import finds no weight normalisation, so an imported file could carry them (by inspection). P4 is fair.
10 PARTLY FALSIFIED (CI).
- The viewer job is RED on 70bacbec5e: `check-slow-set-names.py` → "the ci filter cannot be read (expected '(' at 'binary_id(mesh::all) & test(/^spline_section_trims::/))')". That is the new test-group override at `.config/nextest.toml:1217`. MINOR DEMONSTRATED. The branch's next commit 06c254b7 rewrites exactly that line; I did not review it.
- The PR body still says the run is "in progress".
- I did not run main's seven reds on 1c22b9c7ec.

FINDINGS
- MINOR DEMONSTRATED. `speed.rs:487`, the piece-break cut is load-bearing for minted thin-torus equator arcs, and no row holds it. The P4 deletion row rests on a false premise.
- MINOR DEMONSTRATED. `.config/nextest.toml:1217` makes the frozen head red on hosted CI (viewer job); cure on the branch at 06c254b7, unreviewed.
- NOTE DEMONSTRATED. PR body "four cells": cone × ball at δ 2e-4 also moves (−2 triangles, three op cells).
- NOTE DEMONSTRATED. A thin torus (r ≪ part length, in-plane) still refuses as an unminted net. Its parts spend `PART_RESTRICTIONS` and the leftover box's far corner passes R, while the curve stands r off the core. The budget doc's "any other reads a sound, looser bound" is not what happens there: it refuses.
- NOTE BY-INSPECTION. The four 1e-12 stand-downs are invisible on hosted logs (the door's own doc).

## Style
- Q1 likely. Two keyings on the chart kept in step by hand. `net_stretches` re-derives `core: Option<major>` from the chart for halving (speed.rs:468); `projected_speeds` picks the `Lever` per chart for reading. The halving test also runs against the axis on a plane chart, which reads no lever (wasted halving up to the budget).
- Q2 likely. `PART_RESTRICTIONS`' doc says exhaustion leaves "a sound, looser bound" for any part not reaching the singular set. The thin-ring in-plane arc refuses instead. The doc postdates the measurement that would falsify it.
- Q3 sure. The clock row is the only holder of the budget, and the answering budget row asserts no count ("519, counted" is prose).
- Q6 likely. "Measured, not proved" sits at `part_stretches` and `tube_far`, scheduled by the spread-measured row (filed). Fine, but the 2.0 allowance's reason (the halving factor) is an analogy, not a derivation.
- Q8: read `speed.rs`'s net path end to end (`projected_speeds` → `over` → `net_stretches` → `part_stretches` → `hull_levers` → `tube_far`). It tells one story. The one seam is the cut-at-breaks paragraph, which still calls the cut necessary for the sector condition while the PR body calls it unread.
Questions exercised: Q1, Q2, Q3, Q6, Q8.

RUBRIC
- Idiom/structure 4: halving plus hull is compact and sound; the chart is keyed twice and the plane halving is wasted.
- Test quality 4: 21 mutants with a true table. One survivor's verdict is wrong, and the budget rests on a clock.
- Doc/comment honesty 3: the cut "no row reads it, schedule deletion", the budget's "any other reads a sound, looser bound", "four cells", and CI "in progress".

EXECUTED: the addendum probe (turn spread, cap, float ends, thin-torus minted with and without the cut, subnormal at depth 20); digests on main and head (all of mesh) and on head with e9e's lever (spline rows); 5 mutants; hosted job logs at step level; nextest/ci-line diffs. NOT RUN: the 1e-12 rows (no hosted run either), sweep, main's reds, the other 16 mutants, the tracker merge in detail. All local edits are reverted and the worktree is removed; the checkout is clean at 70bacbec5e.
