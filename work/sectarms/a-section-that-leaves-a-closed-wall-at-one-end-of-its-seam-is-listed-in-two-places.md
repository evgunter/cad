---
id: a-section-that-leaves-a-closed-wall-at-one-end-of-its-seam-is-listed-in-two-places
kind: issue
title: A section that touches a closed wall's seam at one end is a corner region on one side of the chart and a branch on the other
status: open
opened: 2026-12-26
priority: P2
---

Found by the review of PR 11613.

A closed wall's seam has two chart sides, so each of its two end points is
two chart corners. A partner that meets the seam at one end only gives a
`Corner` region at one of them and a marched branch out of the other: one
point of the wall listed in two places. `on_the_wall`
(`crates/geom-brep/src/pair_section/spline_implicit.rs`) folds a `Side`
region at a seam and passes a `Corner` region as it is, and the carry refuses
`Unminted(WallRegion)`.

Repro: a tube along `z` closed in `u`, its seam the line through (1, 0),
against a plane through (1, 0, 0) that leans off the seam by 30 ε or more
over the wall's height. The listing is a branch `[u1, v1]`, a branch
`[v0, v1]` and a corner at `[u0, v0]`.

## Done when

A corner region at a seam's end is read with the arc that leaves the same
point of the wall, and the section carries.
