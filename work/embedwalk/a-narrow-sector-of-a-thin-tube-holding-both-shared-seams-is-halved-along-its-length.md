---
id: a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length
kind: issue
title: A narrow sector of a thin tube refuses Budget(Pairs) - its cells hold both shared seams as opposite sides and are halved along its length; a 20-degree sector of a 1e-4 rod refuses at 65,527 splits
status: open
opened: 2026-12-07
priority: P1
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
and at `1e-6`. The `1e-6` sector does not build as a circle profile:
it refuses `ArcDiameterClearance`.

**A valid body refused.** The #8722 review (Fable) built the 20° sector
by `prism_at`. At `r = 1e-4` and `r = 1e-5` it refuses
`Budget(Pairs { max_cell_pairs: 65536 })`, receipt 27,248 discharged /
65,527 splits. The 100° and 170° sectors fall in the same class, with
their seams less than the turn floor apart across, or not a half turn
apart:
- seams 170°/190° apart at `1e-3` cost 11,958 splits;
- seams 100°/260° apart at `1e-6` refuse `Budget(Pairs)`.

The cost grows like length over radius, which was the half tube's
signature before #8722.

**Cause (read, not traced for this body).** A cell of the 20° face holds
both seams as opposite sides of its chart rectangle. `injective`'s
`zero_of` presents one zero side or two adjacent ones, and answers
`Err(Unpresented::Local)` for two opposite ones. That was demonstrated
for the half torus by `[trace2]` on the same branch: 5,410 two-edge
pairs, both faces `Err(Local)`. The turn floor in
`clearance.rs`'s `split_axis` (`TURN_FLOOR`, 0.9 of a quarter turn) cuts
such a cell between its seams only where that axis alone turns that
much or more. 20° does
not reach that, so `Axes::Metric` halves the cell along its length until
it is about as long as the sector is wide.

**Where a fix would go.** The arm knows which axis a smaller cell needs:
the axis between the two opposite shared clips. `Outcome::Split` could
carry that axis beside `refine`, as `Unpresented::Local` could, and
`split_by` would honour it before metres. That changes the arm's
protocol in `injective.rs` (EMBED's ground, by announced seam). Pin it
with the 20° rod at `1e-3`, and at a radius that would otherwise run
out the budget.

## Taken over from the thin-torus row

2026-12-07: the 170°/190° and 100°/260° seam receipts were also listed
on
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`,
closed by PR 8769 for the turned pose. That PR's fixes (a revolved
cell's support read in its carrier's frame; a plane through two seams
alike to the band) do not reach this cause, a cell holding two shared
sides opposite each other that `zero_of` does not present, so the
uneven seams are this row's alone.
