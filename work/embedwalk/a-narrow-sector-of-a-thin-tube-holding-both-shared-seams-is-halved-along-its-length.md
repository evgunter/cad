---
id: a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length
kind: issue
title: A cell of a narrow sector holding both its shared seams as opposite sides is halved along its length: a 20-degree sector of a 1e-3 rod costs 24,488 pairs
status: open
opened: 2026-12-07
priority: P2
---


## Finding

Measured 2026-12-07 on the hosted probe of the thin-torus fix
(`embedwalk/thin-torus-probe`, run 47856094390). The probe asked
`topo::clearance::embedded` of an extruded rod, length 1, whose circle
profile is two arcs split unevenly: a 20° sector and its 340°
complement, as two cylinder faces sharing both seam lines.

| radius | discharged | splits | certified |
|---|---|---|---|
| `1e-1` | 250 | 241 | 96 |
| `1e-3` | 24,488 | 24,479 | 7,168 |

The rod split evenly into two half cylinders costs 16 pairs at `1e-3`
and at `1e-6`. The `1e-6` sector does not build: the profile refuses
`ArcDiameterClearance`. So whether some radius between the two runs out
the 65,536-pair budget was not measured. The cost grows like length
over radius, which is the half tube's signature before the fix.

**Cause (read, not traced for this body).** A cell of the 20° face holds
both seams as opposite sides of its chart rectangle. `injective`'s
`zero_of` presents one zero side or two adjacent ones, and answers
`Err(Unpresented::Local)` for two opposite ones. That was demonstrated
for the half torus by `[trace2]` on the same branch: 5,410 two-edge
pairs, both faces `Err(Local)`. The quarter-turn floor in
`clearance.rs`'s `split_axis` (`QUARTER_TURN`) cuts such a cell between
its seams only where that axis turns a quarter turn or more. 20° does
not reach that, so `Axes::Metric` halves the cell along its length until
it is about as long as the sector is wide.

**Where a fix would go.** The arm knows which axis a smaller cell needs:
the axis between the two opposite shared clips. `Outcome::Split` could
carry that axis beside `refine`, as `Unpresented::Local` could, and
`split_by` would honour it before metres. That changes the arm's
protocol in `injective.rs` (EMBED's ground, by announced seam). Pin it
with the 20° rod at `1e-3`, and at a radius that would otherwise run
out the budget.
