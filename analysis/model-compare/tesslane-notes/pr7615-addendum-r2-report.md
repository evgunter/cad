PR 7615 addendum: FINAL. Head 8851f0af83, base 8c59af5f8e (the main it holds).

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The fixes are one row (M1), a half-finished oracle sweep (M2) and PR-body prose (M3); none changes a mesh.

**Rebuilt:** the container persisted. I rebuilt only the head tree and a base worktree, with local instrumentation:
- a per-face lane log and a rounds log;
- a per-attempt trace in `trimmed::TrimmedFace::attempt` (fold / correction / accept, worst certificate);
- a log of `join::census`'s split list per face;
- a share print plus a five-cell probe in `snowman.rs`.
All removed; nothing committed.

## Rulings
- **R-A: agree.**
  - The lat 68° δ 0.1 cell's split list is empty on every face. So neither the trigger nor the foot acts, and the mesh is the same under the chart-midpoint mutant (share 0.2437 both ways).
  - The midpoint mutant (`join::point_at` foot → `None`) makes all three witness cells refuse `FoldedTriangle`: lat 68° δ 0.05 (splits 6 and 9 sides), lat 70° δ 1 and δ 0.3 (splits 56 and 30).
  - At the foot those three mesh at 0.6576, 0.5824 and 0.5824. So the row still detects the foot.
  - The lat 45° δ 0.3 cell has an empty split list and 0.2383; nothing in the row is refused, open or non-positive.
  - The 30 two-face cells read 0.6732 to 0.8577, as the doc says.
  - Lat 68° at δ 0.03 is no witness: empty split list, and it meshes under the mutant (0.7375).
- **R-B: agree.** I would merge a rule held by one fitted cell, since the docs no longer claim it is better. One sentence is left (N1).
- **R-C: agree.** Keeping both arms as typed refusals is fail-loud, and the alternative was a silent skip that only refuses later under another cause. The 245 cells are a sample of forced first guesses, not a search aimed at the arms, and the docs say "searched" (N2). My mutant (the rectangle lane skips instead of refusing) reds only the strutted cap's row, as the doc says.
- **R-D: agree on four of the five; the fourth claim is unheld by any row (M1).**
  - Against the code (`trimmed::TrimmedFace::attempt` ~1110–1126, the loop at ~742), within one attempt:
    - the fold is read before the correction;
    - a fold at its budget's end refuses before the correction is reached;
    - no cure removes a point (no dropped set);
    - two counts in `Rounds`;
    - fold, correction, fold is possible across attempts.
  - Traced `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`:
    - every attempt read fold or accept, with **no correction round on any sphere meshing**;
    - worst certificate 0.9523 δ;
    - fold-only rebuilds of 4 rounds (3 meshings) and 6 rounds, the rest none.
  - My grouping merged parallel meshings, so I count 22 sphere meshings, not 24. The content is consistent with the PR.
  - **"Two budgets are two counts" is held by no row (M1).**

## Claims
1. **Held.**
   - `mesh` with its slow set (less `quadric_pair_sections`): head 582/582 at ε 1e-9 and 1e-6; base 576/576 at 1e-9.
   - Head at ε 1e-12 reds only `d9_mesh_goldens` (both rows), `the_one_slit_band…` and `perf1_torus_sizing…`.
   - 0 `chord segment` panics anywhere.
   - Per-face differential at ε 1e-9: no face lost.
     - Unchanged: walked, spline, and rectangle cone, torus and spindle faces.
     - No rectangle or planar face moved without its boundary moving.
     - Chart lane head/base: cone 0.50, cylinder 0.75, sphere 0.51, torus 0.51.
   - No chart-lane face sizes below δ: `UNPROVED_HEADROOM`, `MAX_GRID_RETRIES`, `face_target` and `first_guess(` are all absent.
   - Not run: the 636-cell cap class and the bored ball.
2. **A to N.**
   - **A:** done; I re-built the seamed cap valid and meshing.
   - **B:** done. `BEYOND_THE_BOUNDARY` matches my rounds log: four faces with one round each (bar 0.6 ×2, the two δ 1e-3 notch cells).
   - **C:** done.
   - **D:** `correction::fires`, and the `Unresolved` mutant reds the new unit row only.
   - **E:** said at the site.
   - **F and G:** my forced probe on this seam gives 300 cells, 283 Ok and checked, 17 `CertificateExceeded`, **0 panics**. The rims now read `first_guess_target`.
   - **H:** done. **I:** done (N1 aside). **J and L:** mostly done (N3). **M:** done (`correction::tests::farthest_from_its_sphere`). **N:** done.
