## The defect and the cure

The chart lane sized every analytic face (cylinder, cone, sphere, torus, spindle) and chorded every rim such a face shares at `UNPROVED_HEADROOM` = ½ of δ, because a triangle the constrained triangulation makes on a trim chord point can reach past one lattice cell and nothing bounds by how much. The factor bounded nothing either: faces refused on the certificate at the headroom, and it cost about twice the triangles on every such face and every rim beside one.

`crates/mesh/README.md` `[mesh.sizing]` now reads: the step is a first guess, the coarsest the chart's cell bound allows at δ; the certificate decides. This PR makes the code say that.

- **Every chart-lane face sizes at δ.** `UNPROVED_HEADROOM`, `trimmed::face_target` and the chord pass's per-edge target go; the lattice, the arm steps and every rim chord read δ.
- **The correction, on every row that triangulates, in one home.** `crates/mesh/src/correction.rs` holds the rule, the budget, one pass's points and the condition under which they buy another round; the chart lane (`trimmed`) and the rectangle lane (`curved`) both read it. A triangle whose certificate reads over δ adds one point, and the face is triangulated again. The point is the middle of the triangle's side, among those that are no constraint, whose own chord stands farthest from the surface; a triangle of three constraint sides takes its inside point. On a ruled chart the longest side can lie along a ruling, where a point moves no certificate, so the side is chosen by its sag, one surface evaluation for each free side. It runs on analytic rows, spline rows (which corrected at the centroid before) and the rectangle lane's triangulation (which did not correct).
- **It fires on `Verdict::Exceeded` alone, and the reason is written at both sites.** `cert::verdict` answers `Exceeded` from the bound, δ and the rounding allowance, with no ε. The one verdict that reads ε is the choice between `Certified` and `Unresolved` inside the rounding band. A point added on `Unresolved` would let ε choose between two meshes, against `[tolerance.chordal]` and `[mesh.winding]`; so an unresolved triangle adds no point and its face refuses `RoundingUnresolved`. "Reads over δ" in `[mesh.sizing]` is `Exceeded`.
- **Its own budget.** `correction::MAX_CORRECTION_ROUNDS` = 6, a termination constant beside `trimmed::MAX_FOLD_ROUNDS` (PR 7573's fold budget; that unit's refinement budget `MAX_GRID_RETRIES` is gone, the correction's budget standing where it stood). Past it the face refuses `CertificateExceeded`. It is a budget, not a proof. A face is triangulated at most 13 times before it is accepted or refuses (6 + 6 + 1), said beside the constants.
- **A point that cannot be inserted refuses, on both lanes.** A correction's point at a vertex already there, or on a constraint, refuses the face `Triangulation`; nothing is merged or moved. The chart lane did this already; the rectangle lane skipped such a point silently and asked for it again every round, and now asks the triangulation where the point lies before it inserts it.
- **The order of the two cures is argued at the loop** (`trimmed`'s module docs, "The order of the two cures"): fold, then correction. With PR 7573 integrated the lane's loop has two cures, not three: a side two faces can both make is cut where `tessellate` joins the patches (`mesh::join`), and the fold is split by a point inside it and drops nothing. The correction is second because the fold decides whether the triangulation is one the lane could return at all, and a point added for a triangle the fold's split takes away would stay for good. Stated there as built: a fold at the fold budget's end refuses without a correction tried; neither cure removes a point, so a correction's point outlives every later fold round; the two budgets are two counts, and the fold's runs across every correction round.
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

- The test file's module doc says both bodies fail `validate_closed` and stand outside the contract, and what each row is therefore worth. The row is `a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned`; its two short-spur cells are re-pinned `CertificateExceeded` → `Triangulation` (the old value passes at 1cfa09180c, the new on this head). Its doc describes the tree; the scan's history is the table above. No scan is committed: a row that pinned a panic is not wanted, and one that forbade it cannot pass yet.
- The unit file's ruling 4 is corrected in place, dated, with what it said and why it was wrong.
- **Not built here: the strut refused typed at mesh's door.** It is the right end state (the contract's "typed where cheaply detectable", the sibling of `EmptyLoop`) and it goes to `work/tesslane/mesh-walk-refuses-a-face-holding-a-lone-ring.md`, whose unit runs after PR 7573 on the same door, with the measurements above and two conditions written on that row: the door calls topo's own check and does not spell tier 2's rule a second time; and the pole-reaching spur refuses with the short one, the body that meshes being the valid seamed cap (a wrap edge, rim to pole and back). **Corrected by the delta review: a builder of that cap exists** (`the_one_face_ball::wrap_tip_hemisphere`, and the review built wrap-edge caps at y ≥ 0, 0.3, 0.5, 0.8, 0.95, 0.99, a cone cap and the one-face ball, all valid at tier 2 and 3 and watertight at δ 2 to 10⁻³). The earlier sentence here, in the test file and on the tracker row said none did; all three are corrected, and the two "meshes watertight" pins are on the valid seamed cap, not on the pole-reaching strut. All 21 of main's panics go with that unit, not with this one.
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

Every chart-lane analytic face and every face sharing a rim with one is meshed at a target of δ where it was δ/2, with each triangle still certified within δ. **Nearly all end coarser. On the integrated tree 18 patch records of `mesh` hold more triangles than on main** (per-face log of every `tessellate` call of the suite on both trees, ε `10⁻⁹`; 15,606 matched face keys), each attributed from the lane's rounds and the join's split list for that face and not by guess:

- 4 chart-lane cylinder faces of `rowless_cylinders::a_cut_wall_is_its_boundary_points_alone` at δ 0.1 (22 or 23 → 26 triangles). Two are the bar of half-width 0.6: **the correction**, one round on each face. Two are the bar of half-width 0.9: **the join's split** (PR 7573's), three sides on each face, no round.
- 2 planar faces of the same row at δ 0.1 (2 → 4): the join's split, one side each.
- 10 planar records of `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` (13 → 22, 30 → 61, 80 → 166) and 2 of `a_ringless_cone_face_near_its_apex_meshes_sound` (11 → 28): the join's split of the plane's sides (20, 55 and 9 sides), no round.
- No cone face holds more than on main. The four cone faces the review counted on the earlier head (25 → 26) took one shared-side point there, no round; with the lane's shared-side insert retired they do not.

