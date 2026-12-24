---
id: the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a vertex resting on a face of its own solid, and refuses SelfContactUnread (VertexFace)
status: open
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A vertex–face record refuses `SelfContactUnread { kind: VertexFace }`. Retiring this kind means the injectivity question reading the vertex as a point it shares with the face's interior: the face's run from that point, and the face's side against the vertex's cone.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 14 tests refuse with this kind: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
  - Ten are `a_vertex_read_by_two_sector_passes` and `three_solids_on_one_line` rows.
  - `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::a_ridge_resting_on_its_own_solids_floor_passes_tier_3_prime`.
  - `union_flush_onto_edge_contact::a_dangling_null_edge_holding_another_pairs_cut_builds_in_every_op`.
  - `census::self_touch::the_mould_of_a_pyramid_on_a_plate_holds_tier_three_prime` (slow set, `topo` lib): the pyramid's apex on the plate.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` estimated about 56 across the workspace with `sweep::all` extrapolated (`the-at-rest-gate-certifies-embedding`, `## Measured (lane C, 2026-12-06)`). This change leaves that kind as it was.

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`topo` `a_vertex_read_again_classes_every_edge::every_edge_a_vertex_read_again_reads_is_classed_against_the_germ`
holds no record, and its asks refuse `Budget(Depth)`. Assigned here by
shape, not by a record (runs 48538232207 and 48542494378):
- The refused pair is Plane `1v1` against Plane `12v1`, at 90°, sharing
  nothing. Its distance lower bound is in the band (7e-10), and the
  carriers' samples meet to 6e-6 at (1.501, 1.000, 1.0), cells being 7e-4.
- Whether that touch is a vertex on a face, and so this kind, is not
  read.
- Of the same test's 1,730 log-and-pass asks, 30 refuse on a budget and
  85 answer `Crosses` at a distance of 9.7e-16 to 1.9e-15. That is a sub-ε crossing
  verdict, not a budget, and it is not traced here.

## A cylinder face is read (2026-12-23)

`census::self_ties` ties a vertex resting inside a cylinder face as it does one
inside a plane, and the question punctures the face there
(`census::ties::reads_inside`). The two `reach_wall_chord_rows` tests that refused
`VertexCurvedFace` build: `a_cube_touching_a_drum_at_a_corner_answers_its_closed_form`
and `a_vertex_on_a_curved_face_is_confirmed_by_its_trim`.

- **What certifies.** Logged over a corner on a drum's wall, standing off it and
  reaching in from it: each of the 18 pairs of cells certified at the vertex alone
  was parted by the wall's own carrier, the other face leaving it at first order
  (`injective::departure`'s first separator). No new arm.
- **It rests on the sides.** A corner wholly in the wall's own material reads
  embedded at the question, and the sides at the vertex refuse it. The finish reads
  them first (`record_ties::a_finish_reads_the_sides_at_a_walls_corner_before_it_asks`,
  `record_ties::a_corner_on_a_wall_from_inside_its_material_is_refused_by_its_sides`).

**Left on this row:**

- A vertex on a sphere, cone, torus or spline face still refuses `VertexCurvedFace`.
  No body is known to ask for one.
- A corner with an **edge tangent to the wall across it** (square to the ruling,
  bending off at second order) is valid, and its sides pass. The question refuses it
  `Uncertified { Departure }`: nothing parts the two at first order. Typed, but slow
  (below). No test's body has the shape.
- A corner with a whole **face on the wall's tangent plane** is refused by its sides,
  undecided (`Curved(Unreadable)`).

**Two bodies that refused at once are now asked, and take about ten seconds** alone in
CI's build settings, a minute or more on a loaded machine. Before, the corner's record refused `VertexCurvedFace` and the
question was not asked. Each is on the row whose reading frees it:

- the corner with an edge tangent to the wall across it, 11 to 13 s:
  `a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body`;
- a cavity of a block with an edge along the wall's ruling, tied at its corner alone,
  9 s: `the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid`.
