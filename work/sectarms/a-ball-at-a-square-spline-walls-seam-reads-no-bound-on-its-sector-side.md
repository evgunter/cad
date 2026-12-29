---
id: a-ball-at-a-square-spline-walls-seam-reads-no-bound-on-its-sector-side
kind: issue
title: A ball at the seam of a rounded square spline wall escalates PierceCurvature at 1e-6, with no upper bound
status: open
opened: 2026-12-26
priority: P2
---

Found by the drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`, on main at `9c4e2be5cbd`.

The wall is a rounded square closed in `u`, its seam on the +x side, held as
two faces parted at `u` 0.05 and 0.95; the ball, of radius 0.3, stands 0.05
inside the wall on that side, at y = 0.03, z = 0.52. `subtract` at ε 1e-6:
`Escalated { decision: PierceCurvature }`, `BoundSideRead::SectorSideCurved`,
the margin's enclosure [9.99386e-6, ∞) against a band that ends at 1e-5.

At 1e-9 the same pose gets past it and stops at `PadsMeet`, the arcs that
share an end at the seam, as the barrel's do at every ε. The wall's net was a
probe's and is in no fixture. Not traced.

Done when the enclosure's end is bounded, or the pose is shown to build once
the arcs are one.
