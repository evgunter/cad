---
id: two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator
kind: issue
title: Two faces of one plane whose arcs touch at a vertex, bending one way, are parted by no separator the question tries
status: open
opened: 2026-12-23
priority: P1
---


## Finding

`sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` and `…_tangent_to_it_turned`: a disc inside a hole of the plate it stands on, touching the hole's rim at one point, the disc's face and the plate's in one plane. Read off the pose, not traced.

The order-two reading at a vertex two faces share alone (`tangent_at` in `crates/topo/src/injective.rs`) tries one face's own surface against the other, and here both faces lie in it. The plate's face stands on both sides of the common tangent line, so no plane through the vertex parts the two either. The tie's own plane is the faces' plane. What parts them is one arc's upright wall, off which the other arc stands by the tie's parting.

Three pairs at a cylinder's node (`crates/sweep/tests/rim_star_nodes.rs`) were first filed here as parted by the plane of their two tangent lines. They are not: one face's rim bends back across it. They are the arc-return lane's shape.

**The same with the two arcs bending apart, at a record's tie.** Two drums, one standing on the plane of the other's top and beside it, their two rims of that plane tangent at a point inside both. The record ties, and its parting is read each way. The question then refuses `Uncertified`, `Departure`, on the two faces of the plane, at radii 1 and 1 and at 0.3 and 3. Pinned by `record_ties::two_tangent_rims_of_one_plane_tie_and_are_refused_by_the_question`. Here a plane does part the two faces: the one square to theirs through the common tangent, off which each rim bends to its own side.

## Fix

The cylinder an arc of a plane face sweeps square to the face, as a separator at order two, held to the tie.