So of the faces that grow, two grow by this unit's correction and the rest by PR 7573's split. The earlier text here gave seven cylinder faces to the correction and left the cone faces untraced; the review's per-face reading corrected both.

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
- `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`: one cell where the rule meshes a body its two alternatives refuse (the tilted pair at δ 10⁻², first guess four times coarse; 4 rounds of 6 when pinned; a centroid and the longest free side's middle end over δ at six rounds). It holds that a change of rule is seen, and asserts the relation and not the count. **It is a fit to that cell and shows no better rule**: on the delta review's grid about it (δ 10⁻², 3·10⁻³, 10⁻³ by 1.5, 2, 3, 4, 5, 6, 8 times coarse) the rule meshes 11 of 21, a centroid 10, the longest side 4; only the rule meshes at 4 cells and only a centroid at 2; at δ 10⁻² three times coarse the rule ends `FoldedTriangle` after six rounds where a centroid meshes in five. The rule stays because nothing measured prefers another; the row's doc and `correction::point`'s say it is not shown better, and `work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md` (P3) carries the grid, cited as the review's and not reproduced. Its first cell (δ 10⁻³, exactly six rounds) sat on the budget's edge and was lost to main's `repeat_columns`.
- `curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction` (a sphere band, grid steps doubled, δ 10⁻² and 10⁻³): corrected within the budget, refuses with none, no round at the lane's steps; **every sphere triangle of the corrected mesh, sampled 45 times, stands within δ of the sphere** (it asserted only `check_mesh` before).
- `d9_mesh_goldens`' `wide_tilted_above` and `wide_barred_wall`: corrected faces' bytes.
- Not held by a row on a valid body, and said at the sites (`correction`'s "A point that cannot be inserted", and the check in `curved`): the rectangle lane's two refusals of a correction's point. *At a vertex*: reached only by the strutted cap, a body outside the contract; a search of 245 cells (a ball, two sphere wedges, a cone, a donut, the seamed hemisphere and a hemisphere wedge, five δ from 0.3 to 10⁻³, first guesses 1.5 to 10 times coarse, 154 of them corrected) found no valid body that reaches it, and a build that skips the point where this one refuses answers every cell alike. *On a constraint*: reached only with the rule changed to prefer a constraint side, where it refuses typed. **So on valid bodies a build without either arm survives the suites**; the refusals stay typed, and the docs claim no more than this. Also unheld: the most rounds a natural face took.

## Test seams

Three thread-locals in `correction::tests` and one in `trimmed::tests`, each with why a row cannot do without it: `STEP_SCALE` (one, read by both lanes through `correction::first_guess_target`; there were two, and a `cfg(test)` / `cfg(not(test))` pair in `grid_counts`), `ROUNDS` (the budget override), `USED` (rounds a face ran: a mesh does not say), and `trimmed`'s `LAST_ATTEMPT` (the structural budget). `correction::tests::forced` sets and restores them. **The first-guess seam coarsens the target, not the steps** (δ times the scale's square, so the rims and the grid coarsen together and every structural cap, `sizing::MAX_ANGULAR_STEP` among them, still holds): as first built it scaled the steps past that cap, and the delta review showed valid bodies panicking in the census (the ball and the one-face ball at four times and a budget of nothing) and tripping `curved`'s fan assertion (a wrap cap at 8 and 10 times). Re-probed over 245 cells with the seam as it is: no panic. The forced rows' sampled oracle has one home, `correction::tests::farthest_from_its_sphere`. `curved` no longer calls into `trimmed::tests`.

The chart lane's `free` (three `exists_constraint` lookups) and its three arrays are now computed only for a triangle read over δ, as on the rectangle lane; it was built for every kept triangle.

## Mutants, re-counted on the integrated tree (32dd21f5eb: this unit, main with PR 7573)

Each over `mesh` less the four body-building slow rows (580 tests, dev, ε `10⁻⁹`), the tree restored after each; every run's listing holds this unit's own rows (the check for a stale binary). Counts are of this run and replace the earlier table's.

| mutant | red rows | caught by |
|---|---|---|
| the correction off (both lanes) | 19 | the three forced rows (`trimmed::…an_over_delta_first_guess…`, `trimmed::…a_first_guess_four_times_coarse_meshes_under_the_rule`, `curved::…an_over_delta_grid…`), `correction::tests::a_pass_buys_a_round…`, both `d9_mesh_goldens` rows, `m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta`, both `rowless_cylinders` count rows, nine `reach_probes` rows (`a_ball_face_holding_a_tilted_ring…`, `a_cone_face_bounded_by_a_section_ellipse…`, `a_cone_face_met_on_its_axis…`, both `a_cone_face_through_its_apex…`, `a_cone_wall_holding_a_ring…`, `a_notched_or_holed_pipe_wall_meshes`, `a_ring_stored_a_period_away…`, `ringed_curved_faces_that_still_refuse_answer_by_cause`), and the strutted cap's row |
| a correction's round counted against the fold budget | 1 | `trimmed::…an_over_delta_first_guess…` (its own-budget assertion) |
| the point at the centroid | 7 | `correction::tests::the_point_is_a_free_sides_middle…`, the one-cell row, both `d9_mesh_goldens` rows, both `rowless_cylinders` count rows, the strutted cap's row |
| the point at the middle of the longest free side | 8 | the same seven, and `trimmed::…an_over_delta_first_guess…`. Under it the strutted cap's δ 0.1 cell reaches the census panic: the out-of-contract body, no valid one |
| the `free` filter dropped (a constraint side may be chosen) | 2 | `correction::tests::the_point_is_a_free_sides_middle…`, `curved::…an_over_delta_grid…` |
| a constraint side preferred | 12 | the rule row, the three forced rows, both goldens rows, both `rowless_cylinders` rows, `m5_pr11_trimmed::a_wide_tilted_cylinder…`, `reach_probes::a_notched_or_holed_pipe_wall_meshes` and `a_ring_stored_a_period_away…`, the strutted cap's row; each a typed refusal or a pin |

No `chord segment` panic in any mutant run but the one named. **A build that skips a point where the rectangle lane refuses it is not in this table and survives on valid bodies** (the 245-cell search above). The rule mutants' `sweep` rows (`snowman::two_cut_ins_on_one_face_build_in_either_order` under the centroid, `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` under the longest side) were read on the fix-pass head and not re-run here. An earlier run of the correction-off mutant executed a stale binary from the shared build directory and was thrown away; that is why each listing is checked.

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

## The integration with PR 7573 (`tesslane/join-split` at 0ac014e78ff)

That branch was merged here before it landed; it is on main now (48454945ffc) and main is merged in after it. Its join source did not move after the integrated head.

**The merge, by meaning.** The fold cure, the split and the join are that unit's and keep its intent; δ sizing, the correction and its budget are this unit's.

- `trimmed.rs` (20 hunks): that unit's retry loop whole (`Rounds`, the fold split by an inside point on `MAX_FOLD_ROUNDS`, `Next::Rebuild`, the `Book`), with this unit's correction standing where its refinement stood: `correction::Pass` in `Emitted`, and the round after the fold arm on `correction::budget()`, on every row (its refinement ran on spline and cylinder rows only, at the centroid). Gone with its side: the shared-side cure in the lane, the fold's dropped set, `MAX_GRID_RETRIES`. `LAST_ATTEMPT` is the fold budget's seam only.
- Both units moved one mechanism at two places: the loop in `attempt` (above) and `emit`'s per-triangle tail (its `book.push` kept; this unit's lazy `correction_point` closure beside its `a_fold`).
- `curved.rs` (1 hunk): this unit's correction loop carrying its `join::Book`, made per pass and returned with the accepted one.
- `reach_probes.rs`, `route_rows.rs`: pins re-measured (below). Two work rows: both sides kept.

