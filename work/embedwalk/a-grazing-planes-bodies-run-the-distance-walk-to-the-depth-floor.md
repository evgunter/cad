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
