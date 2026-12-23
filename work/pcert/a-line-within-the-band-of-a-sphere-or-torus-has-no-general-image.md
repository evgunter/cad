---
id: a-line-within-the-band-of-a-sphere-or-torus-has-no-general-image
kind: issue
title: A line within the band of a sphere or a torus has no general image on its chart
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

Disclosed at `crates/geom-brep/README.md:236`. A line lies on neither
surface, but within the band of one it is an admissible carrier over a
short span. The projected image is not written for that pair, and it
refuses `NoGeneralLane` (`crates/geom-brep/src/pcurve_cache.rs:2798`)
with the gap `Unwritten`. Curves on a spindle torus are
`a-spindle-chart-has-no-pcurve-lane`.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The pair takes the general lane as the other analytic pairs do.
