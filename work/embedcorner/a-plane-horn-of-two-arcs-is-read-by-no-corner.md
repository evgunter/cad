---
id: a-plane-horn-of-two-arcs-is-read-by-no-corner
kind: issue
title: A plane face's horn of two arcs (curves leaving a vertex along one ray, one inside the other) is refused Structural by curve_onward; tier 3's tie is not read for it
status: open
opened: 2026-12-17
priority: P1
cost: M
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

No measured body has this shape yet. A body with one would refuse every
plane cell beside the vertex, whichever arc is shared. If a body is found,
the reading is the same argument as `horn_graph`. The only change is that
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

**Which side the face is on.** Each is a horn, the face between the two arcs,
and none is its complement: tier 3 keeps the tie at every one of these corners
and records it `Cusp` (`TiedVertex::horn()`, `WedgeEnd`), on the cap itself.
Printed where the certificate takes the tie from tier 3's facts, over the four
tests; the last two were cut at 600 s.

**After it.** The same bodies hold other refusing pairs. The first and third
also refuse cylinder against cylinder along the ellipse they share at the
node, which is EMBEDGATE's cylinder-node group. The first two also refuse
plane against plane at a vertex with both faces presented.

Corners: `probes/landing-census/raw/capcorners.tsv` and, with the horn,
`corners-horn.tsv` on
`embedgate/landing-census`, logged on the gate with main and PR 9827 merged.