**What the integration was for: the fold cells mesh.** All three rows are green: `mesh` `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` (the near-pole tube on the ball, A ∪ B, δ 5·10⁻³), `sweep` `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` and `sweep` `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`. The tilted pair's mesh at δ 4·10⁻² digests the same at ε `10⁻⁹`, `10⁻⁶` and `10⁻¹²`; the ringed row's 54 meshings the same at `10⁻⁹` and `10⁻¹²`, and its 27 at `10⁻⁶` each the same as that cell at `10⁻⁹`; the third row meshes only at the default ε.

**The face the review traced first** (`spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`, the mesher's δ 5·10⁻³ face 6v1; on the reviewed head its attempts ran fold, correction, fold five times, `FoldedTriangle`). On the integrated tree the row's 24 sphere-face meshings read: 18 with no fold and no correction, 3 with four fold rounds, 3 with six fold rounds, **no correction round on any**, worst certificate 0.952 δ; all mesh. So on this tree that face is cured by the fold's split alone, and nothing said of it here credits the correction. The two cures can interleave across attempts (a correction's point makes triangles, one of which may fold): the order in `trimmed`'s "The order of the two cures" is within one attempt, and that section now says so.

**The other readings the first version promised**, on the integrated tree (dev, ε `10⁻⁹`):

