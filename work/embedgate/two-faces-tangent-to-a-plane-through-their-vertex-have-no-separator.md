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

## Fixed by

`rim_cylinder_read` in `crates/topo/src/injective.rs`: the cylinder a plane face's circular rim sweeps about its axis is a separator. The face is read off its rim by value, the other face at order two, held to tier 3's ties. In the two tests the touch is two vertices a contact record joins, so it stands on the ties tier 3′ keeps across a record (`tied_vertex::ties_across`).

The poses with one-segment rims build. Those with two-arc rims still refuse, at another pair: the plate's top against half of the hole's wall (`a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`).
