---
id: a-ball-tilted-by-1e-2-on-a-wall-refuses-its-departure-at-1e-6
kind: issue
title: at 1e-6 a ball on a post's wall with its pole tilted by 1e-2 refuses every op at SectorPairRead::FaceDeparture
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689, 2026-12-24). A post
of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred on its
wall at `(1, 0, 0)`, its pole tilted from the ruling toward the wall's
normal; all three operations, both orders.

At ε 1e-6 a tilt of 1e-2 refuses all six, `Escalated` over
`Coincidence(SectorSide)`, `topo::SectorPairRead::FaceDeparture`, margin
`2.0e-6`. Tilts of 1e-3 and less, past 50 ε, build, and at 1e-9 a tilt of
1e-5 builds. Whether other tilts near 1e-2 refuse, and which two faces
the reading compares, are not measured.

## Done when

The pose builds, or the row says what about it is truly in the band.
