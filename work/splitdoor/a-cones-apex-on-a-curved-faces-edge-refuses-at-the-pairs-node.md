---
id: a-cones-apex-on-a-curved-faces-edge-refuses-at-the-pairs-node
kind: issue
title: A cone's apex on an edge or a vertex of a curved face, the section crossing itself there, refuses at the node
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Filed from the lane that gave the apex incidence one home
(`splitdoor/apex-one-home`).

## What

A cone's apex inside a curved face is pierced: each germ is the arc end
the pair's section lists at the apex (`node::apex_arc`). An apex on an
*edge* of that face, or at a vertex of it, is a vertex pair, and there the
section's node is read for a plane alone. So where the curved face's
tangent plane at the apex cuts the cone in two rulings, every op in either
order refuses `NodeUnbuilt { why: GermOnNode }`.

Measured on the lane's head, the cone of height 1 with its apex on a seam
(or the pole) of a ball of radius 0.4, on a wall edge of a rod and of a
bore of the same radius, and on the wrap edge of a second cone: at 30° and
45°, the partner's normal 0.9, 1.55 and 2.0 off the cone's axis, at ε 1e-6;
and at 1.55 at ε 1e-9. The same poses with the apex a step inside the face
build. Where the tangent plane clears the cone (a touch) the vertex pair
builds.

A *wedge* of a cone (the cone of 30° revolved through 5.5 radians) with its
tip on a rod's wall edge refuses even as a touch, `VertexPairAtConeApex`
(`boolean/fan.rs`), on main and here; the whole cone in the same pose
builds.

## Where to look

`boolean/insert.rs`, the branches of the survivors: it takes the node's
arc where `vtxfac::apex_line_pair` says the pair is a plane's two
generators, and otherwise asks `join::germ_branch`, which refuses a site at
a node. The germ's direction there is the sector pair's own line, the
ruling in the edge's face's tangent plane, so the arc is the node's along
it, as at the pierce. Unmeasured: whether the join then pairs an arc that
leaves the apex into one of the edge's two faces and ends across the edge.
