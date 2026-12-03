---
id: a-sphere-face-beside-an-off-axis-circle-is-read-by-the-pose-or-the-row-never-both
kind: issue
title: A sphere face beside an off-axis circle is read in its pose or by its stored row, never both, though each certifies cell pairs the other splits
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image]
---


## Finding

From `embedchart/sphere-split-cost`. `present` (`crates/topo/src/injective.rs`) hands `departure` one presentation of a sphere face per cell. Beside an off-axis circle that is either the stored chart's, the circle read by its projected row's enclosures alone (`Form::Row`, no value along it, so the other face's carrier signs no piece it bounds), or a pose's (`present_posed`, the circle a parallel, a `Trig` along which a carrier is read, but a side that carries no parameters, so the graph separator reads it only where it lies on its edges, `Along::under_graph`). Since `embedchart/sphere-split-cost` the pose's reading wins wherever a pose reads the cell (`by_enclosure`).

Neither dominates. `sweep`'s `self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk`, dev profile at opt-level 1, splits per body:

| body | stored row only (main at `e3568f1f`) | pose where one reads (the fix) |
|---|---|---|
| head x 0.1 | 247 | 123 |
| head (0.2, 0.15) | 163 | 205 |
| small head x 0.3 | 269 | 158 |
| three balls | 351 | 298 |
| side by side | 173 | 223 |
| the triangle | 255 | 255 |
| the lens | 95 | 95 |

On two bodies the stored row certifies cells the pose splits. Both presentations are the face's part of the cell, each by its own argument, so `departure` may part a pair under either, or under the stored one for one face and the pose for the other.

## What a fix needs

`departure` asked with both presentations of a face where both read (the posed first, the stored where the posed does not part the pair), with the piece-pair rule unchanged. The cost: a second presentation and a second pass of the separators in cells that split under the first. Every arm `departure` takes after presenting would be read twice; the one-shared-vertex arm re-presents on the stored chart already and is not affected. Measure by the row above: each body at or under the smaller of its two columns.
