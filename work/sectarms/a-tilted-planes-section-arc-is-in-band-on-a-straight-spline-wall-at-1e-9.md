---
id: a-tilted-planes-section-arc-is-in-band-on-a-straight-spline-wall-at-1e-9
kind: issue
title: A half space tilted 0.3 rad about y through a straight closed spline wall refuses in band at 1e-9: SectionLimbRead::HullSupChart
status: closed
opened: 2026-12-26
priority: P2
closed: 2026-12-30
---


Found by the drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`.

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.0, 0.5) or (0.05, 0.95), tol)`. All runs are on main at `9c4e2be5cbd`, `topo::subtract(solid, partner)`.
The partner is the half space through (0.02, 0.03, 0.5) with normal
`(sin 0.3, 0, cos 0.3)`. At ε 1e-9 both refuse

`Join(BooleanJoin(Euler(DescriptionUncertified { error: Escalated { check:
PlaneNurbsHull, … } })))`, predicate `SectionLimbRead::HullSupChart`, the
margin's enclosure [0, 1.0024e-9]: a fit that is good to ε but for its last
0.2%. A rounded square wall cut at (0, 0.5) does the same. At 1e-6 and at
1.37e-12 the pose refuses `UnpairedLooseEnds` instead, the ring read open.

With `splinewall/seam-ring` at `d1bacae0dc7` and PR 10966 merged in, the
(0.05, 0.95) wall builds at 1e-9 with the right volume, since a ring is fitted
again there. So it may close with that branch.

Done when the pose is run on main after the ring lands, and builds.

## Closed 2026-12-30

On main with PR 12285 the pose builds with the right volume at 1e-9 on the
straight, the bulged and the square wall, parted at (0, 0.5) and at
(0.05, 0.95), and at 1.37e-12 wherever the wall can be made.
