---
id: a-plane-horn-of-two-arcs-is-read-by-no-corner
kind: issue
title: A plane face's horn of two arcs (curves leaving a vertex along one ray, one inside the other) is refused Structural by curve_onward; tier 3's tie is not read for it
status: closed
opened: 2026-12-17
priority: P1
cost: M
branch: embedcorner/two-arc-horn
closed: 2026-12-27
pr: 11444
---


## Finding

Found by reading, in the sweep for `embedcorner/horn-beside-vertex`.
That lane's `horn_graph` (`crates/topo/src/injective.rs`) reads a plane's
horn from its curve where the other edge is a line running back along the
curve's ray. `present_plane_corner` reads such a horn from its line. Both
take the line's side from tier 3's tie (`lens_leaves`).

When the corner's other edge is curved and its piece at the vertex runs
back across the columns, `graph_read` goes to `curve_onward`.
`curve_onward` refuses `Structural` where that piece is decided to run
back. That is the case for a horn of two arcs: two circles tangent inside
one another at the vertex, with the face between them. No reading takes
the tie for it. `lens_graph` reads a tied curve against a parallel only on
a cylinder.

When this was filed no measured body had this shape; four do now (below). A
body with one refuses every plane cell beside the vertex, whichever arc is
shared. The reading is the same argument as `horn_graph`. The only change is that
the straight side becomes the other arc, whose own bend `lens_leaves`
does not read.

## Measured bodies (EMBEDGATE landing census, 2026-12-23)

Four slow tests of `crates/sweep/tests/rim_star_nodes.rs` build bodies with
this corner. Main passes all four, and `embedgate/gate` refuses them at rest,
so the row is P1: it blocks landing.

- `the_steep_foot_off_the_node_answers_by_operand_order` (cheapest, about 15 s)
- `a_trace_between_two_edges_in_one_sector_answers_as_seams_off`
- `a_rods_steep_end_through_the_nodes_builds`
- `a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`

**The pose.** Two unit rods with crossing axes, one of them ending in a cap
through the node. Two plane caps share the node vertex alone. The refusal is
`Uncertified { Departure }` at that vertex, plane against plane, at the root:
no lens.

**The corner.** Every unread corner logged, on 38 face and vertex pairs, is a
plane face with two edges at the vertex, both ellipse arcs, neither shared,
leaving it in one direction: 0.000000 degrees between them. In the second and
third tests both caps are unread in some pairs. In the first, the other cap
is presented.

**What differs from the finding above.** The faces share the vertex alone, so
no arc is shared, and the exit is not `curve_onward`'s: it is `beside_curve`'s
unread corner (`unread_corners` not empty).

**Not settled.** The log reads the angle from the two tangents, so it cannot
tell a horn (the face between the arcs, 0) from its complement (the face all
round them, 360). That decides which reading is wanted.

**After it.** The same bodies hold other refusing pairs. The first and third
also refuse cylinder against cylinder along the ellipse they share at the
node, which is EMBEDGATE's cylinder-node group. The first two also refuse
plane against plane at a vertex with both faces presented.

Corners: `probes/landing-census/raw/capcorners.tsv` on
`embedgate/landing-census`, logged on the gate with main and PR 9827 merged.

## Closed (2026-12-27)

PR 11444 merged as `5e4db1abc30`: a plane's horn of two arcs shared along one is read from tier 3's tie and the
other's bend from the vertex (`horn_tied`, `bends_onto_face`, `smaller_cell_reads`). The vertex-alone half is
EMBEDGATE's gate prototype (`HornRay`) and reaches main with the gate; the PR body says what that merge must keep
in `leaves_curve`. Two guards no row can red (a tied piece with no decided advance; `smaller_cell_reads` asking no
depth) are named in the PR body.
