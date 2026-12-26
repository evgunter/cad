---
id: a-wall-a-motion-keeps-in-one-plane-is-built-off-it-by-rounding
kind: issue
title: A wall that a motion keeps in one plane is held as a spline net that is flat only to rounding, so it is read as an apex
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Split from `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`,
whose other half (the tangent held at a pinned corner) is built.

**What happens.** A sweep that turns about one of its profile's edges
(`a_sweep_turning_about_a_profile_edge_builds_its_wedge`,
`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`, v-degree 2 through
three stations) keeps the profile's two edges square to the axis each in its
plane, so the wall of each is a flat fan about its corner. One is held as a
net that is not flat, and is read as an apex. With an unread edge refused at
rest, the body refuses on three of its rims (`SliverDihedral { check: Span }`).

**Measured** (`f64`, default ε, 2026-12-26). The stations are not at fault:
each puts every control point of that edge at `z = -0.3`, bit for bit. The
interpolation solves each coordinate apart (`skin_with`,
`crates/sweep/src/skin.rs`), and hands back `-0.29999999999999993` for the
middle control points. With a coordinate that every station shares passed
through unsolved, as a point they share is today, the test builds under the
refusal. The other fan lies at `z = 0`, which the solve keeps.

**It is not the held tangent's mechanism.** No control point of the fan is
held but the corner: they turn, and what is kept is a plane. So there is no
pair of points to write as one.

**What it needs.** Two ways, and they do not reach equally far:

- **Pass a shared coordinate through the solve.** An interpolation of one
  value is that value, so it is true in every pose, and it is what the skin
  does for a shared point. It reaches only a plane square to a coordinate
  axis. In any other pose the stations' own points round off the plane, and
  no net of `f64` points holds it.
- **State the wall as the plane it is.** The door decides that the motion
  keeps the segment's plane, and the wall's face is a `Surface::Plane`, as a
  path sweep's turn has it. It reaches every pose. It changes what a loft's
  wall is stored as, which is the question that
  `a-planar-pinned-loft-wall-is-emitted-as-a-spline` (LATHE) holds open.

**Done when** the test builds with an unread edge refused at rest, and so
does the same sweep turned about a generic axis.
