---
id: a-level-cut-of-an-egg-low-on-its-wall-refuses-its-rings-description
kind: issue
title: A level cut of an egg whose seam edge is off the chart's seam refuses DescriptionUncertified at one height
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open]
---

Measured on `splinewall/pole-turn` with `splinewall/dual-pole` and
`splinewall/seam-ring` (`171d5690e74`) merged, `f64`, ε 1e-9. The egg is
`topo::test_support::PoledWall::every_chart(false)[0]`, `whole(0.3125)`: 1 m
tall, one closed wall, its one edge a meridian 0.3125 of a turn off the chart's
seam. Split by the plane z = 0.3 it refuses

`Join(Euler(DescriptionUncertified { check: PlaneNurbsHull, cause: Indeterminate }))`

the margin's bracket being 0 to 1.08e-7 against the band. Split at z = 0.5 and
at 0.8, and with the edge on the seam at z = 0.3, 0.5 and 0.8, the cut gets
past this, to the refusal of
`a-piece-of-a-pinned-wall-clear-of-its-collapsed-side-refuses-the-singularity-unread`.

Not traced. Likely the section's fit is held to the wall by a hull that is too
wide on that piece, and not that the fit is off. Not tried on `seam-ring`'s
later heads.

P1: `the-egg-and-the-elliptic-prism-meet-the-bar` cuts an egg by a level plane.
