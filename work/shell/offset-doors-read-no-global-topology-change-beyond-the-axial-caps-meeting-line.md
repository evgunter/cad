---
id: offset-doors-read-no-global-topology-change-beyond-the-axial-caps-meeting-line
kind: issue
title: The offset doors read no change of global topology beyond the axial door's caps' meeting line
status: open
opened: 2026-12-06
priority: P2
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
same kind still goes unread. As of this filing, no fixture has been
built for the cases below, so none is known to build a wrong body.
This row records where the detector does not look.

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
offset that creates an edge, splits a face, or removes one. Nothing
has been measured to show either door returns a strict subset. The
next step is to look for a fixture: a non-convex prism grown past a
slot's half-width, or a polyhedron with an edge shrunk past zero.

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
