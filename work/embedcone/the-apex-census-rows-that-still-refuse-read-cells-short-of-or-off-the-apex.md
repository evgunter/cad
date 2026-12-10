---
id: the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex
kind: issue
title: Sixteen apex census tests still refuse on main: a plane through one or both rulings at a cone's apex signs neither face or only itself (shapes A, B, B′, S), a cone cell with no zero or Local off the apex (C, D), and the walk's budget with no departure reading (E)
status: open
opened: 2026-11-21
priority: P1
cost: M
---


## Finding

Filed by lane `embed/apex-separator` (2026-11-21). The census row
`a-cone-cell-presented-by-its-apex-side-is-signed-by-no-separator`
held 39 tests; `mesh8r1_probes::the_examination_is_quiet_on_a_wider_corpus`
has since left main (the coherence examination's retirement), so 38
remain. Measured on 2026-11-22 with the gate asking (measuring branch
`embed/apex-separator-measure`: main `7669fcfdd`, the gate, f64):
with main's `injective.rs` none of the 38 passes; with PR 7315's,
**18 pass**. 17 read every ask `Embedded`:
`a_cone_apex_meets_a_vertex::a_box_corner_at_the_apex_holds_the_cones_quadrant`,
`…::a_box_cornered_at_the_apex_off_the_axis_holds_the_cone_in_its_wedge`,
`a_cone_apex_on_a_plane_through_it::a_wedge_of_the_cone_cut_through_its_apex_holds_its_closed_form`,
`cone_operand_rows::nested_inside_and_clear_poses_build_their_closed_forms`,
`cone_operand_rows::the_axis_normal_slab_builds_its_closed_forms`, the six
`germ_cone_apex_closure` rows (`a_4_5_rad_cone…`, `a_half_cone…`,
`a_three_quarter_cone…`, `apex_closed_faces_describe`,
`the_three_quarter_cone_classifies_every_region`,
`the_three_quarter_cone_face_holds_its_window`),
`germ_cone_doors::partial_revolves_partition_their_window_and_hold_nothing_outside`,
`germ_cone_section_rows::a_tilted_slab_cuts_ellipses_cleared_by_w2`,
`review_5956_r1_probes::r1_one_pose_per_family_lands`, the two
`review_m2_pr6_walk_shapes` rows and
`split_rulings::a_ruling_split_a_hair_from_its_end_folds_a_triangle`.
The 18th, `review_5956_r2_probes::r2_partial_over_a_half_turn_never_panics`,
passes as a test while the gate refuses `Budget(Pairs)` (it is listed
under E).

**21 do not hold**: the 20 failing tests and that one. Each refuses
`Uncertified { Departure }` at a shared edge, at a last cell pair
(`CV_TRACE`, depth 40, traced on 2026-11-21 at main `0c1eb97ad`; the
payloads on `7669fcfdd` are the same but for
`a_ring_on_a_cone_face`'s, which now names `1v1`/`2v1` at `1v1`) of one
of these shapes. Counts are tests, one traced cell each, and sum to 21.
Bodies valid.

**A. The cone's cell beside the shared ruling, short of the apex** (3).
The cone by the ruling's side (`v ≈ −0.01` to `−0.018`, `u` about 0.05
to 0.11 wide), the plane by the ruling's side near the apex;
`planes_through`'s plane through the ruling and the graph sign the plane
only (`(None, Some(Negative))`):
- `sweep::all review_5956_r1_probes::r1_other_half_angles`: cone `6v1`
  `u ∈ (3.43612, 3.53429)`, `v ∈ (−0.016114, −0.015866)`, `Side(XHi)`;
- `r1_partial_windows`;
- `a_plane_through_a_cones_apex::a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms`:
  cone `4v3` `u ∈ (2.84159, 2.89616)`, `v ∈ (−0.018324, −0.018042)`.

Unchecked: whether the cone's rate across the ruling straddles because
the cell is wide in `u` (the cell short of the apex not halved in `u`,
as in case A of the pole lane's
`two-half-cones-sharing-both-rulings-refuse-departure-at-their-apex-in-a-turned-frame`,
PR 7115) or because the bisecting plane is near the cone's tangent.

**G. The cone's cell at the apex against the plane's corner, signed
on neither** (1): `review_5956_r1_probes::r1_a_wedge_over_a_half_turn_splits_through_its_apex_without_panicking`.
Classed under A at filing; the reviewer of PR 7315 traced its last pair
to the cone's cell at the apex against the plane's corner, every plane
reading `(None, None)`.

**B. A plane cornered by two shared rulings against a cone cell with no
zero, short of the apex, and no plane** (3): `planes = []`.
- `a_plane_through_a_cones_apex::a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms`:
  cone `4v3` `u ∈ (2.89616, 2.90843)`, `v ∈ (−0.0027621, −0.0013811)`,
  `Zero::None`; plane `Zero::Corner`;
- `review_5956_r1_probes::r1_a_cone_on_a_cylinder`, `r1_apex_down`.

The two-line arm needs the shared vertex in the cell; the cone's cell
does not hold it. The pole lane's case C is this shape on two half-cones.

**C. A cone cell with no zero against the ruling's side, the plane
signed only** (2): `a_cone_apex_on_an_edge::an_edge_along_the_axis_holds_a_quarter_of_the_cones_top`
(cone `u ∈ (3.13546, 3.14159)`, `v ≈ −0.5198`, the plane `2v3` by its
side), `a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge`.

**D. A part `Local` away from the apex** (6), at the cover or a corner:
- `a_cone_apex_on_an_edge::an_edge_ending_just_off_the_apex_refuses_box_first_and_builds_cone_first`:
  cone `5v3` `u ∈ (3.54043, 3.54350)`, `v ∈ (−0.63667, −0.63598)`, at
  the corner of ruling `4v5` (`XLo`) and circle `8v1` (`YHi`) at `6v1`:
  `sides_are_the_faces` finds the ruling's range `[−0.6364, 0]` short of
  the cell's `v` below the corner (`CVL chart`);
- `an_edge_across_the_apex_holds_half_the_cones_top`, `an_80_degree_cones_top_against_a_box_clear_of_its_rim_builds`,
  `a_cone_apex_meets_a_vertex::a_small_box_whose_side_holds_the_wrap_seam_builds_every_op`,
  `an_edge_through_the_apex_builds_box_first`,
  `a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_needle_apex_refuses_the_hyperbola`.

Not traced past the exit. The collinear-cover lane's `sides_are_the_faces`
reading may hold the first.

**E. A part `Local` at the apex** (3):
`review_5956_r1_probes::r3_seeded_random_apex_poses_never_panic_or_mislead`
(cone `1v1` at `u ∈ (0, 8.8e-4)`, `v ∈ (−9.8e-4, 0)`, the ruling and
the apex in one cell), `review_5956_r2_probes::r2_partial_cones` (now
plane/plane `3v1`/`6v3` at `5v1`, both `Local`),
`r2_partial_over_a_half_turn_never_panics` (now `Budget(Pairs)`; the
test passes).

**F. A cone part `Structural` at a shared conic edge** (3): added to
`curved-presentation-reads-plane-and-cylinder-images-only`.

## What is needed

Each shape traced past its exit before a unit is cut: A and B against
the pole lane's cases A and C once PR 7115 lands, D against the
collinear-cover lane.

## Re-measured on main (2026-12-08, embedcone/apex-remeasure)

Main `40a4c3e886`, f64 (every test here builds at f64; `Interval` and the
program's poses are not asked). The gate is not on main, so each test was
run with the verdict door asked of every finished body and printed, never
acted on (`TMP_GATE`), and each refusal's last cell pair traced
(`TMP_TRACE`: both presentations, `zero_of`'s operands at its `Local`
exits, the planes through the shared cell and their signs).
Evidence: `origin/embedcone/apex-remeasure-measure`,
`measure/embedcone-apex/{a2,b2,c2}.{sum,agg}`; hosted `probe.yml` runs
`48229118607`, `48229122484`, `48229126856`. A test refuses if any of its
asks does, as in the census; an ask ends at its first refusal.

**Shapes as read on main** (signatures of the refusing pair):
- **A**: one shared ruling; the cone by the ruling's side short of the
  apex, the plane by its side; the plane through the ruling reads
  `(None, Some(At(Negative)))`, the plane signed only. As filed.
- **B**: the plane holds both rulings through the apex, presented as its
  two-line corner in two pieces; the cone by its apex side or with no
  zero; the apex in neither cell's reach, so `planes_through` gives none.
  `Uncertified { shared: Vertex(apex) }`. As filed, and row 1's exit C.
- **B′**: the same with the apex in reach: the one plane through both
  rulings reads `(None, None)`. Row 1's exit B, now signing neither face.
- **S** (new): the sliver a near-grazing plane through the apex cuts
  off, the cone `u` window `4.0e-4` or `1.15e-3` wide between two rulings
  the plane holds: `zero_of`'s last arm with zeros `XLo`, `XHi` (row 1's
  exit A), `Budget(Pairs)` at 65,530 splits.
- **C**: the cone with no zero against the plane by its side, the plane
  signed only. As filed.
- **D**: the cone `Local` away from the apex, NOT at `zero_of` (no
  `zero_of` exit in the refusing pair's trace). As filed.
- **E**: `Budget(Depth { 40 })` or `Budget(Pairs)` with no departure
  reading at the last pair: the distance walk's floor.
- **F**: a plane read by its section curve, or `Local`, against a cone
  or torus `Structural`/`Local` at a section vertex. As filed.

| test | filed | asks | refused | on main |
|---|---|---|---|---|
| `r1_other_half_angles` | A | 1,640 | 32 | A 17, B 3, B′ 7, S 2, E 3 |
| `r1_partial_windows` | A | 3,260 | 109 | A 37, B 21, B′ 2, E 49 |
| `a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` | A | 117 | 4 | A 2, B 2 |
| `r1_a_wedge_over_a_half_turn_splits_through_its_apex_without_panicking` | G | 7 | 2 | A 1, B 1 |
| `a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms` | B | 117 | 2 | B 1, E 1 |
| `r1_a_cone_on_a_cylinder` | B | 413 | 10 | B′ 7, E 1, cylinder `Structural` at the shared vertex against the plane `Local` 2 |
| `r1_apex_down` | B | 834 | 20 | B 8, B′ 8, S 4 (2 at the last arm, 2 whose last pair is A-shaped, 63,740 last-arm `Local`s in each) |
| `an_edge_along_the_axis_holds_a_quarter_of_the_cones_top` | C | 189 | 29 | C 13, D 16 |
| `a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` | C | 9 | 4 | C 4 |
| `an_edge_ending_just_off_the_apex_refuses_box_first_and_builds_cone_first` | D | 10 | 0 | holds |
| `an_edge_across_the_apex_holds_half_the_cones_top` | D | 189 | 16 | D 16 |
| `an_80_degree_cones_top_against_a_box_clear_of_its_rim_builds` | D | 63 | 6 | D 6 |
| `a_small_box_whose_side_holds_the_wrap_seam_builds_every_op` | D | 13 | 4 | C 4 |
| `an_edge_through_the_apex_builds_box_first` | D | 7 | 0 | holds |
| `a_cap_moved_off_a_needle_apex_refuses_the_hyperbola` | D | 1 | 0 | holds |
| `r3_seeded_random_apex_poses_never_panic_or_mislead` | E | 212 | 0 | holds |
| `r2_partial_cones` | E | 605 | 7 | E 7 (`Depth` 6, `Pairs` 1) |
| `r2_partial_over_a_half_turn_never_panics` | E | 426 | 7 | E 7 (`Depth` 6, `Pairs` 1) |
| `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | F | 108 | 15 | F: torus `Local` (`zero_of`'s last arm, 400 in each ask) against a plane's curve 12, plane/plane `Local` 2, cone `Structural` at a vertex against a plane `Local` 1 |
| `a_box_edge_through_a_cone_wall_crosses_it_at_the_rings_corners` | F | 90 | 0 | holds |
| `split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | F | 17 | 3 | F: plane by its curve against cone `Structural(Vertices)` |

Two traced cells: shape A in `r1_other_half_angles`, cone `1v3`
`u ∈ (2.89616, 2.94524)`, `v ∈ (−0.00587, −0.00552)`, `Side(XLo)`, plane
`7v1` by `Side(YLo)`, the plane through ruling `7v3` reading
`(None, Some(At(Negative, 0.01087)))`, depth 40 (the filed cell was
`u` 0.05 to 0.11 wide at `v ≈ −0.016`; this one is 0.049 wide). Shape S
in `r1_apex_down`: cone `3v1` `u ∈ (0, 3.83e-4)`, `v ∈ (0.9595, 0.9600)`,
zeros `[XLo@0 e[0], XHi@4.0e-4 e[2]]`, `loose = []`, `near_v = []`,
against plane `5v1` in two pieces, depth 38.

**Disposition: narrowed.** Five of the 21 hold on main
(`an_edge_ending_just_off_the_apex…`, `an_edge_through_the_apex…`,
`a_cap_moved_off_a_needle_apex…`, `r3_seeded_random_apex_poses…`,
`a_box_edge_through_a_cone_wall…`). Shape G is gone as a class: its test
now refuses at A and B. What remains, by shape: A (4 tests), B/B′
(7 tests, the pair row 1 measured: a plane holding both rulings through
the apex), S (2 tests, row 1's exit A on that pair), C (3 tests),
D (3 tests, never `zero_of`), E (6 tests, alone in 2), F (2 tests, the
section corner,
`work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`).
Not traced past the exit: D's `Local` site, and which pair each E ask's
budget ran out on.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

A plane and a cone meet at or beside the cone's apex and refuse `Budget` with no departure reading: this row's shape E.

- `mesh` `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta`: Depth Cone/Cone
- `sweep` `a_plane_moved_to_a_cone_apex::a_box_face_through_a_virtual_apex_builds_every_op`: Depth Plane/Plane
- `sweep` `a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms`: Depth Cone/Plane; Pairs Cone/Plane
- `sweep` `a_plane_through_a_cones_apex::a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms`: Depth Plane/Cone
- `sweep` `review_5956_r1_probes::r1_a_cone_on_a_cylinder`: Depth Cone/Plane
- `sweep` `review_5956_r1_probes::r1_apex_down`: Pairs Cone/Plane
- `sweep` `review_5956_r1_probes::r1_other_half_angles`: Depth Cone/Plane; Pairs Cone/Plane
- `sweep` `review_5956_r1_probes::r1_partial_windows`: Depth Cone/Plane; Depth Plane/Plane
- `sweep` `review_5956_r2_probes::r2_partial_cones`: Depth Plane/Plane
- `sweep` `review_5956_r2_probes::r2_partial_over_a_half_turn_never_panics`: Depth Plane/Plane
