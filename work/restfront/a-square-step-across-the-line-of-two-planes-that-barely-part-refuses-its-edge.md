---
id: a-square-step-across-the-line-of-two-planes-that-barely-part-refuses-its-edge
kind: issue
title: A cut whose floor steps square across the line where two barely parting planes cross refuses, EdgeUndescribed on ContactContrary
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P2
cost: M
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner]
---

Found by the review of PR 11488 and run again by its lane, 2026-12-26. It refuses the same with that PR and without it, at eps 1e-6, 1e-9 and 1.37e-12, in three frames, with slabs 50 and 200 long.

**The body.** A slab from z = -1 to a top leaning 0.3 eps per unit of x, united with a wall to x = 3 and z = 1, less the wall's part over z = 0. The outline between them is (0.3, 0), (0.3, 0.4), (-0.3, 0.4), (-0.3, 1): a step square across x = 0, where the planes of the top and the floor cross.

**The refusal** is `EdgeUndescribed { failure: Intersection }`, on the certificate's `ContactContrary`.

**Not looked into.** The step's own edge runs along x from 0.3 to -0.3, so the top is over the floor at one end of it and under it at the other, by 0.09 eps. Whether that edge is the one refused, and whether the certificate reads there a change of side that the band does not show, is this row's first step.

**Beside it:** the review also reports a `SectorSide` refusal, of three edges that cross the planes' line twice. At a lean of 0.3 eps this lane met none. At 1.2 eps per unit the union of the slab and the wall refuses on `SectorSide`, with a margin of -1.2 eps, for every outline tried, a square step or not. That is the lean at a length of 1, and it is before any cut. It was not run on main.

## Mended

**On main since this was found**, most likely by PR 10868, whose certificate reads a line between two planes at any angle. Run again on 2027-01-02 on the merge of main into PR 11488, in three frames, with slabs of 50 and 200:

- the square step builds, with both its corners at eps 1e-6 and 1e-9. At 1.37e-12 it builds with them joined away, which is `a-corner-of-two-planes-closer-than-the-rounding-budget-is-still-joined-away`;
- at a lean of 1.2 eps the union builds too, for every outline tried. The cut after it then refuses on `VertexOnFace`, 3.6 eps off: the wall ends at x = 3, where the top is that far over the floor's plane, and that is in the band.

Pinned by `one_line_of_two_shallow_planes_is_one_edge::corners_on_either_side_of_the_planes_own_line_stay` (topo).
