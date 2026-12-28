---
id: a-face-whose-side-lies-on-a-whole-walls-seam-refuses-as-touching
kind: issue
title: A face whose own side lies on the seam of a wall a whole period wide is read against the wall's seam sides, and the pair refuses as touching
status: open
opened: 2026-12-27
priority: P1
cost: M
---


Found while closing `two-faces-that-each-wrap-a-whole-period-share-their-seam-edges-and-refuse-as-touching`, on its branch `charttail/a-full-wall-is-a-band`.

## What it reaches

`as_bands` in `crates/topo/src/chart_region.rs` reads a pair as bands only where **both** faces are a whole period wide in a channel that closes. A wall a whole period wide (a ring's tube, a rod's wall) against a face that is not, whose own side lies on the wall's seam line (a pad whose side plane runs through the axis at the seam's angle), still goes to the general walk. There the pad's side is collinear with the wall's seam side on one copy, and touches the other seam side from outside on the copy a period over, so the pair refuses `TouchingBoundary`, though the wall's seam sides are no boundary on the surface and the two share an area.

Pinned at chart level in `two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis` (topo, `chart_region::inf_arms`): on a cylinder of radius 2, the wall `[0, τ] × [0.2, 0.6]` against `[0, 1] × [0.3, 0.5]` refuses `TouchingBoundary`. Not run at body level: the 432-pose rows in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs` choose their seams off every side of a cut or a pad (`seams`), so a pad from the seam's own angle (`wedge(turn, …)` on `donut_at(turn, …)`) is the pose to try.

It is a refusal, never a wrong answer. P1 as verb breadth past the everyday shapes, as the ring in its groove was: a quadrant pad on a part whose seam is at its default angle is that pose.

## What could read it

- The wall read as the band it is against any other face: in the chart, the slab between its sides across the channel, which against one copy of the other face is the wall's rectangle widened along the channel past that copy's hull. The region walk then never meets the wall's seam sides. Rings are read by their areas, wherever drawn, so widening the outer moves nothing else. This is a reading of its own beside `band_overlap`, which needs both faces to be bands.
- The topology: an edge both of whose uses are the face is a seam (`cell_region.rs`, `region.rs`, `torus_region.rs` read it so), and the walk could leave such an edge out of the face's outline. The chart polygon then no longer closes, so this is the larger change.


The same class holds for a wall short of a period by a real gap (1e-4 m) drawn from the same seam as a whole wall and overlapping it across: it refuses `TouchingBoundary` too (found by the review of PR 11831).
