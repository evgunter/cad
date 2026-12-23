---
id: a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor
kind: issue
title: The grazing plane's boolean bodies run the distance walk to the depth floor, the cylinder against three plane faces, once their both-shared corner is read
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart]
---


## Finding

From `embedchart/both-shared` (2026-12-03), measured through the census door
(`TMP_GATE`, at-rest doors, never acted on) on main `2e381f385` with that
unit's fix, dev profile at opt-level 1.

`a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section`
(which itself fails on main at its `:396`, `ClassificationInvariant`, before
and after): on main its bodies' refusals were all `departure`'s both-stuck
return at depth 0 (10 of 71 asks), the plane's two shared ellipse arcs
against the cylinder's three walls at the vertex. With that corner read,
none refuses there; the asks that refuse now run the distance walk to the
depth floor (`site=distance depth=40`, `Budget { Depth }`), the cylinder
`2v1` (its cell `u ≈ [0.998, 1.0]`, `v ≈ −0.07`) against plane faces `6v5`,
`8v1`, `8v3`: 14 floors and 1 departure floor in the first 72 asks, and the
run passes 600 s at the census door where it took 71 s. Which pairs these are
and why the walk does not part them is not traced.

## A traced instance: a tangent neighbour pair with no shared cell in reach (EMBEDCHART, 2026-12-06)

