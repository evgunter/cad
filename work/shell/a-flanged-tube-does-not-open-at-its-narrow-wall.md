---
id: a-flanged-tube-does-not-open-at-its-narrow-wall
kind: issue
title: A flanged tube, and a bobbin, do not open at their narrow wall
status: open
opened: 2026-12-29
priority: P1
cost: M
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

*The row* is `a_flanged_tubes_narrow_wall_does_not_open`
(`crates/sweep/tests/shell_openings_beside_risen_walls.rs`): it holds both bodies
to this refusal, and is to be turned when they open.