- The spur scan, 96 cells: 65 `Triangulation`, 31 census panics, unchanged.
- Rounds per chart, the same meter and counting as above (unique natural faces): `mesh` 35 of 364 analytic chart-lane faces (cone 17 of 125, cylinder 14 of 161, sphere 1 of 55, torus 3 of 23), spline 0 of 1,227, rectangle 0 of 8,474; `sweep` (8 tests stopped by a 900 s cap) 14 of 723, spline and approx 0 of 1,890, rectangle 0 of 1,003. Both: 49 of 1,087, 4.5%, against 59 of 1,078 before the integration. **The scratch tree's 51% does not stand**: it was that tree's missing rowless cylinder. Most rounds of a natural face: 3 in `mesh` (one cylinder face), 2 in `sweep`.
- The two `bisector_nodes` volume-oracle rows pass. Over the module's 288 volume checks the worst miss is 0.29% of the volume, 0.38 of δ·A, and no triangle, sampled 28 times, stands past δ from its surface (0.987 δ at most). **The fitted half percent is replaced by the chordal deficit**: `assert_volume` reads `mesh::validate::check_volume` at δ·A.
- The crossing rods (`reach_probes::crossing_rods_mesh_manifold`) pass.
- **The pair trigger's cost falls under sizing at δ.** Triangles summed over each row's `tessellate` calls on `spheres_crossing_off_every_edge`, that branch alone → integrated: the module 3,069,418 → 1,927,020 (0.63); `a_circle_beside_a_pole_builds_though_the_mesher_refuses_it` 636,354 → 528,094 (0.83); `a_trimmed_face_cut_beside_its_pole_builds` 388,972 → 280,910 (0.72); `a_large_ball_near_external_tangency_is_pinned` 604,530 → 302,742 (0.50); `a_ball_near_tangency_builds_at_the_default_band` 309,588 → 157,272 (0.51). Every row falls, between 0.50 and 0.83; the two that fall least are the two beside a pole.

