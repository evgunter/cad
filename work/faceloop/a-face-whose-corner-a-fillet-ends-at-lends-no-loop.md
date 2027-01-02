---
id: a-face-whose-corner-a-fillet-ends-at-lends-no-loop
kind: issue
title: A face at whose corner another edge ends lends no loop, and a filleted box's side walls are such faces
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
branch: faceloop/blended-corners
---

Found by a review of FACELOOP's U2 (PR 11597). A profile that holds a loop of
its face reads each joint off the one edge between the two walls beside it
(`crates/topo/src/loop_joints.rs`). Where another edge ends at the corner
there is no one such edge, and the profile refuses
(`FaceLoopFault::Joint`, `LoopJointRefusal::Valence`).

**That is ordinary work, and not a corner case.** Fillet a box's four
uprights and then its top rim: each of its four side walls refuses, since a
section edge of the two bands ends at each of its top corners. The review drew
every planar face of some ten bodies (a filleted box, a keyed pipe, the same
mirrored and turned, a shelled box, a turned segment, a union, an
intersection), and these four walls were the only ones that this refused. The
refusal names the corner by its two sides and says to draw the loop, or to
draw on the body before the later fillet.

**What would state the joint.** On such a wall both neighbours are blend
bands, tangent to the wall along the sides that they share with it. So no
wedge between the two walls says how the sides turn, however many edges are
between them: the wall's own two sides do. Two readings to weigh:

- **the turn itself**, where a margin decides it. The two sides' directions
  at the vertex, in the face's plane, either cross or do not. A crossing that
  is decided is a corner whatever else ends there, which answers every wall
  above. A turn in band is refused still, since a slight corner and a smooth
  joint look alike there, which is why U1 reads the body in the first place.
- **what the operation states**: a fillet knows which of the sides that it
  leaves run on smoothly. That answers the smooth joints as well, and wants
  the statement kept on the body.

The first is the smaller, and is what this row's cost is for.

Done when each side wall of that box lends its outline, at every scalar, and a
smooth joint at such a vertex still refuses or is read as smooth, and never as
a corner.

## Built (2027-01-02)

The first reading. Where no one edge lies between the two walls,
`topo::face_loop_joints` reads the sine between the loop's two sides at the
vertex, about the face's normal, at the lesser of their reaches
(`JointTurnRead::Turn`). Decided past the band either way it is a corner, and
the joint says so by `JointRead::Turn` with no edge between. A turn of zero, a
turn in the band, and a side whose direction nothing bounds (a spline's)
refuse as before, and `LoopJointRefusal::Valence` says which (`NoTurn`). So a
smooth joint or a cusp there is refused, and never read as a corner.

The second reading, what the operation states, is not built: a smooth joint
at such a vertex still refuses.
