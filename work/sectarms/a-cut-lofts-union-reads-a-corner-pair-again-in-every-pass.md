---
id: a-cut-lofts-union-reads-a-corner-pair-again-in-every-pass
kind: issue
title: A cut loft's union spends most of its time reading the same corner sections again, and casting rays at spline walls
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What

A loft cut in three unites in 9 to 18 s in a release build at ε 1e-9, once walls
that stand apart are cleared before their section is read
(`a-loft-cut-in-three-takes-forty-five-seconds-to-unite`). A square barrel (half
widths 1, 1.2, 1 at z 0, 1, 2, cut at 0.6 and 1.3), its two ends first and then
the middle, takes 17 s of it:

- **6 s in 32 sections of two spline walls**, about 0.18 s each
  (`walk_pairs` in `crates/topo/src/boolean/ops.rs`, `spline_pair::section_read`).
  Each is of two walls that meet along a corner of the loft, one in each piece.
  The loft has four corners, so these are readings of four pairs of surfaces.
  Half are the judgements' and half the fold's.
- **11 s elsewhere, not timed by part.** Stack samples of the last step alone
  put more of it in rays cast at spline walls (`solid_contain::ray_crossings`,
  `spline_crossings`) than in anything else, from the join's shell witnesses,
  the finish and the census.

## What to try

- One reading of two surfaces for every pair of faces on them in one operation.
  The rows and corners that two faces share are handed to the reading
  (`spline_known`), so what is kept has to say which of them it was read with.
- Fewer rays: which points are asked more than once, and by whom.

Handing the fold what the judgements read is not the first of these: a step
merges faces and may move a wall to another description, so it needs a rule for
when a reading still holds.