**Pins the two units move together**, each shown by a base run on that branch alone and on this unit alone:

- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: [1214, 420] there, [558, 420] here, [544, 420] together. It still holds what it is for: with `reach_graded`'s quarter-turn exemption taken out the half above reads 576.
- `route_rows`: the slab's row of the K-stream table.
- `rowless_cylinders`' table, now `BEYOND_THE_BOUNDARY` with each cell's mechanism written as measured from the per-face attempt log: six cells become four. On the reviewed head only the bar of 0.6 (10 points) and the two δ 10⁻³ cells (1 each) were corrections; "two notches" (2), "the comb of six" (10) and the bar of 0.9 (8) at δ 10⁻¹ took their points from the lane's shared-side insert, one structural rebuild and no round, and the table's old name `CORRECTED` was wrong of them. On the integrated tree: the bar of 0.6 at δ 10⁻¹, 10 points, the correction, one round on each of two faces; the bar of 0.9 at δ 10⁻¹, 6 points, the join's split, three sides on each of two faces, no round; a notch beside the seam and two notches at δ 10⁻³, 1 point each, the correction, one round on one face. The two-hole row: 13 of its 20 `tessellate` calls take one round. `d9_mesh_goldens` did not move.

**That unit's row `snowman::a_cap_thinner_than_delta_encloses_its_volume`, what moved and why.** Its 30 two-face cells pass (shares 0.673 to 0.858 of the body's volume at ε `10⁻⁹`; 0.663 to 0.917 on that branch alone). Of its three "foot's witness" cells, the two toward latitude 70° still separate the foot from the chart midpoint (the foot meshes at 0.582, the chart-midpoint mutant refuses `FoldedTriangle`). The third, toward latitude 68° at δ 0.1, does not at δ sizing:

| cell | that branch alone, foot | alone, mutant | integrated, foot | integrated, mutant |
|---|---|---|---|---|
| lat 68°, az 0°, h 0.03, δ 0.1 | meshes, 0.6576 | `FoldedTriangle` | meshes closed, 0.2437 | meshes closed, 0.2437 |
| lat 70°, az 20°, h 0.05, δ 1 | meshes, 0.5824 | `FoldedTriangle` | meshes closed, 0.5824 | `FoldedTriangle` |
| lat 70°, az 20°, h 0.05, δ 0.3 | meshes, 0.5824 | `FoldedTriangle` | meshes closed, 0.5824 | `FoldedTriangle` |

