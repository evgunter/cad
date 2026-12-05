certificate-decides: THE FIX-LIST REPORT (2 of 2): the PR body as it should read for head 0c8419b36d, in full. (A copy is in my container at /home/user/cd-logs/pr-body-0c8419b36d.md.)

## The defect and the cure

The chart lane sized every analytic face (cylinder, cone, sphere, torus, spindle) and chorded every rim such a face shares at `UNPROVED_HEADROOM` = ½ of δ, because a triangle the constrained triangulation makes on a trim chord point can reach past one lattice cell and nothing bounds by how much. The factor bounded nothing either: faces refused on the certificate at the headroom, and it cost about twice the triangles on every such face and every rim beside one.

`crates/mesh/README.md` `[mesh.sizing]` now reads: the step is a first guess, the coarsest the chart's cell bound allows at δ; the certificate decides. This PR makes the code say that.

- **Every chart-lane face sizes at δ.** `UNPROVED_HEADROOM`, `trimmed::face_target` and the chord pass's per-edge target go; the lattice, the arm steps and every rim chord read δ.
- **The correction, on every row that triangulates, in one home.** `crates/mesh/src/correction.rs` holds the rule, the budget, one pass's points and the condition under which they buy another round; the chart lane (`trimmed`) and the rectangle lane (`curved`) both read it. A triangle whose certificate reads over δ adds one point, and the face is triangulated again. The point is the middle of the triangle's side, among those that are no constraint, whose own chord stands farthest from the surface; a triangle of three constraint sides takes its inside point. On a ruled chart the longest side can lie along a ruling, where a point moves no certificate, so the side is chosen by its sag, one surface evaluation for each free side. It runs on analytic rows, spline rows (which corrected at the centroid before) and the rectangle lane's triangulation (which did not correct).
- **It fires on `Verdict::Exceeded` alone, and the reason is written at both sites.** `cert::verdict` answers `Exceeded` from the bound, δ and the rounding allowance, with no ε. The one verdict that reads ε is the choice between `Certified` and `Unresolved` inside the rounding band. A point added on `Unresolved` would let ε choose between two meshes, against `[tolerance.chordal]` and `[mesh.winding]`; so an unresolved triangle adds no point and its face refuses `RoundingUnresolved`. "Reads over δ" in `[mesh.sizing]` is `Exceeded`.
- **Its own budget.** `correction::MAX_CORRECTION_ROUNDS` = 6, a termination constant beside `trimmed::MAX_GRID_RETRIES`, which now counts only fold drops and shared-side splits. Past it the face refuses `CertificateExceeded`. It is a budget, not a proof. A face is triangulated at most 13 times before it is accepted or refuses (6 + 6 + 1; 7 before), said beside the constants.
- **A point that cannot be inserted refuses, on both lanes.** A correction's point at a vertex already there, or on a constraint, refuses the face `Triangulation`; nothing is merged or moved. The chart lane did this already; the rectangle lane skipped such a point silently and asked for it again every round, and now asks the triangulation where the point lies before it inserts it.
- **The order of the three cures is argued at the loop** (`trimmed`'s module docs, "The order of the three cures"): shared side, fold, correction. The correction is last because the other two decide whether the triangulation is one the lane could return at all, and a point added for a triangle the next rebuild removes would stay for good. Shared side ahead of fold is main's order from before; nothing argues it and no row holds it, and the doc says so. Three consequences are stated there as built: a fold at the last structural attempt refuses without a correction tried; a fold can drop a correction's point, which is then asked again under a new index; the fold and shared-side budget is one count across every correction round.
- **A side's middle is read through `geom::mid_param`**, the repo's one spelling of a bracket's middle (the `bracket-mid-by-hand` gate).

## The spur cap: what the review found, and how it is read

`mesh/tests/loops_the_meridian_guard_admits.rs` builds a rim-only sphere cap wearing a meridian strut, one stopping short of the pole and one reaching it. The first version of this PR said of the short one "the correction does not reach it within its budget" and kept its pin. The review scanned it over 96 cells (tip 0.02 to 1.0 short of the pole, δ 0.3 to 10⁻³; dev, default ε) and found that beside the two pinned cells the rectangle lane's correction certifies the cap's sphere face, after which the join's census panics ("chord segment … is an edge of N face triangles"). Reproduced here on all 96 cells:

| tree | `CertificateExceeded` | `UnresolvedWinding` | `Triangulation` | census panic |
|---|---|---|---|---|
| main at a497926d13 (no correction on this lane) | 75 | 0 | 0 | 21 |
| 1cfa09180c (the reviewed head) | 61 | 2 | 0 | 33 |
| the fix pass, before main was merged | 0 | 0 | 65 | 31 |

How it is read, with what a reader needs to contest it:

- **Neither spur body is a valid body.** `topo::validate` passes both and `topo::validate_closed` refuses both, `[ScaffoldingStrutVertex]`: the strut is minted by `EdgeCurveSpec::arc_of_circle`, a scaffold edge and not the face's wrap edge, and tier 2's check 2 (`validate.rs`) allows a valence-1 vertex only as a wrap edge's tip.
- **`tessellate`'s contract excludes them** (`tessellate.rs`, the function's doc): "The input is expected to be a closed solid at rest (tier 2, with tier-3 geometry); tessellation does not re-validate".
- **The census' own doc names this input** (`tessellate.rs`, above `unpaired_chord_segment`): "On an OPEN body — a tier-1-legal scaffolding strut, say, which `topo::validate` accepts and `validate_closed` rejects — a chord polyline exists that no face triangle can use twice, and this census reports it. That firing is a broken PRECONDITION, not the D2-row-5 kernel bug the assert is worded for."