From `embedchart/reflex-unshared-clip`, on
`origin/embedchart/reflex-unshared-clip-measure` (`embedgate/gate-measure`
with main `e5cb19f38b`, the gate on, `TMP_TRACE`; a trace line at the
distance walk's `Budget` refusal in `clearance.rs`), dev profile at
opt-level 1, f64. Once the cylinder's cell at the vertex is read
(`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`),
two tangent-pair bodies certify that cell and then refuse here:

- `editor-core::all intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves`:
  the cylinder `3v3` against the cylinder `7v3`, tangent along the ruling
  `20v1`, vertex `11v1`. The pair refusing at depth 40 on the distance
  path (`Budget { Depth }`, `below` open) is `3v3`'s cell `u ∈ (0.92639,
  0.92684)`, `v ∈ (−0.5, −0.49902)`, `4.5e-4` short of the ruling's line
  `u = 0.92730`, against `7v3`'s cell at the vertex. No shared cell is in
  both cells' reach, so `Near` is empty and the pair is not a touching
  pair. The faces are tangent, so their gap there is second order in the
  cell's distance from the ruling, and the cells' boxes are no thinner:
  no depth parts them. The same exit at depth 48 and 60 (`TMP_DEPTH`),
  and on main too once the depth floor is raised.
- `editor-core::all intent_s6_e_traced_on_a_face::a_boss_on_a_box_mated_flat_onto_the_cap_is_tangent_for_every_tilt`
  (Cylinder/Plane): `Uncertified Departure at edge` on main, `Budget Depth`
  with the vertex cell read; not traced further.

The grazing plane's pairs above (a cylinder cell `u ≈ [0.998, 1.0]`
against plane faces) look like the same class: a cell beside a tangent
contact that holds no shared cell, against one that does. That is
unchecked.

## Plane/Plane instances (EMBEDWALK planar lane, 2026-12-07)

Measured on `embedwalk/planar-depth` (main `23e588d822` with the plane
face's part of a cell read on the distance path), by a probe-only hook
that asks `clearance::embedded` over each finished solid's plane faces
at depth 40 and 65,536 pairs, and a trace at the distance walk's
`Budget` refusal. Each of these still refuses `Budget { Depth }` on a
pair that **shares** a vertex or an edge, at a cell pair the distance
path reads because no shared cell is in both cells' reach (`Near`
empty), with the cells' support gap at zero to rounding or inside the
band:

| test (`sweep::all`) | faces | shared | support gap |
|---|---|---|---|
| `a_grazed_rim_never_pinches::a_grazed_rim_lands_whole_or_refuses_typed` | `2v1`, `8v1` | vertex | −1.2e-15 |
| `a_vertex_on_a_grazing_plane::an_unresolved_section_reading_keeps_the_offsets_verdict` | `2v1`, `8v1` | vertex | −8.5e-13 |
| `an_arc_tangent_at_a_boolean_vertex::a_round_tilted_to_bend_its_arc_out_of_the_slab_answers` | `4v1`, `8v3` | edge | −5.0e-16 |
| `a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume` | `2v1`, `8v1` | vertex | −6.7e-16 |
| `section_end_poses::a_section_end_reads_the_same_wherever_the_part_sits` | `2v1`, `6v1` | vertex | −5.7e-16 |
| `section_end_poses::along_the_miss_the_vertex_and_its_section_end_read_one_offset` | `2v1`, `6v1` | vertex | +1.0e-9 |
| `bool5r1_probes::probe_the_dimple_lune_through_revolve_across_the_slit_window` | `1v1`, `2v1` | two vertices | +7.3e-9 |
| `join_rc_probes::reflex_corner_a_hair_off_flush_passes_its_own_census` | `1v1`, `10v5` | edge | −1.2e-3 |

The first six read as this row's shape on planes: two faces leaving a
shared vertex or edge along one plane to rounding, so the cells beside
the shared cell are as close as the band and no depth parts them. The
seventh's gap is a few bands. The last one's cells overlap by a
millimetre along every direction read, which is none of these, and is
not traced.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

Faces that meet at a shared edge or vertex and approach each other tangentially beside it run to the depth floor, or to the pair count. Examples: a kiss, a near graze, a near-tangent cut, and the folded lid, whose lid plane stands 5e-5 inside its cylinder along their two shared vertices. The 2026-12-06 rows named here (the reflex corners, `intent_s6_d`, `intent_s6_e`) still refuse.

- `others` `build::tests::the_folded_lid_imports_whole_where_the_file_tells_its_lids_apart`: Depth Plane/Cylinder
- `others` `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves`: Depth Cylinder/Cylinder
- `others` `intent_s6_e_traced_on_a_face::a_boss_on_a_box_mated_flat_onto_the_cap_is_tangent_for_every_tilt`: Depth Cylinder/Plane
- `sweep` `a_coaxial_kiss_along_a_circle::an_ellipse_at_its_major_vertex_beside_the_torus_circle_answers_typed_or_at_its_closed_form`: Depth Plane/Cylinder
- `sweep` `a_coaxial_kiss_along_a_circle::an_ellipse_at_its_minor_vertex_beside_the_torus_circle_answers_typed_or_at_its_closed_form`: Depth Plane/Cylinder
- `sweep` `a_tangent_joint_on_near_concentric_carriers::a_joint_at_a_crossing_builds_a_corner`: Pairs Cylinder/Cylinder
- `sweep` `a_touch_on_a_glued_tangent_line_reads_the_glues_decision::a_hair_off_the_kiss_answers_one_kind_in_both_orders`: Depth Cylinder/Cylinder; Pairs Cylinder/Cylinder
- `sweep` `an_arc_tangent_at_a_boolean_vertex::a_round_tilted_to_bend_its_arc_out_of_the_slab_answers`: Depth Plane/Plane
- `sweep` `an_arc_tangent_at_a_boolean_vertex::a_tilted_dipping_round_meets_the_slab_in_its_closed_form`: Depth Plane/Cylinder
- `sweep` `join_rc_probes::reflex_corner_a_hair_off_flush_passes_its_own_census`: Depth Plane/Plane
- `sweep` `near_tangent_census_edge_face_lane::the_edge_face_lane_escalates_no_proxy_on_the_near_tangent_poses`: Depth Plane/Plane
- `sweep` `rest_zip_admission::the_tangent_site_keeps_building_pure_contacts`: Depth Cylinder/Plane
- `sweep` `review_4781_r1_probes::review_4781_near_tangent_cylinders`: Pairs Cylinder/Cylinder
- `sweep` `section_ellipse_seam_poses::a_slab_face_nearly_along_a_ruling_builds`: Depth Cylinder/Plane
- `sweep` `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`: Depth Cylinder/Cylinder; Depth Cylinder/Plane; Depth Plane/Cylinder
- `sweep` `spheres_crossing_off_every_edge::a_ball_near_tangency_builds_at_the_default_band`: Depth Sphere/Sphere
- `sweep` `split_tangent_edge_curved::a_near_graze_of_a_cylinder_never_answers_wrongly`: Pairs Cylinder/Plane
- `sweep` `split_tangent_edge_curved::a_plane_off_a_hole_wall_reads_each_decision_across_the_band`: Depth Cylinder/Plane
- `sweep` `split_through_a_ruling::a_near_tangent_cut_through_a_frustum_ruling_never_answers_wrongly`: Depth Cone/Plane
- `topo` `a_reflex_corner_pierced_through_a_plate::a_reflex_corner_whose_two_pieces_fall_in_a_plate_builds_or_refuses_typed`: Depth Plane/Plane
- `topo` `a_reflex_corner_pierced_through_a_plate::a_reflex_corner_whose_two_pieces_stand_out_of_a_plate_builds_or_refuses_typed`: Depth Plane/Plane

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

Faces leave a shared edge or vertex along nearly one plane: the dihedral
is within about 1° of flat or of folded back. The pair goes to the
distance path beside the shared cell, `Near` is empty, and the carriers'
samples over the two cells meet to within a few 1e-5 m or less. Traced in
runs 48540071534, 48543410160 and 48545622206 (`Budget(Depth)` unless
noted):

| test | faces | angle between normals | nearest / cells |
|---|---|---|---|
| `sweep` `band_mixed_chain_across_a_cut::a_fillet_band_crosses_a_posts_cut_as_one_face` | Cylinder `5v1` / Plane `7v5` | 0.06° | 1.6e-5 / 1.2e-3 |
| `sweep` `band_mixed_chain_across_a_cut::a_chamfer_band_crosses_a_posts_cut_as_one_face` | the same pair | 0.06° | 1.6e-5 / 1.2e-3 |
| `sweep` `reach_continuation::a_sharp_plate_offset_over_a_rounded_one_unions_in_either_order` | Cylinder `4v1` / Plane `5v1` | 0.11° | 5.7e-6 / 2.4e-3 |
| `sweep` `section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` | Cylinder `4v1` / Plane `11v1` | 179.4° (folded back) | 5e-8 / 2.5e-3 |
| `sweep` `band_mixed_corner_odd_plus_one::the_mixed_corner_recourse_builds_where_it_says` | Plane `1v1` / Cylinder `14v1` | 179.3° | 3.9e-5 / 2.8e-3 |
| `sweep` `band_ruled_cap_ring::a_tilted_bore_inside_at_both_caps_through_the_ball_mid_length_refuses` | Cylinder `7v3` / Cylinder `9v3` | 0° | 1.4e-5 / 4.8e-4 |
| `sweep` `band_ruled_cap_ring::a_thin_steep_bore_inside_at_both_caps_through_the_ball_between_refuses` | Cylinder `7v3` / Cylinder `9v3` | 0° | 1.1e-5 / 3.6e-4 |
| `topo` `boolean::refusal_routes::offer_rows::wedge_tilted_into_a_block_subtract` | Plane `1v1` / Plane `9v3` | 0° (coplanar) | 2.3e-5 / 2.8e-3 |

- **The cap ring rows** refuse `Budget(Pairs)` at depth 30. They are two
  faces of one cylinder that share both rulings (`(0, 0)`, `(3, 3)`). The
  partner's cell is `Inside` its face and holds none of its boundary.
- **`wedge_tilted_into_a_block_subtract`'s** lower bound is in the band
  (2.4e-10); 9,644 of its 9,942 splits are on this path.
- **What `parted_on_faces` read**: a part of 4 corners on the plane side
  and the curved side whole, on every row of the first five where it was
  read.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

The two `section_end_poses` rows in this row's Plane/Plane table no
longer refuse `Budget(Depth)`. They now refuse `Uncertified { Departure }`.
Both reach the split's finish as `ResultNotAtRest`:
- `section_end_poses::a_section_end_reads_the_same_wherever_the_part_sits`
  (`crates/sweep/tests/section_end_poses.rs:692`): `2v1`/`6v1` at vertex
  `1v1`, and `4v1`/`8v3` at edge `10v1`, by pose;
- `section_end_poses::along_the_miss_the_vertex_and_its_section_end_read_one_offset`
  (`:743`): `2v1`/`6v1` at vertex `1v1`.

Same faces, same shared vertex, but the refusal arm changed: departure
(touching pairs) rather than the distance path. Not traced.
