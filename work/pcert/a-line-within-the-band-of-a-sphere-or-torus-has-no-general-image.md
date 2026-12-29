---
id: a-line-within-the-band-of-a-sphere-or-torus-has-no-general-image
kind: issue
title: A line within the band of a sphere or a torus has no general image on its chart
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## What

Disclosed at `crates/geom-brep/README.md:236`. A line lies on neither
surface, but within the band of one it is an admissible carrier over a
short span. The projected image is not written for that pair, and it
refuses `NoGeneralLane` (`crates/geom-brep/src/pcurve_cache.rs:2798`)
with the gap `Unwritten`. Curves on a spindle torus are
`a-spindle-chart-has-no-pcurve-lane`.

## Done when

The pair takes the general lane as the other analytic pairs do.

## 2026-12-29 — a slit needs it (SPLICE)

A block's edge that is a chord of a sphere's face, short enough to stay in the
band, lies in that face (`crates/geom-brep/README.md`, C5). Cut from the solid
along it, the Boolean parts the edge, each copy needs an image on the sphere, and
the operation refuses `ResultInvalid`, `Pcurve` … `NoGeneralLane { Sphere, Line }`.
So on a torus. `∪`, `∩` and the other difference build. Main refused all four on
the poses measured.
