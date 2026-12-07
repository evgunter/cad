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