3. **Pins:** I did not re-run either unit alone. `d9_mesh_goldens` passes on head at 1e-9 and 1e-6.
4. **What moves:** consistent with my log on this base. The base being 8c59 rather than 080fefddfe does not matter for these counts.
   - My base is 8c59, and the per-face totals agree in direction.
   - The 18-record list was taken against 080fefddfe. Its claim is relative to main, and main changed `curved`/`walk` only in docs and PR 8301's row floor, so the attribution stands.
   - What does not stand is the PR body's own "Pins moved" bullet (M3).
5. **Mutants**, whole `mesh` less the body-building rows:
   - correction off: 19 rows red, as claimed;
   - centroid: 7, as claimed;
   - `Unresolved` fires too: 1 (the unit row);
   - rectangle lane skips instead of refusing: 1 (the strutted cap);
   - **a correction round that also spends the fold count: 0 (M1).**
6. **Held.** `grid_counts` carries both `row.steps(correction::first_guess_target(delta))` and PR 8301's floor. `the_football_revolves` is 17/17 at ε 1e-9, 1e-6 and 1e-12.
7. Mostly held (N3). README line 140 names `MAX_FOLD_ROUNDS`, where main also has `MAX_GRID_RETRIES`, which the integration removed.
8. **What ran where.**
   - The four ε-1e-12 reds are as said.
   - On the targeted `sweep` set (`snowman`, `spheres_crossing…`, `tilted_sphere_pair`, `the_football_revolves`, `bisector_nodes`; 104 tests) the head reds only the three `bisector_nodes` rows (`a_rim_near_a_node…`, `an_edge_near_a_node…`, `the_near_node_poses…`).
   - Those three were red on main 080fefddfe in my last base run. I did not re-run them on 8c59. All fold rows are green.
9. **CI 47518510301.** Lint, app, mesh-budget and viewer are green. `test (kernel)` is red only on those three `bisector_nodes` rows, which CI selected because this PR edits `bisector_nodes.rs`. They are main's by my 080fefddfe run.
10. `work.py lint` is ok. I read the P3 row only.
11. **Unnamed breakage (M2):** the `bisector_nodes` fit is half replaced.

## Findings
- **M1. MINOR, DEMONSTRATED.** No row holds "the two budgets are two counts" (`trimmed.rs`, "The order of the two cures").
  - Mutant: `rounds.folds += 1` added after `rounds.corrections += 1` in `TrimmedFace::attempt`.
  - Zero rows red over all of `mesh`.
  - The forced row's own-budget assertion (fold budget at zero) shows a correction does not need the fold budget, not that it does not spend it.
  - The PR's "counted against the fold budget: 1 row" is a different mutant, one that gates the correction on the fold count.
- **M2. MINOR, BY-INSPECTION.** The half-percent fit is replaced only in `bisector_nodes::assert_volume` (now `check_volume` at δ·A).
  - `bisector_nodes::mesh_agrees` (~line 1976) still asserts `5e-3 * v`, and so does the slanted-bores loop at ~2089.
  - The PR body says the fitted half percent "is replaced". This is a half-fix of a class.
- **M3. MINOR, BY-INSPECTION, PR body.**
  - "Pins moved", the `rowless_cylinders` bullet, still describes six cells taking the correction (two notches 2, comb 10, bars 10 and 8). That contradicts its own integration section and `BEYOND_THE_BOUNDARY`.
  - The forced row's bullet still says "the fold and shared-side budget".
  - The neighbours' table is still the one taken on 1cfa09180c.
- **N1. NOTE.** `correction::point`'s doc says "the side chosen is the one whose split lowers the reading". That is an effect no measurement shows, beside the new "not shown better" paragraph.
- **N2. NOTE.** `curved.rs` (~511–522) and `correction`'s module doc say "searched". The 245 cells are a grid of forced guesses over seven bodies.
- **N3. NOTE (J/L leftovers).** `curved.rs` keeps "with the old silent skip in its place" and the count "245 cells, 154 of them corrected". The strutted-cap doc keeps "about two cells in three".

## Style
Questions exercised: Q1 (one home, the sampler), Q2, Q3 (M1, the property row), Q4 (M2's sibling sites), Q5 (N1, N2), Q6.

Rubric unchanged: idiom/structure 4, test quality 3, doc/comment honesty 4.

## What I executed and what I only read
- Executed: everything above.
- Read only: the merge resolution in `trimmed.rs` and `curved.rs` (by `grep`, on the loop and `emit`'s tail).
- Not run: base `sweep` on 8c59, `sweep` at ε 1e-6 and 1e-12 beyond the football file, the 636-cell cap class, the bored ball, the pins on either unit alone, `step-import`, the tour, `viewer`, `editor-core`, and clippy, fmt and the gates locally (CI's lint job is green).
