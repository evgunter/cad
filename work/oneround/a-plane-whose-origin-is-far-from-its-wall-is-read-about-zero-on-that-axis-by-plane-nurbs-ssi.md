---
id: a-plane-whose-origin-is-far-from-its-wall-is-read-about-zero-on-that-axis-by-plane-nurbs-ssi
kind: issue
title: a plane whose origin is far from its wall is read about zero on that axis by plane_nurbs_ssi
status: open
opened: 2026-12-19
---


PR 9607 (U15, deviation 7). `Anchor::of_net`
(`crates/geom-brep/src/ssi/pose.rs:110`) chooses the anchor over the
wall's net and the partner's frame origin, so that the origin re-poses
exactly. Where the origin lies past half again of the wall's nearest
coordinate on an axis, that axis is read about zero (the world). This is
the common datum-plane case: a plane stored at the world's origin, or at
any point far from the wall, cutting a far wall. `plane_nurbs_ssi`
(`crates/geom-brep/src/ssi.rs:4415`, the anchor at `:4430`) then
reads the far wall in world coordinates on that axis.

`pair_section`'s spline × implicit arm already moves the plane's origin
to its foot nearest the wall before choosing the anchor
(`SplineImplicitPose::pivot`,
`crates/geom-brep/src/pair_section/spline_implicit.rs:469`), so its
anchor covers both. `plane_nurbs_ssi` has no such pivot.

The second review measured the class next to it: at ε 1.37e-12 a sphere
of radius 800 m and a cylinder of radius 600 m against a 1 m strip
(their origins far from the strip) refuse slowly at every pose.

**Schedule**: after PR 9607 merges, oneround: give `plane_nurbs_ssi` the
pivot (or move the plane's origin to its foot before `Anchor::of_net`),
with a row at a far wall and a plane stored at the origin.
