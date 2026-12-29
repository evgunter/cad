---
id: a-plane-face-with-a-corner-on-its-own-edge-does-not-mesh
kind: issue
title: A plane face whose corner stands on another of its own edges refuses to mesh: UnresolvedWinding on a triangle of three points of one line
status: open
opened: 2026-12-28
priority: P1
---

Found by SECTARMS' lane on `main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop`, at ε 1e-9.

## What

A block with a slot (a U seen from above) and a square post between its arms,
a corner on each, stand on a floor. (U + post) + floor builds: the right
volume, valid at tier 3′ with its records. The floor's face is one cycle that
passes one of the two touches at a vertex and touches itself at the other,
where the post's corner stands inside the U's edge, which a vertex–edge record
names. `mesh::tessellate` refuses it:

`UnresolvedWinding { corners: [(−0.5, 0, −0.5), (−0.5, 1, −0.5), (−0.5, −0.7, −0.5)], height: 0.0 }`

The three are the post's corner and the two ends of the edge that it stands
on. The edge's chords do not stop at the corner, so the triangulation makes a
triangle of no area across it. By reading the refusal, not traced in the code.

The same touch of two edges, inside both, meshes
(a round of three rods, or a rod between two walls).

## Poses

`a_round_closed_at_a_vertex_closes_a_face` in
`crates/sweep/tests/two_cycles_of_a_face_that_touch_are_one.rs` builds the
scene.

## Since 2026-12-29: the scene meshes, the mesher is as it was

The touch cuts the floor's top apart, and the boolean now makes it a vertex and
what the arms and the post close in a face of its own
(`crates/topo/src/boolean/cut_apart.rs`). That row asks for the mesh, and has it
in every order.

What is left is a corner on the face's own edge with the void between them, such as
an arm's tip that rests on the edge of its own slab: that face stays one, with its
record, and nobody has asked whether it meshes. Next step: build that body and ask.
Close this if it meshes.

P1: a valid body from everyday operands cannot be drawn.

## Done when

A body with such a corner, the void between, meshes, watertight, and a row asks it to.

## With a chord point at the corner (PR 12237, 2026-12-29)

The edge's chords stop at the corner now, and the face still does not mesh. It is
one face of two regions that meet at the point: the face lies on both sides of the
corner, so no one pass of the boundary bounds a triangle there, and it refuses
`PinchWedge`. No choice of chords cures that. PR 12180 has the boolean divide such a
face, and with both every one of them meshes. Read in 12 poses, this scene and the
post between a wall and a plate's edge, in the orders that leave the record:

| | main | PR 12237 | with PR 12180 |
|---|---|---|---|
| 48 bodies | 46 refuse, 2 panic | 48 refuse, `PinchWedge` | 48 mesh |

An import of such a face, where its touch is on record, is left too.
