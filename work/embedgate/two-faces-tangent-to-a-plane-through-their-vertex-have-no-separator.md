---
id: two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator
kind: issue
title: Two faces of one plane whose arcs touch at a vertex, bending one way, are parted by no separator the question tries
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-23
---


## Finding

`sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` and `…_tangent_to_it_turned`: a disc inside a hole of the plate it stands on, touching the hole's rim at one point, the disc's face and the plate's in one plane. Read off the pose, not traced.

The order-two reading at a vertex two faces share alone (`tangent_at` in `crates/topo/src/injective.rs`) tries one face's own surface against the other, and here both faces lie in it. The plate's face stands on both sides of the common tangent line, so no plane through the vertex parts the two either. The tie's own plane is the faces' plane. What parts them is one arc's upright wall, off which the other arc stands by the tie's parting.

Three pairs at a cylinder's node (`crates/sweep/tests/rim_star_nodes.rs`) were first filed here as parted by the plane of their two tangent lines. They are not: one face's rim bends back across it. They are the arc-return lane's shape.

**The same with the two arcs bending apart, at a record's tie.** Two drums, one standing on the plane of the other's top and beside it, their two rims of that plane tangent at a point inside both. The record ties, and its parting is read each way. The question then refuses `Uncertified`, `Departure`, on the two faces of the plane, at radii 1 and 1 and at 0.3 and 3. Pinned by `record_ties::two_tangent_rims_of_one_plane_tie_and_are_refused_by_the_question`. Here a plane does part the two faces: the one square to theirs through the common tangent, off which each rim bends to its own side. The rim's cylinder parts them as well, and the row now asks for that: `two_tangent_rims_of_one_plane_tie_and_part_the_faces_beside_each_other`.

## Fixed by

`rim_cylinder_read` in `crates/topo/src/injective.rs`: the cylinder a plane face's circular rim sweeps about its axis is a separator. The face is read off its rim by value, the other face at order two, held to tier 3's ties. In the two tests the touch is two vertices a contact record joins, so it stands on the ties tier 3′ keeps across a record (`tied_vertex::ties_across`).

The poses with one-segment rims build. **Both tests stay red**, for their poses with two-arc rims. Those refuse at another pair, which this row does not own: the plate's top against half of the hole's wall. That is `a-disc-whose-rim-runs-through-a-vertex-is-asked-for-both-ends-in-a-cell-that-holds-one`.

## Read 2026-12-28

The unions of a boss over a hole "tangent inside", asked on 384 poses at 1e-9: at `7f8c3d78cae`, 96 were refused, all with two-arc rims. With PR 10468 merged into that commit, all 384 are embedded. PR 10468 is on the gate since `9346748cdd1`. Not run here: the same poses at the other two ε, and the drums.

**2026-12-29.** `rim_cylinder_read` is gone. A surface between the two rims reads the same pairs and the ones with an ellipse or a line (`rims_parted`).