At δ 0.1 the join's split list is empty on every face of that cap, so neither the pair trigger nor the foot acts and the mesh is the same either way: a cap thinner than δ whose rim holds few chord points at δ (10 sphere triangles). It is not a defect of either unit: δ bounds distance and not volume, and the cell joins the open family row `a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat`, which takes its evidence line. The row now holds it to a closed manifold of positive volume, beside the latitude-45° cell, and the same cap at δ 0.05 is the third witness in its place (split lists of 6 and 9 sides; 0.6576 at the foot, `FoldedTriangle` at the chart midpoint). The row's doc is trued to the integrated tree, with its margins given at the ε they were read at.

## History and numbers moved out of the docs (delta review, J and L)

The docs describe the tree; what they said of earlier trees, and the numbers no row guards, are here.

- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: while the lane sized its cone faces at δ/2 the half above held 1,226 triangles, before the grading existed and after it, and 1,214 once the lane's shared-side insert retired with `mesh::join`; at δ it holds 544.
- `winding_rows::the_cut_frustum_meshes_with_thin_triangles_resolved`: 229 thin certified triangles and a least height of 5.2·10⁻¹⁰ at δ/2 (four of them laid by the graded rows); 165 at δ.
- `route_rows`' eight tilted-section digests moved when the sphere arm sized at δ: the same bodies on a coarser lattice.
- `snowman::a_cap_thinner_than_delta_encloses_its_volume`: at δ/2 the 30 two-face cells read 0.663 to 0.917 at all three ε; the latitude-68° δ 0.1 cell was a foot's witness there (0.658).
- The strutted cap's scan on three trees: the table under "The spur cap". On the integrated tree, 96 cells: 65 `Triangulation`, 31 census panics.
- `correction::MAX_CORRECTION_ROUNDS` and the README bullet said "the most any natural face took is 3": measured on the integrated tree, 3 in `mesh` (one cylinder face), 2 in `sweep`; the chart lane's forced row takes 4, and a guess four times coarse at δ 10⁻³ took exactly 6 before main's `repeat_columns`. Held by no row; the docs now say so in words and name this PR.
- `correction`'s "Why the rectangle lane has one" said 24,767 rectangle-lane faces over the two suites and 1,218 bands of that row's two sweeps, none over δ at its first guess: the counts are under "The rectangle lane's correction: why it stays".
- `trimmed.rs` said "under 3% of faces ask" of the correction's lazily computed point: measured, 49 of 1,087 unique chart-lane faces (4.5%) on the integrated tree; the comment says "few".
- `MAX_GRID_RETRIES` ("7 before the correction had a budget") is gone with PR 7573's loop; the ceiling doc is that unit's `MAX_FOLD_ROUNDS`, 13 triangulations.

## What still refuses

- **No fold cell is left red.** The three rows the earlier versions named as waiting on PR 7573 mesh on this head.
- Every refusal that refused before, by the same cause.
- Main's own reds, each shown red on `origin/main` 080fefddfe alone and none touched: the 13 `sweep` rows and the four ε `10⁻¹²` `mesh` rows listed under "What ran".

## What ran, on which tree

The pushed head is 8851f0af83. Its history above the last push (0c8419b36d): the merge of `tesslane/join-split` at 0ac014e78ff, the integration and delta-review commits, a merge of main at 983d60ed2f (PR 7573 merged there at 48454945ffc; one conflict, a tracker row both sides appended to, both kept; main's change to `curved.rs` and `walk.rs` in that range is two doc comments about the ring torus and touches nothing of this unit's), and a merge of main at 8c59af5f8e (PR 8301; no conflict: main's `wrap_strip` argument and `LoopPolygon` return type and this unit's `first_guess_target` both stand in `curved::grid_counts`).

