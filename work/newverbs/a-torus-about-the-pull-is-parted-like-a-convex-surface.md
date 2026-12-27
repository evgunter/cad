---
id: a-torus-about-the-pull-is-parted-like-a-convex-surface
kind: unit
title: A torus about the pull is parted like a convex surface, so a round part rounded at both ends is decided along its axis
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
parent: a-body-releases-by-the-outline-of-its-shadows
---

`topo::releases_along` (`crates/topo/src/release.rs`) parted planes and one
side of a cylinder, a cone or a sphere, and counted a torus only where it
leans within ε. So a knob, a washer or a handle with a fillet at each end
was left undecided along its own axis.

A line enters a torus once wherever the axis is within about 17° of the
pull and the hole is not nearly closed. The argument and the two limits are
in the module doc ("A torus about the pull"), with how far from a line each
part of the tube is. The rows are `rings` and `torus_slivers` in
`crates/sweep/tests/a_body_releases_along_a_pull.rs`, and drawn parts with
round sides beside them.
