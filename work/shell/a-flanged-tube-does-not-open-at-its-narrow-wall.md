---
id: a-flanged-tube-does-not-open-at-its-narrow-wall
kind: issue
title: A flanged tube, and a bobbin, do not open at their narrow wall
status: closed
opened: 2026-12-29
priority: P1
cost: M
closed: 2026-12-30
---

A tube with a flange, the outline (4,0) (20,0) (20,10) (10,10) (10,40) (4,40)
turned all the way round, does not open at its narrow wall, of radius 10, at 1
or 2 mm. Nor does a bobbin, with a flange at each end. A bushing with a flange
is an ordinary part. Both say "the cavity counterpart's corners do not project
onto the designated chart's seam strictly between its two boundaries, so the rim
is not two bands of the designated face. There is no way through yet".

A flange stands up beside the wall and keeps its thickness, so the hollow runs
on under it past the wall's edge, as it does under the leg of an L
(`an-opening-beside-a-re-entrant-edge-refuses`). Half of the same shaft opens.
The whole one has a wall that goes all the way round between two boundaries, and
such a wall is not read as two regions (`crates/topo/src/shell/outline.rs`) but
cut by `band_between_boundaries` (`crates/topo/src/shell.rs`), which makes a band
of the wall at each boundary and so needs the hollow's two outlines inside it.

*What it takes.* At each boundary by itself, either the band that is cut now, or
past the boundary the flange's end, facing the other way: an outer boundary of
its region and a hole of the other, on a chart that wraps. The seams of the two
regions end on different corners there, which is what the surgery reads.

*Done.* Each band is cut from the seam of the region that it lies in
(`band_between_boundaries`). Round a pole, as a dome on a wider disc, the band is
a stretch of the larger region, whose side then survives (`runs_on_from_a_pole`).
The rows are in
`crates/sweep/tests/shell_openings_beside_risen_walls.rs`. A wall of two half
faces is `a-wall-of-two-half-faces-does-not-open-beside-a-flange`.