**On 32dd21f5eb, before the last merge of main** (dev profile, 4 cores), the whole list after its last commit:

- green: `cargo fmt --all --check` and the benches'; `work.py lint`; `scripts/run-gates.sh`; `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`; clippy with `-D warnings` on the workspace less `viewer`, on `viewer`, and on `mesh --features budget`.
- `cargo test -p mesh --features budget --no-fail-fast`: the lib 271 of 271, `tests/all.rs` 324 of 324.
- `mesh` whole with its slow set, ε `10⁻⁹`: 592 of 592. ε `10⁻⁶`, less `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` (37 minutes; it passed at `10⁻⁹`): 591 of 591. ε `10⁻¹²`, less the `quadric_pair_sections` module (rows over an hour at that ε): 582 of 586; the four reds are main's at that ε, shown red on main alone earlier and by the same cause here: both `d9_mesh_goldens` rows and `the_one_slit_band::a_filleted_holes_one_slit_band…` (the fixture's fillet refuses, `BlendRefusal`), and `perf1_torus_sizing::torus_sizing_sweep…`.
- `viewer`, whole suite: 1,360 of 1,360.
- `sweep`'s meshing modules (130; one of the 131 no longer exists on main), ε `10⁻⁹`, uncapped: 952 of 965. The 13 reds are the 13 shown red on `origin/main` alone earlier: `a_spiric_cut_far_off_and_turned_reads_as_at_home` (six rows), `bisector_nodes` (three: `a_rim_near_a_node…`, `an_edge_near_a_node…`, `the_near_node_poses_at_the_witness_band`), `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`, `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`, `review_arm_vs_reach_probes::review_curved`, `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`. They were not re-run on today's main alone. **No fold cell is red.**
- The six mutants (above).

**On the pushed head, after the last merge**, only what the orchestrator named for it: `cargo fmt --all --check`, `work.py lint`, `scripts/run-gates.sh` and workspace clippy green; `mesh`'s fast set (`d9_mesh_goldens` in it) at ε `10⁻⁹` 588 of 588 (with the 37-minute knots row), at `10⁻⁶` 582 of 582 and at `10⁻¹²` 578 of 582, both less the `quadric_pair_sections` module, the four reds main's four above; `sweep`'s `the_football_revolves` file with its slow rows, 17 of 17 at each of the three ε.

Not run locally on any tree of this pass: `sweep` at ε `10⁻⁶` and `10⁻¹²` beyond the football file, `step-import`, the tour, `editor-core`; hosted CI covers them. Main's own red `geom-core certified_endpoint_census` is expected there.

## Closed and filed

- `the-trimmed-cylinder-lane-has-no-worst-triangle-theorem`, `the-trimmed-sphere-arm-has-no-worst-triangle-theorem` and `one-containment-lemma-for-an-oblique-boundary` close as not owed, each with its own sentence and a pointer to the unit file, which holds the one account (the closing text was one paragraph in three files, with a rounds claim from an earlier tree). The last one's unsettled bullet, that `nurbs_cert::LATTICE_SHARE`'s doc and the debt rows contradict each other about adjacent chord points of a slanted trim edge, is moved to the open row `the-nurbs-lattice-share-is-not-chosen-by-measurement` and not closed.
- `the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound` opens as a measurement, TESSLANE's, taken after this unit and PR 7573 are both on main.
- `mesh-walk-refuses-a-face-holding-a-lone-ring` gains the strut's refusal, its two conditions and the scan.
- Filed: the two rows above (P3, P4); `the-corrections-point-rule-is-not-shown-better-than-a-centroid` (P3, the review's grid); the near-pole fold's evidence at δ on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.
- `work/tesslane/log.md` held the 2026-11-22 "From PROFILE" entry twice, a merge artifact; it is one copy.
- `crates/mesh/README.md`'s other constants gain `correction::MAX_CORRECTION_ROUNDS`, marked measured and held by no row, its number in this body; the `[mesh.sizing]` clause is the owner's text from PR 7486, untouched.
