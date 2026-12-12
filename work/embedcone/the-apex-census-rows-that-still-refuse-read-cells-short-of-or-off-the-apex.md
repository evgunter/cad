---
id: the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex
kind: issue
title: Sixteen apex census tests still refuse on main: a plane through one or both rulings at a cone's apex signs neither face or only itself (shapes A, B, B′, S), a cone cell with no zero or Local off the apex (C, D), and the walk's budget with no departure reading (E)
status: open
opened: 2026-11-21
priority: P2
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

## A linear separator's rate read in its centred form (2026-12-09, embedcone/apex-planes)

**Cause, B and B′.** The pair where a plane holds both rulings through
the apex reached the carrier arm with its classes as needed (both
creases convex, `two && creased`). It failed in `sign_on`. The cone's
cell at the apex is presented `Side(YHi, apex)`, and its departure sine
`∇ψ·Φ_v / (|∇ψ||Φ_v|)` was read over the image's box by `Psi::rate`.
For a plane through the apex `n·Φ_v` is `n·D(u)`, the ruling direction's
axial part less its radial part. Near a graze that difference is small,
and a box reads the components apart. B′ in `r1_a_cone_on_a_cylinder`
(cone `5v7`, cell `u ∈ (4.1233, 4.1295)`) read `[−0.0022, 0.0003]`
where the true sine is about `+1e-3`. A cell short of the apex
(`Zero::None`, the 45° cone's B) failed the same way through
`centred`'s two rates.

**Fix.** It is in `topo::injective`, at the layer where the failure
starts. `rate_on` reads `ψ`'s rate along a chart axis. For a linear `ψ`
it meets the box reading with the mean-value form of `n·Φ_w` about the
rectangle's middle, which uses `Φ_ww` and `Φ_wx` over the rectangle.
`sign_on`'s `departs` and `centred` both read through it. No new arm and
no new `Zero` were added.

**What moved.** Measured with the print-only gate (`TMP_GATE`) on main
`f6bb13e5d5` with the fix (hosted `probe.yml` `48290818351`, sweep, and
`48290836899`, mesh). The same tree with `rate_on`'s centred form off was
run as `48464566209`. Columns: asks, refused with the fix, refused with
it off.

| test | asks | fix | off | 2026-12-08 |
|---|---|---|---|---|
| `a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms` | 117 | **0** | 2 | 2 |
| `a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` | 117 | 2 | 4 | 4 |
| `r1_a_cone_on_a_cylinder` | 413 | 1 (`Depth`) | 8 | 10 |
| `r1_apex_down` | 834 | 4 (`Pairs`, S) | 20 | 20 |
| `r1_other_half_angles` | 1,640 | 22 | 32 | 32 |
| `r1_partial_windows` | 3,259 | 66 | 98 | 109 |
| `r1_a_wedge_over_a_half_turn_splits_through_its_apex_without_panicking` | 7 | 1 | 2 | 2 |
| `a_small_box_whose_side_holds_the_wrap_seam_builds_every_op` | 13 | 0 | 0 | 4 |
| `an_edge_along_the_axis_holds_a_quarter_of_the_cones_top` | 189 | 16 | 16 | 29 |
| `an_edge_across_the_apex_holds_half_the_cones_top` | 189 | 16 | 16 | 16 |
| `an_80_degree_cones_top_against_a_box_clear_of_its_rim_builds` | 63 | 6 | 6 | 6 |
| `r2_partial_cones` | 605 | 3 | 3 | 7 |
| `r2_partial_over_a_half_turn_never_panics` | 426 | 4 | 4 | 7 |
| `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | 108 | 15 | not run | 15 |
| `split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | 17 | 3 | not run | 3 |

The fix moves one test whole, the 45° cone, and thins six. Main moved
the small box, half of the edge along the axis (C is gone from it) and
half of each `r2` between the two measurements. That movement is
main's, not this unit's.

`a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` now panics
before its asks. Its `replace_face_offset` call refuses `Escalated {
offset_moved_edge_in_region }`. It fails the same way on main
`f6bb13e5d5` (run `48462755975`), so the cause is main's
(`work/shell/a-cap-moved-off-a-frustum-wedge-apex-escalates-at-the-moved-edges-region-read.md`).

**What still refuses, A and B at f64.** A cone cell beside the shared
ruling, presented by that side, is still `0.049` wide across it at the
walk's depth 40. Its centred sine straddles by `n·Φ_uu` over that width:
in `a_plane_through_a_30_degree…`, cone `1v3` against plane `7v3`, the
sine is `[−0.053, 0.004]`. The walk spent its depth halving the cell
along the ruling (`v` is `3e-4` wide). That is shape A's exit after the
fix, and the remaining B pairs end the same way. It is the walk's split
axis (`clearance.rs`), not a reading: no enclosure of a rate across
`0.05` of azimuth resolves a sine of `1e-3`. The sliver a thousandth
past a graze refuses at the same exit (pinned below).

**S (not fixed; a fork).** The walk ends at `zero_of`'s last arm: a
sliver whose two rulings are both zeros on one axis (`XLo` and `XHi`).
One more halving across `u` would part them, but the walk halves `v`.
Three answers are viable:
- (a) A new `Zero` reading of two opposite zero sides at second order.
  Under a linear `ψ`, if `h''` is strictly one sign along the axis, then
  `h` takes the other sign inside, and each side departs at a rate of at
  least `min|h''|·Δ/2`.
- (b) The walk halves a cell across the axis that holds both zeros
  (EMBEDWALK, `clearance.rs`).
- (c) A larger budget.

Each of these is a design choice, so none is taken here.

**D, traced.** Every `Local` in the three D tests (38 of 38, hosted run
`48463728413`, each of `present_chart`'s exits labelled) is the
`sides_are_the_faces` exit. That is the check that each clip's side is
the edges' own, run on past its corners, with every corner convex. The
cell is the cone's beside its wrap seam, `u ∈ (0, 7.7e-4)`,
`v ≈ −2.59`, against a plane presented at a vertex as `Point(XLo, YLo)`
and along the edge as `Side(YLo)`. Examples:
`an_80_degree_cones_top_against_a_box_clear_of_its_rim_builds`, cone
`4v5` against plane `10v1` across edge `7v1`; cone `6v3` against plane
`7v1` across edge `20v1`.

**E, traced.** The pairs each budget ran out on:
- `r2_partial_cones` and `r2_partial_over_a_half_turn_never_panics`:
  `Depth` on two planes that share no cell, `10v1`/`12v1` (5 asks) and
  `13v3`/`14v1` (2).
- `r1_partial_windows`: `Depth` on `10v1`/`12v1`, `12v1`/`13v3` and
  `12v3`/`14v1`. The rest of its `Depth` refusals are shape A's
  departure exit above, at the walk's depth: cone `6v3`/plane `9v3`,
  cone `7v1`/plane `9v3`, `5v1`/`9v1`, `5v1`/`9v3`, `3v1`/`8v1`.
- `r1_other_half_angles`: `Depth` on `2v1`/`5v1` and `Pairs` on
  `2v1`/`6v3`.
- `r1_apex_down`: `Pairs` on `3v1`/`4v7` and `3v1`/`5v1`, which is S's
  cone `3v1`.
- `r1_a_cone_on_a_cylinder`: `Depth` on `5v7`/`8v3`.

**Pinned**
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`):
- `a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`.
  Two cones, the unit 45° one and `r 0.7, h 0.9`. Each is cut `2e-3` and
  `0.05` past the graze at `ψ = 0.7`, and both sides are kept. Each is
  asked in every `SplitPose`: as built, turned, out, and mirrored with
  rows completed. Every one is `Embedded` at f64. With the centred form
  off, the `2e-3` sliver refuses turned and mirrored. At `Interval`
  every cut refuses in the split before a body is built
  (`work/embedcone/an-interval-cut-through-a-cones-apex-refuses-its-sector-window.md`),
  and the pin holds that refusal.
- `a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`.
  The same two cones cut `1e-3` past the graze, sliver side, every
  pose. Mirrored is `Embedded`; every other pose refuses on the cone
  and its plane sharing an edge, at the departure arm. At `Interval`
  the cut refuses in the split's apex window.
- `two_slivers_cut_through_a_cones_apex_through_one_another_cross`.
  That sliver and a copy of it turned `0.3` about the grazed ruling,
  asserted `Crosses`. The door finds the crossing at the coincident
  apexes at the walk's root, before any cell is signed, so the row
  guards only that the two shells are never read embedded. None of
  twenty grafted pairs, turned and shifted about the apex, reaches the
  centred rate before its witness; each reads alike under it and every
  wrong form of it (hosted run `48488025777`). Flaps hung from the apex
  along a ruling of the cut plane do reach it (10 to 91 evaluations, 5
  to 114 splits before the witness), but it does not decide them: every
  form, the correct one and each wrong one, reads `Violated` (runs
  `48485609081`, `48486800627`). The body-level crossing that would be
  decided is
  `work/embedcone/a-body-level-crossing-through-a-cone-apex-along-a-planes-second-ruling-is-unbuilt.md`'s.
  The class:
  `work/embed/grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed.md`.

Guarding the centred rate itself, in `crates/topo/src/injective.rs`,
module `rates_on_rows`, which is in the per-PR set:
- `the_centred_rate_holds_the_rate_on_every_term`: a sampled
  containment of `n·Φ_w` over six cells on a 45° cone, along both
  axes, at two tilts. Red under each of five wrong forms: the cross
  term dropped, the own term dropped, the middle alone, the half-span
  halved, the two terms swapped (hosted runs `48490483116`,
  `48490490585`, `48490497304`, `48490505802`, `48490512841`; the
  correct form green in `48490467398`).
- `the_centred_rate_decides_a_ruling_near_a_graze_where_the_box_does_not`:
  a cell past a two-thousandths plane's second ruling where the box
  holds zero and the centred rate excludes it. Red with the form off
  (run `48490475219`).
- `a_cell_holding_the_planes_crossing_is_never_signed_and_its_control_is`:
  the review's two cone cells against a plane through the apex `0.3`
  off tangent, one at the apex holding the plane's second ruling and
  one on the ruling's side holding the rate's sign change, neither
  signed; and their narrowed controls, signed. Dropping the cross
  term, the own term, both, or halving the half-spans signs a crossing
  cell; with the form off the apex control is not signed (run
  `48515774241`). These are the unit's crossing.
- `the_centred_rate_is_asked_only_on_a_chart_c1_by_its_knots`:
  `c1_chart` on the cone and on a straight and a creased quadratic
  sheet, and the rate across the crease holding both pieces' slopes.
  Red if `c1_chart` misreads a sheet or the guard is inverted (run
  `48526064458`). Dropping the guard leaves it green (run
  `48528612001`): the spline jet across the crease is too wide for the
  centred form to narrow anything (run `48530673258`), so the guard
  keeps the premise rather than a reading today.
- `two_disjoint_enclosures_meet_in_nothing_decided` and
  `meet_asserts_on_disjoint_enclosures`: `meet`'s disjoint branch reads
  undecided (through `shared_part`, its reading without the assertion) and
  asserts in a debug build.

The centred rate is met with the box read through `meet`, which fails
loud on two disjoint enclosures (undecided, and a `debug_assert!`), and
is the one meet `Psi::gradient_norm`'s graph arm and `moved` use too.
It is asked only on a chart that is C¹ by its knots (`c1_chart`); a
spline face with an interior C⁰ knot keeps the box. Nothing at rest
checks that a face is C¹; it holds by construction alone, and
`curving`, the same mean value form, is not guarded:
`work/embed/curving-steps-a-mean-value-form-over-a-chart-the-kernel-holds-c1-by-construction-alone.md`.

The tilt sweep behind the choice of `2e-3` was run in hosted runs
`48464333905` (fix) and `48464566209` (off). Three cones, `δ` from
`1e-3` to `2e-2`, `ψ` 0.7 and 2.9, four poses. With the fix, everything
from `δ = 4e-3` up is `Embedded`, and so it is with the centred form
off. `2e-3` rests on the fix. `1e-3` still refuses at the depth exit
above, except mirrored at `ψ = 0.7`.

**Not covered by the program's poses: non-dyadic.** The off-grid cone
(`0.7`, `0.9`) is off the dyadic grid in its radius and height only;
its apex, axis and cut stay on it. A non-dyadic pose (a turn by an
angle with no dyadic sine, and an off-grid shift) of both slivers is
filed:
`work/embedcone/a-cone-sliver-cut-through-its-apex-is-unasked-in-a-non-dyadic-pose.md`.

**Sites that still read a rate over the box**, the same class and not
changed here, in `crates/topo/src/injective.rs`: `tied_read` (the tied
side's departure), `plane_side` (the plane's own side departure),
`sign_on`'s `Zero::Corner` sine `n.dot(fxy)`, and `curving`. Filed as
one class, a liveness question rather than soundness:
`work/embed/a-linear-separators-rate-or-sine-is-still-read-over-the-box-at-four-sites.md`.

- 2026-12-10 — (lane `embedcone/apex-planes`, PR 8840) **Moved:** a
  linear separator's rate along a chart axis is met with its centred
  form (`topo::injective::rates_on`), on charts C¹ by their knots. The
  45° cone's test holds whole (2 refusals to 0); refusals fall in six
  more (30° cone 4 → 2, `r1_a_cone_on_a_cylinder` 8 → 1, `r1_apex_down`
  20 → 4, `r1_other_half_angles` 32 → 22, `r1_partial_windows` 98 → 66,
  the wedge 2 → 1). Pinned at body level and in `rates_on_rows`
  (above). **Left:** S and the A residue, a design fork in flight (a
  second-order `Zero` for two opposite zero sides, the walk halving
  across a shared ruling, or a larger budget); D (`present_chart`'s
  `sides_are_the_faces` exit beside the cone's wrap seam) and E (the
  `r2` budgets on two planes sharing no cell), both traced above. The
  row stays open on those refusals.

## Shape S moved (2026-12-10, PR 8901)

With a split's named axis (`a-split-names-the-axis-its-failed-reading-needs-halved-where-a-cell-holds-two-opposite-zero-sides`),
`r1_apex_down`'s four S asks leave `Budget(Pairs)` and refuse at shape A's
Departure on the shared edge. Measured on the apex lane's measure tree (PR
8840 at `c8afb51556`, f64; before 48529327363, after 48529624042), refused
asks before → after:

| test | before | after |
|---|---|---|
| `r1_other_half_angles` | 22 | 16 |
| `r1_partial_windows` | 66 | 58 |
| `r1_a_cone_on_a_cylinder` | 1 | 0 |
| `r1_a_wedge_over_a_half_turn…` | 1 | 0 |
| `r1_apex_down` | 4 (S) | 4 (A) |

The other eleven census tests read the same verdicts. These counts are the
measure snapshot's, not main's; on main, PR 8901's review ran every slow
test base and head share (168, all pass on both sides). S's sliver, built
directly (`cut_past_a_graze`, δ = 1e-6), now refuses Departure at the apex,
between the cone and the plane, in every pose. That refusal is pinned by
`a_cone_cut_a_millionth_past_a_graze_refuses_at_its_apex_short_of_the_pair_budget`.


## What a rate-named axis would move (2026-12-10, embedcone/rate-axis, not merged)

A candidate in which a straddling departure names the axis across its
zero side (row
`a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps`,
whose dated section has the candidates and why none merged) moved these
on main's tree with the gate harness (`embedcone/rate-axis-harness`,
f64; before 48558073648, after 48569026704), refused asks before → after:

| test | before | after |
|---|---|---|
| `a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` | 2 | 0 |
| `r1_other_half_angles` | 16 | 8 (edge 12 → 4; the 4 at the vertex stay) |
| `r1_partial_windows` | 58 | 25 (edge Departure 34 → 2; Depth Cone/Plane 6 → 5; Depth Plane/Plane 18) |
| `r1_apex_down` | 4 (edge) | 4 (Departure at the apex vertex) |
| `r1_a_cone_on_a_cylinder` | 0 | 0 (39,235 → 34,558 splits) |

The thousandth sliver, in five poses, refused in 6 of 10 under it (8 on
main, all at the shared edge's Departure): turned `Embedded`; as built,
out and non-dyadic `Budget(Depth)` on the distance path between the cone
and its plane. On main it still refuses at the edge's departure in every
pose but mirrored, and its pin says so.

**Not moved, traced to their exit** (run 48566202822, a trace tree that
counts every `Unpresented::Local(None)` by its line over each ask):

- **D** (`a_cone_apex_on_an_edge::an_edge_across…` and `…an_edge_along…`,
  the 80° cone): verdicts unchanged. The `Local` exits are dominated by `present_chart_in`'s `sides_are_the_faces` check, then
  `graph`'s (`graph_read` returning none) and `present_plane`'s: the
  cone's cell beside the box edge is not presented, so no rate is read.
- **E** (`r2_partial_cones`' Plane/Plane `Depth`): `present_plane`'s
  three-edge sliver-triangle arm, at its `corner(...)` cap check (not
  every vertex in the cell is the corner's or its cap's). Two planes;
  no departure rate is read, so the rate's axis cannot reach it.

**The thousandth sliver's exit under that candidate** (trace run 48576394791): each of the
six `Budget(Depth)` legs is a cone cell `0.049` wide across its ruling, a
few thousandths off the apex, against a plane cell beside the apex. Their
enclosures touch (separation's lower end 0 to `10⁻¹³`), the support test
does not part them, and the walk finds no `Near` piece, so it reads the
pair by distance alone and halves it by metres along `v` to depth 40. The
axis did not make the pair: the walk stops at its first refusal, which
on main is the ruling's departure; signed beside the ruling, it walks on
to this pair. Filed as
`a-cone-plane-cell-pair-touching-beside-the-apex-is-never-read-as-touching-and-halves-along-the-ruling-to-the-depth-floor`
(EMBEDWALK's walk ground).

## The thousandth sliver now holds (2026-12-10, EMBEDWALK, PR 8769)

`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`
(renamed from `…_refuses_beside_its_ruling_at_the_walks_depth`,
`crates/sweep/tests/self_intersection_proves_injectivity.rs`) reads
`Embedded` in every pose at f64, both cones; the `Interval` leg still
refuses at the apex window. Hosted `probe.yml`, default ε, slow set:
PR 8907's head `4acbc9cda9` (without PR 8643) refuses as the old pin
read (run 48653688362); main `df0e599bd9` (8643, before 8907) already
reads `Embedded` in its four poses (run 48653666001), and so do main
before PR 8910 (run 48652100983) and main `65bc9018c8` (run
48649168899). So the move is 8643's cover reading of a cell's support
(`clearance` `Hull::Chart`), not 8910's `clip_to_cell`: 8907 was gated
without 8643. The pin is re-pinned at `Embedded` by PR 8769, with
EMBEDCONE's OK.

## Re-measured on main with the per-cell floor (2026-12-11, embedcone/apex-funnel)

Main `80588231f1` (PR 8930 merged), the gate-log harness
(`embedcone/rate-axis-harness`) merged on top, hosted `probe.yml` with the
slow set, f64. Counts are refused asks / asks; an ask ends at its first
refusal. The harness caps each test (15 min, then 150 min on the re-runs),
so a test that ran out of time is a lower bound, marked ≥.

Runs: default ε sweep 48746783236, mesh 48746968381 and 48753489983;
1e-6 sweep 48747102443 and 48753470869, mesh 48747253611 and 48753510303;
1e-12 sweep 48747389399, mesh 48747543428 and 48753531241.

| test | default | 1e-6 | 1e-12 |
|---|---|---|---|
| `r1_other_half_angles` | 4/1,640 Pairs (cone `2v1` against planes `5v1`, `6v3`) | 56/1,632 Pairs | **0**/1,632 |
| `r1_apex_down` | 4/834 Pairs (cone `3v1` against `4v7`, `5v1`) | 38/826 Pairs | **0**/826 |
| `r1_partial_windows` | **0**/3,152 | ≥47 of 1,257 Pairs (timed out at 150 min) | **0**/3,168 |
| `r1_a_cone_on_a_cylinder` | **0**/413 | 20/413 Pairs | **0**/413 |
| `r1_a_wedge_over_a_half_turn…` | **0**/7 | **0**/7 | **0**/7 |
| `a_plane_through_a_30_degree_cones_apex…`, `…45_degree…` | **0**/117 each | 0/21 each, then the test fails at a split refusing `ConsecutiveOnSectors` (HONE's `a-crossing-vertex-under-a-grazing-plane-refuses-consecutive-on-sectors-as-a-kernel-bug`) | **0**/117 each |
| `an_edge_along_the_axis…`, `an_edge_across_the_apex…` | **0**/189 each | **0**/189 each | 16/189 each, Departure at an edge, cone against a box plane |
| `an_80_degree_cones_top_against_a_box…` | **0**/63 | **0**/63 | 6/63, Departure at an edge |
| `a_small_box_whose_side_holds_the_wrap_seam…` | **0**/13 | **0**/13 | **0**/13 |
| `a_box_face_through_a_virtual_apex_builds_every_op` | **0**/30 | **0**/3 | 12/30 Plane/Plane: Departure at an edge 8, Depth 4 |
| `r2_partial_cones`, `r2_partial_over_a_half_turn…` | **0**/585, **0**/398 | **0**/581, **0**/396 | **0**/585, **0**/398 |
| `a_needle_cone_cut_off_its_apex_lands_its_closed_forms` | 2/18: Sliver (`1v3`/`5v1`), Pairs (`2v1`/`4v3`) | 1/18 Sliver | 14/17 Pairs (`1v3`/`5v1`, `2v1`/`4v3`) |
| `a_cap_moved_off_a_frustum_wedge_apex…` | panics before its asks (`replace_face_offset`, SHELL's row) | the same | the same |
| mesh `a_cone_face_met_on_its_axis…` | 21/60: 18 Pairs Cone/Cone, 3 Departure at an edge | 21/60: 18 Pairs, 3 Depth | as at default |
| mesh `ringed_curved_faces_that_still_refuse…` | 12/108 Departure at an edge, Torus/Plane | 0/72 | 12/108 |
| mesh `split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | 3/17 Departure at an edge | 3/17 | 3/17 |

The 1e-12 Departures on the box-edge rows are the ones PR 8930 pinned
(`a_cone_top_against_a_box_edge_across_its_apex_is_embedded_in_every_pose`
refuses under ε `1e-9`).

**Traced** (default ε, trace trees `embedcone/apex-funnel-t2-*` counting
every `Local` exit by line, and `-t3-*` counting every split by its arm,
shared cell, refining side and the two cells' size ratio; runs
48752567602, 48752591876, 48828731325, 48828737430). The four refusing
asks of `r1_other_half_angles` and `r1_apex_down` read almost no `Local`
(16 a pair): each cell pair is presented. They spend the budget on one
cone/plane pair splitting at `Departure` across the shared **apex
vertex** (about 35,000 to 40,000 splits an ask) and on that pair's distance
splits (20,000 to 35,000), with cells of equal size and no refining side
on most. That is the class of
`a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`: a pair
at the apex whose departure no halving signs. `a_cone_face_met_on_its_axis`
reads the same way at a shared edge. These do not share a cause with the
funnels (`a-needle-funnel-cut-…`, which see).

- 2026-12-11 — (lane `embedcone/apex-funnel`) **Moved since 2026-12-10:**
  at the default ε every census test but `r1_other_half_angles`,
  `r1_apex_down` (4 `Pairs` each), the cut needle cone and the mesh rows
  holds; at 1e-12 the r1 rows hold too, and the box-edge and virtual-apex
  rows refuse; at 1e-6 the r1 rows refuse `Pairs` many times over.
  **Left:** the apex pairs no halving signs (the stuck-pair row), the
  1e-12 box-edge Departures, the frustum wedge's panic, F.

## Re-banded P1 → P2 (2026-12-11, EMBEDCONE orchestrator)

No census test reads a wrong verdict, and no remaining refusal has a cause in the certificate (PR 8962's trace). At the default ε what refuses is the pair budget on a cone/plane pair no halving signs (`r1_other_half_angles`, `r1_apex_down`, `a_cone_face_met_on_its_axis`), which is `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget` (P2), a design choice of which pairs to type; and the funnel shape, parked on EMBEDWALK. Off the default ε the refusals are timeouts under the harness cap at 1e-6 and edge departures at 1e-12, all pinned. P2 until one of those rows moves a verdict.
