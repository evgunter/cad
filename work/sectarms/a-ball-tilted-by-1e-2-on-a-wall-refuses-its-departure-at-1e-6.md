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

## A round across a rod's end (2027-01-02, IMPORTGATE)

At ε 1e-6 the same reading refuses a rod of 10 mm radius, half of its end cut
3 mm lower, with a round of 6.2 mm lying across that end: their union, by a margin of
1.83e-6, and the rod less the round. Rounds of 5.8, 5.9, 6.0, 6.1 and 6.3 mm unite with
it and cut it there, and all twelve build at 1e-9 and at 1.37e-12. Which two faces it compares was not
read. Pinned in
`crates/sweep/tests/two_rounds_that_cross_square_are_cut_wherever_a_step_lands.rs`,
which drops the pin when this closes.

## Done when

The pose builds, or the row says what about it is truly in the band.