So the first version changed which cells of an out-of-contract body get far enough to reach a documented precondition panic (21 to 33), and its sentence and the unit's ruling 4 ("the spur cap keeps refusing, and its pin stays") were wrong beside the two pinned cells. On the fix-pass head the third row's 65 come from the rectangle lane refusing a correction's point at an existing vertex: the cap's polygon is no box, so the triangulation's hull has sides that are no constraint, such a side keeps the sliver its own middle makes, and the sliver asks for the same middle again. A valid rectangle face's hull is its polygon, every side a constraint.

What this PR does about it:

- The test file's module doc says both bodies fail `validate_closed` and stand outside the contract, and what each row is therefore worth. The row is renamed `four_cells_of_two_strutted_caps_outside_the_contract_answer_as_pinned`; its two short-spur cells are re-pinned `CertificateExceeded` → `Triangulation` (the old value passes at 1cfa09180c, the new on this head) and its doc carries the scan and its history. No scan is committed: a row that pinned a panic is not wanted, and one that forbade it cannot pass yet.
- The unit file's ruling 4 is corrected in place, dated, with what it said and why it was wrong.
- **Not built here: the strut refused typed at mesh's door.** It is the right end state (the contract's "typed where cheaply detectable", the sibling of `EmptyLoop`) and it goes to `work/tesslane/mesh-walk-refuses-a-face-holding-a-lone-ring.md`, whose unit runs after PR 7573 on the same door, with the measurements above and two conditions written on that row: the door calls topo's own check and does not spell tier 2's rule a second time; and the pole-reaching spur refuses with the short one, the body that meshes being the valid seamed cap (a wrap edge, rim to pole and back). No builder of that cap exists in `mesh`'s tests, so the two "meshes watertight" pins stay on the pole-reaching strut until that unit writes one. All 21 of main's panics go with that unit, not with this one.
- **The walk's meridian guard is not the place**: `topo::surface_boundary::chart_image` reads the sphere face's loop the same for both spurs (cycle 4 half-edges, image 2, tips 1), and would read a valid seamed cap's wrap edge the same way.
- **Can a correction certify any other face into a patch that census refuses?** Argued, then run. The census counts uses of boundary chord segments; a correction's point is never on a constraint side (and a point that would land on one refuses), so a corrected patch uses each of its boundary segments exactly as its uncorrected one would. Run on this head: `chord segment` panics over the `mesh` suite at three ε and `sweep`'s meshing modules: none.

## The merges of main (985009a7b7, then 080fefddfe), and what the two changes move together

**The second merge (080fefddfe, 1,734 commits later) moved nothing of this unit's**: one conflict, `chords.rs` again (main's `ring.major_radius()`, `surface.revolved_radii()` and `half_angle.get()` on this unit's δ), and `mesh` whole with its slow set reads as before it, the one red the fold cell. What follows is the first merge.

Main moved 5,245 commits while this was in review, 54 of them under `crates/mesh/src` (the pole-side rule replaced by `repeat_columns`, a cone's gaps graded by `reach_graded`, the iso-rectangle lane). One merge commit; nine files conflicted, each resolved by meaning:

- `chords.rs`: main's `Radius` accessor on this unit's δ.
- `trimmed.rs`: main's `repeat_columns` reading this unit's δ steps; main's clearance row with its scan and `DELTA` const, at 0.0185, the lattice its 0.037 laid at the headroom (it passes there).
- `d9_mesh_goldens.rs`: this unit's table shape. `loops_the_meridian_guard_admits.rs`: this unit's module doc with main's sentence that import states the pole as a wrap edge's tip.
- `reach_probes.rs`: main's needle-funnel row whole. It meshes at every δ now (`reach_graded`), at δ sizing too, so the two cells the first version re-pinned as refusals no longer exist.
- `winding_rows.rs`, `route_rows.rs`: main's text, pins re-measured (below).
- `crates/viewer/tests/review_pick_r2.rs`: **deleted on main** (836b57c730, the pick-band rewrite), and the deletion is taken. The first version re-pinned that file's corpus pick tally for the change of sizing; the pin is gone with the file. **Nothing now holds the viewer's pick tally against a change of sizing.** What the viewer still holds against one is `display_budget`'s `cut_cylinder` probe counts, re-pinned here.
- One `work/tesslane` row: both sections kept.

Read on the merged tree, `mesh` with its slow set at ε `10⁻⁹`: no red is main's own (each row below passes on `origin/main` alone at main's value, shown by a run there), and no face of a valid body newly refuses. Pins the two changes move together:

- `d9_mesh_goldens`: `notched_wall` (main's PR 7543 moved it by ulps, this unit by δ) and `wide_tilted_above`; `tilted_above`, `tilted_below`, `holed_wall` and `wide_barred_wall` did not move.
- `route_rows`: the eight tilted-section digests and the slab's row of the K-stream table: the same bodies on the lattice at δ (116 vertices and 228 triangles at `x0 = 0.3`, 106 and 208 at `0.6`), each mesh checked.
- `winding_rows::the_cut_frustum…`: 165 thin triangles (229 on main at δ/2; 160 on this unit before main's graded rows).
- **`reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`, main's new row: [558, 420] triangles against main's [1226, 420].** The row is for one thing: `reach_graded` leaves a face a quarter turn round alone. Main pinned that as "the count it had before the grading existed", a count at δ/2; this unit coarsens that lattice, so the number moves. The row still holds what it is for: with the quarter-turn exemption taken out of `reach_graded` the half above reads 582, not 558.
- One row of this unit's own was lost to the merge and replaced: the property row sat at the budget's edge (below).

**A slowdown that was main's, found here and since fixed**: between the two merges, body construction through `geom_brep::pcurve_cache::spline_incidence::refined` was about 70 times slower (`lift_probes::the_spline_section_bodies_read_lifts_that_close` 15.9 s → 1,097 s on `origin/main` 985009a7b7 alone, three stack samples on one path). PR 8040 fixed it; on the second merged tree that row takes 123 s and the `quadric_pair_sections` rows minutes. It is why the rate below was taken with 27 `sweep` tests capped.

## The rectangle lane's correction: why it stays

No valid body found reaches it. Of the rectangle lane's 24,767 faces over the two suites none reads over δ at its first guess, and neither does any of the 1,218 bands of the two sweeps recorded on `work/tesslane/the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound.md`. That row is the refusal it answers: the lane's chord points need not be lattice nodes, a triangle beside one is no half cell, and nothing bounds it in closed form. The mechanism stays so that the day such a triangle reads over δ the face takes a point and not a typed refusal, as on the chart lane; `correction.rs`' module docs say this at the site. Its row forces a coarser first guess to run it. No natural body that reaches it could be built from what those sweeps cover.

## What was measured before it was built

Over the `mesh` suite with its slow set, `sweep`'s meshing modules and `step-import`, at ε `10⁻⁹`, `10⁻⁶` and `10⁻¹²` (the unit file's "Stage 1" section has the tables):

| point a triangle read over δ adds | faces lost on the certificate | most rounds (`mesh` / `sweep` / `step-import`) |
|---|---|---|
| centroid | 0 | 3 / 7 / 0 |
| middle of the longest free side | 0 | 3 / 7 / 0 |
| middle of the free side whose chord sags most (shipped) | 0 | 3 / 2 / 0 |

**How `sweep`'s meshing modules are counted**: the files of `crates/sweep/tests/` that name `tessellate`, `mesh::` or `differential` (grep, `all.rs` left out), 131 modules, and the tests nextest lists under those module prefixes, 934. The reviews counted 77 modules / 709 tests and 92 / 811 by filters of their own and reached the same faces.

**The most rounds is 3 of natural faces.** A forced first guess takes more: the chart lane's forced row (steps doubled) 4; a first guess four times coarse at δ 10⁻³ exactly 6; six to sixteen times coarse refuses at 6 and would mesh at 7 to 9. `MAX_CORRECTION_ROUNDS`' doc and the README's bullet mark the 3 as measured, of natural faces, held by no row.

**The rate.** Three countings, kept apart because they are not one number:

- *The reviews', on 1cfa09180c (before main was merged)*: 95 of 3,418 chart-lane faces over both suites take a round, 2.8% (cone 4.1%, cylinder 2.6%, sphere 2.0%, torus 5.5%, spline 0); `mesh` alone about 4%. The first version's "about 2%" and 2.4% were an earlier tree's.
- *Mine, by unique natural face, on the merged tree.* A temporary meter (removed again) wrote one line per lane call with the test's name and a fingerprint of the face (a hash of the surface's debug text, δ and the boundary polygon's point count); a unique face is one fingerprint per lane and kind, the forced rows' tests left out. `mesh` (slow set in, the four body-building rows out): 37 of 349 analytic chart-lane faces (cone 17 of 125, cylinder 16 of 154, sphere 1 of 49, torus 3 of 21); spline 0 of 1,227; rectangle lane 0 of 8,388. `sweep`'s meshing modules, with 27 tests stopped by a cap of 150 to 600 s for main's slowness and so missing (9 of `cylinder_sphere_frame`, 6 of `verbs_cylsph_opening`, 5 of `the_door_reads_seam_regions_as_tier_3_does`, 2 of `verbs_germarms2`, 1 each of `a_closed_conic_in_the_partners_face`, `a_near_right_angle_drum_pair`, `degree1_loft_slabs`, `one_segment_loop`, `verbs_cylcyl_r1_review_probes`): 22 of 729 (cone 1 of 4, cylinder 17 of 346, sphere 4 of 378, torus 0 of 1); spline and approx 0 of 1,890; rectangle 0 of 1,017. Both: 59 of 1,078, 5.5%. The fingerprint merges repeats of one face across tests, which removes many more uncorrected faces than corrected ones (1,078 against the reviews' 3,418), so this rate is not comparable with theirs as a rate; the corrected count is 59, with 27 tests missing, against their 95.
- *Mine, by lane call, on the merged tree*: `mesh` 80 of 996 analytic chart-lane calls (forced rows in), `sweep` 31 of 1,935; 111 of 2,931, 3.8%. The same meter and filter on the head before the merge read 75 of 1,185 in `mesh`: +5 calls, on a denominator main shrank by routing 171 cone calls elsewhere.

**No natural face takes more than 3 rounds on either tree**: in `mesh` one cylinder face takes 3 (the wide tilted wall) and every other corrected face 1; in `sweep` two sphere faces take 2.

What the merge changed, `mesh`, by test (calls, calls that take a round; every one a single round): `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta` 45, 0 → 27, 6; `a_cone_face_through_its_apex_meshes_at_every_scale_and_pose` 84, 0 → 42, 8; `a_cone_face_through_its_apex_meshes_on_the_cone_row` 20, 0 → 10, 1; `a_cone_face_bounded_by_a_section_ellipse_meshes_on_the_cone_row` 60, 14 → 30, 5; `a_ball_face_holding_a_tilted_ring_meshes_on_the_sphere_row` 18, 0 → 18, 2; `ringed_curved_faces_that_still_refuse_answer_by_cause` (torus) 27, 3 → 36, 6, on cells main added. Which of main's changes moved each first guess was not bisected: by the bodies, the cone rows' are faces at or through the apex a whole turn round (`reach_graded`'s), and the sphere row's is `repeat_columns`'; that is inference from the rows, not a measurement. None got worse by more than one round.

Work, release, one thread, nothing else running, two repeats, time in the face against the old δ/2 sizing, **on the tree before the rowless cylinder's final head and main were merged, and not re-taken since**:

| chart | faces | time | triangles |
|---|---|---|---|
| cone | 452 | 0.52 | 0.50 |
| cylinder | 1,819 | 0.74 | 0.71 |
| sphere | 858 | 0.56 | 0.53 |
| torus | 109 | 0.69 | 0.51 |

On that tree 80 faces took a round; 53 of them cost more time than their old mesh and end coarser (median 1.19 times, worst 2.6). A first guess of 0.9 δ does not remove them (65 faces still take a round, mostly others), so no family is sized finer. The owner's reading of the clause on these faces (PR 7486, 2026-11-23): "this still looks good to merge--the 'do extra work' is more centrally about the work of writing the code rather than of running it". Filed, as running-time improvements the clause does not owe: `a-correction-round-triangulates-and-certifies-the-whole-face-again` (P3) and `the-torus-arm-at-a-finer-first-guess-is-measured-on-two-bodies` (P4).

## What moves, and why each new mesh is right

Every chart-lane analytic face and every face sharing a rim with one is meshed at a target of δ where it was δ/2, with each triangle still certified within δ. **Nearly all end coarser; 13 faces of `mesh` hold more triangles**, each for a reason:

- 7 chart-lane cylinder faces of `rowless_cylinders` at δ 0.1: at δ their first triangulation joins two boundary points more than a column apart, the correction adds points (the six `CORRECTED` cells), and two triangles come with each.
- 4 cone faces, one triangle more each. The review counted them; which faces they are and why was not traced in this pass, and it is said here rather than guessed.
- 2 planar faces, 1 → 2 triangles: a line edge is split by the short-loop floor at δ 5·10⁻² and not at 2.5·10⁻².

Neighbours whose triangle count moved, re-taken on 1cfa09180c (`mesh`, ε `10⁻⁹`, faces moved over faces, ratio over the moved): planar 1,804 of 36,628 at 0.72; rectangle cylinder 28 of 8,163 at 0.75; rectangle sphere 26 of 3,107 at 0.99. `sweep`, on the earlier tree: planar 1,378 of 22,923 at 0.73; rectangle cylinder 34 of 3,130 at 0.74; rectangle sphere 87 of 2,339 at 0.76. Rectangle cone, torus, spindle and the walked faces: none. The chart lane itself, triangles over the sums in `mesh` on 1cfa09180c: cone 0.51, cylinder 0.73, sphere 0.48, torus 0.51.

No rectangle-lane, planar or walked face of a valid body newly refuses in any suite at any ε, and none takes a round.

Pins moved, each shown by a base run (the old value passes with the headroom at a half, the new value on this head):

- `d9_mesh_goldens`: `tilted_above`, `tilted_below`, `notched_wall` and `holed_wall` at δ 0.1 and 0.01 (the corpus's chart-lane cylinder walls), the same digests at ε `10⁻⁹` and `10⁻⁶` and at one and four threads (at `10⁻¹²` one corpus fixture does not build on main today, so the row stops before any digest; it held at all three ε before the merges). No other existing corpus body moved. **New in the corpus, two corrected bodies**, so a corrected face's bytes are pinned at each ε the corpus builds at. `wide_tilted_above` (the tilted cut at radius 100) at δ 3.927·10⁻² and 1: at the first its wall takes three correction rounds (`46044f30b3071cc2`, `2bd3f22e00673ba6` on the merged head). `wide_barred_wall` (`rowless`' pipe with a bar of half-width 0.6 through it) at δ 0.1 and 0.01: at the first its cylinder faces take ten points (`c0b644b29ebf9abc`, `3b23e13216db071e`). Before them no corpus body held a corrected face, and the goldens passed under both rule mutants.
- `route_rows`: the sphere faces under a tilted slab (eight digests) and the pipe cut on a tilt.
- `rowless_cylinders`: every cylinder face still holds Euler's count `n − 2 + 2h + 2p`. `a_cut_wall_is_its_boundary_points_alone` held `p = 0` on every wall at δ/2; at δ six cells take the correction and are pinned by wall and δ (two notches at 10⁻¹: 2 points; the comb of six: 10; the bars of half-width 0.6 and 0.9: 10 and 8; the notch beside the seam and two notches at 10⁻³: 1 each), every other cell `p = 0`. The two-hole row is renamed `two_holes_some_columns_apart_mesh_and_the_wider_gaps_by_the_correction`, for what its cells assert: at δ/2 its eight cells 1.5–1.6 columns apart took 4 points under a centroid; at δ those cells mesh at the first attempt, and the cells that refuse with the correction off are the ones 2.5 columns apart and the first `r = 10` cell, pinned at 4, 6, 5, 4 and 4 points (a centroid inserts 8 on the same cells). Its "one round each" is dropped: an integration row cannot read rounds. The notch-across-the-seam digests move. **The count pins hold the rule's present arithmetic, not a property of it, and say so where they stand.**
- `winding_rows::the_cut_frustum…`: thin triangles 229 on main → 165 on the merged head; the least height stays between 7·10⁻¹⁰ and 8·10⁻¹⁰ m.
- `reach_probes::crossing_rods…` holds only Euler's count now and passes unchanged; its prose's measured cost is restated at δ (worst `n = 22` at δ 0.5, 76 triangles).
- `trimmed::tests::a_lattice_laid_without_clearance…` (main's scan-found witness) runs at δ 0.0185, whose lattice is the one main's 0.037 laid at the headroom.
- `loops_the_meridian_guard_admits`: the two short-spur cells, as above.
- `viewer` `display_budget`: `cut_cylinder`'s largest probe 656 → 456 at δ 10⁻⁴ and 2,912 → 2,056 at 5·10⁻⁶ (triangles 712 → 512, 3,624 → 2,584); no other document's answer moved.

Base runs for the rows the rowless cylinder (PR 7526) pinned: on its head b448200999 its own pins pass (`rowless_cylinders`, `d9_mesh_goldens`, `crossing_rods…`, and the viewer's `cut_cylinder` at 656 / 2,912); on this head the values above.

## The rows that pin it

- `correction::tests::the_point_is_a_free_sides_middle_and_three_constraints_take_the_inside_point`: on one triangle whose side 0 sags most, all sides free takes side 0's middle; side 0 a constraint takes the free side that sags most of the rest and never side 0's; three constraints take the inside point and no middle. Before it nothing held "never on a constraint side": with the `free` filter removed no row went red.
- `correction::tests::a_sides_middle_is_off_the_other_two_sides_down_to_eight_epsilons`: how far down f64 a side's chart middle stays off the triangle's other two sides (heights from 1 down to eight epsilons of the base, coordinates to 10⁶), the premise "on a free side, so on no constraint" rests on.
- `correction::tests::a_pass_buys_a_round_only_below_the_budget_and_queues_a_location_once`: the loop tail's condition, once.
- `trimmed::tests::an_over_delta_first_guess_is_corrected_and_refuses_typed_without_the_correction` (the tilted pair of balls, sphere arm steps doubled): corrected within 1..=6 rounds and the mesh checks and encloses the body; with no round it refuses `CertificateExceeded`; with the fold and shared-side budget at nothing it still corrects (its own budget); at the arm's own steps no round runs and **some sphere triangle, sampled, stands farther than δ/2 from its sphere and none past δ**. That last replaces a ratio of two of the lane's own meshes (at δ and δ/2), which passed with the arm sized at δ/2; an arm sized at δ/2 leaves no triangle past δ/2 and reds the new reading.
- `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`: the one row of `mesh` that tells the rule from its two alternatives by outcome. The tilted pair at δ 10⁻², first guess four times coarse: the rule meshes it within the budget (4 rounds of 6 when pinned); a centroid and the longest free side's middle both end over δ at six rounds and refuse. It asserts the relation and not the count. Its first cell (δ 10⁻³, exactly six rounds) sat on the budget's edge and was lost to main's `repeat_columns`, which moves the sphere arm's first guess; the row's doc says so. It is one cell: on the rectangle lane's band at δ 10⁻³, six times coarse, the rule refuses at six rounds where a centroid meshes.
- `curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction` (a sphere band, grid steps doubled, δ 10⁻² and 10⁻³): corrected within the budget, refuses with none, no round at the lane's steps; **every sphere triangle of the corrected mesh, sampled 45 times, stands within δ of the sphere** (it asserted only `check_mesh` before).
- `d9_mesh_goldens`' `wide_tilted_above` and `wide_barred_wall`: corrected faces' bytes.
- Not held by a row, and said at the sites: the rectangle lane's refusal of a correction point on a constraint (no body reaches it; the strutted cap reaches the at-a-vertex arm); shared side ahead of fold; the 3 rounds of natural faces.

## Test seams

Three thread-locals in `correction::tests` and one in `trimmed::tests`, each with why a row cannot do without it: `STEP_SCALE` (one, read by both lanes through `correction::first_guess`; there were two, and a `cfg(test)` / `cfg(not(test))` pair in `grid_counts`), `ROUNDS` (the budget override), `USED` (rounds a face ran: a mesh does not say), and `trimmed`'s `LAST_ATTEMPT` (the structural budget). `correction::tests::forced` sets and restores them. `curved` no longer calls into `trimmed::tests`.

The chart lane's `free` (three `exists_constraint` lookups) and its three arrays are now computed only for a triangle read over δ, as on the rectangle lane; it was built for every kept triangle.

## Mutants, on the merged head 0c8419b36d

Each over `mesh` less the four body-building slow rows (565 tests, dev, ε `10⁻⁹`), the tree restored after each. The standing fold red is left out of each list. The rule mutants' `sweep` rows were read on the fix-pass head before the merges.

| mutant | caught by |
|---|---|
| the correction off (both lanes) | 18 rows: the three forced rows (`trimmed::…an_over_delta_first_guess…`, `trimmed::…a_first_guess_four_times_coarse_meshes_under_the_rule`, `curved::…an_over_delta_grid…`), `correction::tests::a_pass_buys_a_round…`, both `d9_mesh_goldens` rows, `m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta`, both `rowless_cylinders` count rows, eight `reach_probes` rows (`a_ball_face_holding_a_tilted_ring…`, `a_cone_face_bounded_by_a_section_ellipse…`, `a_cone_face_met_on_its_axis…`, both `a_cone_face_through_its_apex…`, `a_cone_wall_holding_a_ring…`, `a_notched_or_holed_pipe_wall_meshes`, `a_ring_stored_a_period_away…`), and the strutted cap's four cells |
| the correction's rounds counted against `MAX_GRID_RETRIES` | `trimmed::…an_over_delta_first_guess…` (its own-budget assertion) |
| the point at the centroid | `correction::tests::the_point_is_a_free_sides_middle…`, the property row, both `d9_mesh_goldens` rows, both `rowless_cylinders` count rows, the strutted cap's cells; `sweep` `snowman::two_cut_ins_on_one_face_build_in_either_order` |
| the point at the middle of the longest free side | the same seven, and `trimmed::…an_over_delta_first_guess…`; `sweep` `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` |
| the `free` filter dropped (a constraint side may be chosen) | `correction::tests::the_point_is_a_free_sides_middle…` |
| a constraint side preferred | 12 rows, each a typed refusal or a pin and none a census panic: the rule row, the three forced rows, both goldens rows, both `rowless_cylinders` rows, `m5_pr11_trimmed::a_wide_tilted_cylinder…`, two `reach_probes` rows, the strutted cap's cells |

The first run of the correction-off mutant was thrown away: it executed a stale binary built from main's tree in the shared build directory (no rebuild; this unit's own tests were missing from its listing, which is how it was caught) and was run again. Before the merges `wide_tilted_above`'s digest did not move under the longest-side mutant, which is why the corpus holds a second corrected body; on the merged head the goldens red under both rule mutants.

## §5 sweep

Shape 1, a lane sizing below δ by a typed share (`delta *`, `* 0.5`, `_SHARE`, `share`, "share of δ" over `crates/mesh/src`):

- `trimmed::UNPROVED_HEADROOM` and `face_target`: removed here.
- `nurbs_cert::LATTICE_SHARE` (½): the spline lattice's share, solved with its sliver theorem so the sliver lands at δ; a derived split, with its own open row (`the-nurbs-lattice-share-is-not-chosen-by-measurement`). Not this unit.
- `sizing::sphere_grid_steps`' `half = target * 0.5` and `sizing::torus_grid_steps`' `share = target / (2(1 + β))`: each is the cell bound's own split of the target between its two axes, pinned with equality (`sphere_grid_steps_land_the_worst_triangle_at_delta`, `torus_grid_steps_meet_the_bound_with_equality`), so the cell's worst triangle lands at δ. Not a factor.
- `cert::ALLOWANCE_SHARE`: rounding, not sizing. Not this unit.
- `chart_table`'s `0.5 * cone_chord_sag`: a derived radius below which a cone row moves no bound. Not a factor.

What that pattern cannot see: a share hidden inside a step function, or a lane that triangulates without correcting. Shape 2, every site that reads a certificate verdict (`FaceVerdict::new`, `.refusal(`):

- `trimmed::TrimmedFace::attempt`: corrects (this PR).
- `curved::tessellate_curved`: corrects (this PR).
- `trimmed::walk_face` (the walked lane): no triangulation and no correction; every triangle is held at δ by the walk's theorems (`sizing::sagitta_step`, `cone_grid_step`), and one over δ refuses at once. `CertificateExceeded`'s doc now says what the refusal means per lane.
- The planar lane reads no certificate: its triangles lie on their plane.

Shape 3, prose that argues the correction's point from a centroid or from "inside its triangle" (`centroid|inside its triangle|refinement` over `crates/mesh/src`): ten sites in `trimmed.rs` (the module docs' metric paragraph, the clearance paragraph, the lattice comment, `Next`, `Emitted`, `inside_point`'s doc, `attempt`'s doc, the two insertion comments, `emit`'s doc), `chart_table.rs`' cylinder row doc, `nurbs_cert.rs`' "No column snap" paragraph. Each now says the point is on a side. The hits left are the shared-side cure's inside point, which is a centroid, and `planar.rs`' own history.

The step functions in `sizing.rs` each take the target as given, and every caller now hands them δ.

## What still refuses

- **Two cells fold on this head that mesh on main, both a trim beside a sphere's pole, and both are unclassed until the integration with PR 7573**: neither is re-pinned.
  - `mesh` `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`: the near-pole tube on the ball (A the tube), A ∪ B, δ 5·10⁻³: `Folded(Sphere)` where the row holds `Meshed`. Red on this branch since the first version; it is the hosted slow-set red.
  - `sweep` `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`: trimmed, δ 10⁻³, a ∪ b, one sphere face, `FoldedTriangle`. Green on this branch before main was merged and green on `origin/main` alone; main's change of the sphere arm's first guess and sizing at δ fold it together.
  - `sweep` `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` (the second body at δ 4·10⁻², its four sphere faces): the same class, red since the first version.
  **The correction is not consulted there**: in `attempt` the fold arm returns before it, so a face that folds through its last structural attempt never tries a correction, whatever its certificate reads. Their cure is the fold's own, from `tesslane/join-split` (PR 7573). Classing them takes that merge itself: tried on a scratch worktree, it conflicts in 20 hunks of `trimmed.rs` and one of `curved.rs`, so it is the integration and is done there. If a cell still folds on the integrated tree it is a real interaction and is reported with its triangle before anything is repaired.
- Every refusal that refused before, by the same cause.
- Main's own reds, each shown red on `origin/main` 080fefddfe alone and none touched: the 13 `sweep` rows and the four ε `10⁻¹²` `mesh` rows listed under "What ran".

## Open, owed at the integration with PR 7573

Measured on a scratch tree: PR 7573's fold cure (commit 4922edde4a) with this unit ported onto it by hand, without the rowless cylinder under it, dev profile, ε `10⁻⁹`. All five folded meshings mesh there. Open from that tree, to be read on the integrated one in this order: the five folds mesh, one digest at three ε; the spur scan; rounds per chart with the same face counts (the scratch tree's rate was 51% of faces, 1,051 of 2,047 taking one round; if that stands, the work table and the README's bullet both fall); the two `bisector_nodes` volume-oracle rows (`an_oblique_seam_near_a_node_builds`, `equal_cylinders_with_meeting_axes_build_every_operation_at_the_closed_forms`), whose half percent both reviews read as a fit (a prism inscribed with every chord at δ loses (4/3)(δ/r) = 0.53% at r 0.5 and δ 2·10⁻³), so a per-triangle sampled distance is taken on those two bodies first and the row's number re-derived from δ·A; `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`, which the reviews read at δ 5·10⁻³ on the reviewed head (six sphere faces folding on the first pass, no rebuild, worst certificate 0.8935 δ) and which is red as a row on the merged head at δ 10⁻³ (above); and the crossing rods' cell by name.

## What ran, on which tree

Head 0c8419b36d: the fix pass, main merged twice (985009a7b7, then 080fefddfe). The fold cure (PR 7573) is another unit's and is NOT merged in. The whole list ran on that pushed tree after its last commit, dev profile, 4 cores:

- green: `cargo fmt --all --check` and the benches'; `work.py lint`; `scripts/run-gates.sh`; `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`; clippy with `-D warnings` on the workspace less `viewer`, on `viewer`, and on `mesh --features budget`.
- `mesh` whole with its slow set (578 tests): ε `10⁻⁹` 577 pass; ε `10⁻⁶` 577 pass; the one red both times `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` (the fold cell). ε `10⁻¹²`: 572 pass. Its six reds: the fold cell; `d9_mesh_goldens` (both rows) and `the_one_slit_band::a_filleted_holes_one_slit_band…`, whose fixture does not build at that ε ("the rim fillets: BlendRefusal"), and `perf1_torus_sizing::torus_sizing_sweep…`, main's pinned kernel-limit row, all four red on `origin/main` 080fefddfe alone at that ε; and `quadric_pair_sections::two_rods_crossing_build_and_mesh`, which I stopped after 69 minutes (a body-building row; it passes at the other two ε in 290 s).
- `cargo test -p mesh --features budget --no-fail-fast`: the lib 259 of 259; `tests/all.rs` 321 of 322, the fold cell.
- `viewer`, whole suite: 1,314 of 1,314.
- `sweep`'s 131 meshing modules, ε `10⁻⁹`, uncapped: 948 of 963. Of its 15 reds, 13 are red on `origin/main` 080fefddfe alone, same modules, same run: `a_spiric_cut_far_off_and_turned_reads_as_at_home` (six rows), `bisector_nodes` (three: `a_rim_near_a_node_answers_alike_in_either_operand_order`, `an_edge_near_a_node_crosses_through_the_bisector_planes`, `the_near_node_poses_at_the_witness_band`), `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`, `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`, `review_arm_vs_reach_probes::review_curved`, `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`. The other two are the fold cells, green on main alone: `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` and `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`.
- `chord segment` panics (the join's census) in any of those runs: none.

Not run on this head: `step-import`, the tour, `editor-core` (each ran on an earlier tree of this branch, red only on main's rows then); `sweep` at ε `10⁻⁶` and `10⁻¹²`; hosted CI covers them.

## Closed and filed

- `the-trimmed-cylinder-lane-has-no-worst-triangle-theorem`, `the-trimmed-sphere-arm-has-no-worst-triangle-theorem` and `one-containment-lemma-for-an-oblique-boundary` close as not owed, each with its own sentence and a pointer to the unit file, which holds the one account (the closing text was one paragraph in three files, with a rounds claim from an earlier tree). The last one's unsettled bullet, that `nurbs_cert::LATTICE_SHARE`'s doc and the debt rows contradict each other about adjacent chord points of a slanted trim edge, is moved to the open row `the-nurbs-lattice-share-is-not-chosen-by-measurement` and not closed.
- `the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound` opens as a measurement, TESSLANE's, taken after this unit and PR 7573 are both on main.
- `mesh-walk-refuses-a-face-holding-a-lone-ring` gains the strut's refusal, its two conditions and the scan.
- Filed: the two rows above (P3, P4); the near-pole fold's evidence at δ on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.
- `work/tesslane/log.md` held the 2026-11-22 "From PROFILE" entry twice, a merge artifact; it is one copy.
- `crates/mesh/README.md`'s other constants gain `correction::MAX_CORRECTION_ROUNDS`, its 3 marked measured; the `[mesh.sizing]` clause is the owner's text from PR 7486, untouched.
