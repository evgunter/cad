---
id: offset-doors-read-no-global-topology-change-beyond-the-axial-caps-meeting-line
kind: issue
title: The offset doors read no change of global topology beyond the axial door's caps' meeting line
status: open
opened: 2026-12-06
priority: P0
cost: H
---


## What

The axial door, `topo::offset_charts_together`, now refuses one global
topology change that no corner or edge solve sees. `meeting_lines_hold`
in `crates/topo/src/offset_axial.rs` catches two planes parallel to the
axis, sharing no edge, whose meeting line the offset carries into
another region of a coaxial cylinder, sphere or torus. It reads the
region by the wall's boundary radii, so it also catches a line that
crosses a torus's whole tube in one offset. It refuses that as
`ReplaceFaceError::TogetherAxialMeetingLine`. Every other change of the
same kind still goes unread. `offset_surfaces_together`
builds wrong bodies so ("Wrong bodies", below). For the axial cases no
fixture has been built. This row records where the detector does not look.

**Not read by the axial detector** (its doc lists the same cases):

- a cone wall. A line parallel to the axis crosses every cone, so its
  side never changes under the full-surface read. A read bounded by
  the face's station range would see it;
- a meeting locus that involves a plane normal to the axis (a line
  across the axis), or a curved wall (a circle);
- the station planes' slab. A crossing that falls only outside the
  slab still refuses, which is conservative;
- a line that a third axis-parallel plane cuts away in the operand
  but not after the offset, or the reverse. Only the moved pose's cut
  is read;
- a cut by a third plane that is not proven to support the operand.
  The proof reads the scope's cover, which over-reaches around curved
  faces. Where that cover pokes past the plane, the line is read
  anyway, so the miss is a refusal, not a wrong body. A tighter
  support would let more convex bodies through;
- the wall's own face extent. The whole surface of revolution is read,
  which matches the extend-and-trim offset but can refuse a line that
  crosses the surface only where no face of the wall stands.

**No read at all**: `offset_planes_together`
(`crates/topo/src/offset_together.rs`) and `offset_surfaces_together`
(`crates/topo/src/offset_general.rs`) solve corners and edges locally,
the same way the axial door did. Neither one names a check for an
offset that creates an edge, splits a face, or removes one. The
second builds wrong bodies. The first is not measured: a fixture to try
is a non-convex prism grown past a slot's half-width, or a polyhedron
with an edge shrunk past zero.

## Owed

Measure the two doors on such fixtures. Then, for each case listed
above, decide whether it can be reached and whether to widen the axial
read.

- 2026-12-06 — (SHELL orchestrator, from PR 8525's re-review) A fixture to try: the cut-away skip treats an operand-supporting plane, in its MOVED pose, as bounding the extend-and-trim offset. That holds where the plane is a face of the support set. It has not been tried on a body whose extreme along the plane's normal is reached only at a vertex of two other faces.

## 2026-12-06: the support PR 8186 reads fires the skip on more bodies

PR 8186 reads a third plane's support off the scope's faces'
boundaries and their carriers' crests (`offset_axial::supports_scope`,
`cover::face_support_along`), no longer off their covers' hull. On the
fat elbow grown by 0.1, 0.2 and 0.25, whose torus faces are rimmed by
spirics, the cover's support margin along each cap was 1.7 (the whole
tube, `Positive`: the line was read). The new margin is 0 to 2e-16
(`Zero`: the plane is proven to support). Both readings were measured
by the review's probe 47702330101. The new verdict is right, but on a
body with a third axis-parallel plane and a torus or sphere face, the
skip now fires where main's never did. The skip's own argument (an
operand-supporting plane, in its moved pose, bounds the moved body) is
the one this row already holds. No fixture in the workspace has three
axis-parallel planes and a torus or sphere face, so no end-to-end row
exercises the skip on a curved scope. `supports_scope` is pinned only
at unit level (`offset_axial::support_rows`, on a sphere cap).

## Wrong bodies: a moved wall breaks through an edge at a new place (2027-01-02)

A rod (radius 1, from z = -4 to 0) less a second rod, the tool, whose wall meets the top rim along one
stretch. The faces are offset together by `offset_surfaces_together`. In the moved place the tool's wall
meets the rim along two stretches. Each old corner finds its own crossing, and nobody claims the two
new ones, so the move keeps the old vertices, edges and faces with a bite left out.
`topo::finish` and `validate_pseudomanifold` both pass the body.

At ε 1e-9. "Moves" are the top cap, the rod's wall and the tool's radius, in that order; the
volume "afresh" is of the same rod and tool drawn in their moved places:

| tool: a point of its axis; the axis | radius | moves | volume, moved | afresh | vertices, edges, faces: moved / afresh |
|---|---|---|---|---|---|
| (0.006466365868656565, 0.4763679296411705, 0.48212691345970304); (-0.6394574785088446, -0.71486506349479, 0.2829524238696334) | 0.9214766375667867 | 0, 0.1694665492613568, 0 | 16.352865 ± 4e-6 | 16.340921 ± 5e-6 | 6, 9, 5 / 8, 12, 6 |
| (-0.31517963353128353, 1.3987246934218271, 0.8583546924811869); (0.016529676404707132, -0.9935406928105397, 0.11226603015831783) | 1.2650834330094642 | -0.036536157222001375, 0.1791209703210285, -0.03000450543770829 | 16.947095 ± 9e-7 | 16.929385 ± 1e-6 | 6, 9, 5 / 8, 12, 6 |
| (-0.21602128160323741, -0.5195450746534593, 0.06446749794245155); (-0.15860339666514936, -0.77087613444875, -0.6169237780339076) | 1.1157610208620414 | 0.02529765147074913, 0.24573314830602705, 0.033455911935879656 | 16.071125 ± 2e-5 | 16.061910 ± 2e-5 | 6, 9, 5 / 8, 12, 6 |

The first moves the rod's wall alone.

**How many.** The draw is `probe/rim/src/bin/merge.rs` on `boxfinish/probe-round-edge-bodies`
(81cbef38e32), run as `merge <seed> 1200` with seeds 1, 2 and 3; it draws tools at random, a third of them
united with the rod and not cut from it, and keeps the moves that change how many stretches there are.
Of 274 moves from one stretch to two, 57 were built and 217 refused. None of the 57 is right: the volume
shows 51 of them wrong (by 4e-7 to 0.018), five have the old vertices, edges and faces and a volume too
near to tell, and one could not be drawn afresh. Main at 5348f497054 builds the same 57. Of 228 moves
from two stretches to one, none was built.

**Why nothing refuses it.** The body's vertices, edges and faces are consistent with each other, and
each vertex is on its faces. What is wrong is that two faces cross away from their edges. That is global
self-intersection, which tier 3 does not ask (`crates/topo/src/validate.rs`, "Global
self-intersection / minimum clearance"); asking it of every finished body is
`work/embedgate/the-at-rest-gate-certifies-embedding.md`.

**A criterion.** On every moved edge, the crossings with each moved wall that borders a face beside it
are the edge's own corners, and no more. A crossing left over is a stretch that the move would have to
add, and the door refuses it. It is asked of the edge as it stands after the move, and needs nothing of
the way there. The crossing table that a moved corner is kept by (`offset_derive::kept_root`) already
finds the crossings of a line, a circle or an ellipse. A wall that reaches a face inside all of its
edges is not seen by it.
