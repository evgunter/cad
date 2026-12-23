---
id: a-spline-edge-on-a-cone-hundreds-of-metres-wide-is-read-by-fewer-stations-across-the-sphere-about-its-apex
kind: issue
title: A spline edge on a cone hundreds of metres wide is read from fewer stations across the sphere about its apex than across the leg's plane
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Filed by EMBED's `embed/leg-by-the-cones-parallel` lane.

A cone's parallel leg reads an edge across the sphere about the cone's apex
(`SurfaceCurve::square`,
`crates/geom-brep/src/curve_pair/on_surface.rs`), where it read it across
the leg's plane before. Beside a spline whose points stand 200 to 900 m
from the apex, on a cone whose nearer parallels are 200 m in radius, fewer
stations of `RuledFaceRegion::contains` read a side: `f64`, band
(0.5e-9, 1e-9), the face moved ±0.9e-9, the same stations before and after.

| half-angle | read before | read now | stations |
|---|---|---|---|
| 45° | 17 | 10 | 232 |
| 70° | 19 | 5 | 240 |
| 80° | 4 | 0 | 240 |

None reads a wrong side, before or after. At 20 m no station is lost, and
beside a circle or an ellipse none is at either size. Most were unread
before too: the ring composite refuses a crossing whose lever passes the
session box of 1e3 m (`lever_length`,
`crates/geom-brep/src/curve_face/composite/walk.rs`).

**Not tried**: the cone of the face's normals along the leg, which a
torus's parallel reads across by an equator and which holds no radius in
the lever.

A cone face with a spline edge has a region only since
`embedgate/cone-spline-region`. Before it no body asks this.
