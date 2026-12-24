---
id: a-part-readings-cells-are-halved-on-the-longer-parameter-radians-against-metres
kind: issue
title: A part's reading halves a cell on its longer parameter range, so radians are compared with metres and the cuts go to the wrong side
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
pr: 10220
branch: embed/rest-ask-wired
---


## Finding

`topo::clearance::part_distance::read_to_face` halves a cell on whichever of
its two parameter ranges is the longer number. On a cylinder that compares
radians with metres, so on a small one the cell is cut across its turn long
after it is longer along its axis, and those cuts gain nothing.

Measured on an arc lying on a quarter cylinder whose region decides nothing
(`rows::beside_a_quarter_wall`, `f64`, opt-level 1), the same shape at two
sizes:

| radius and height | cuts | ends |
|---|---:|---|
| 1 | 1,033 | stalled at the band, 0.09 s |
| 1e-3 | 4,096 | its budget, 0.5 s |

On the small one the least low moves from -1.46e-4 to -1.32e-4 over the last
4,000 cuts, on a cylinder of radius 1e-3: cells 8e-4 rad wide are still their
full 1e-3 long.

A reading's cuts should not depend on the unit of length. The two sides'
lengths in metres are at hand, as the chart's partials over the cell times its
ranges.

**What it may be behind, not measured:** the tour's coils, whose longest
reading takes 3,392 cuts (`a-longer-coil-may-run-a-parts-reading-out-of-its-cuts`).

**Why it is not in PR 9959:** it changes the order of cuts in every reading of
a part, so it needs its own run of the readings' costs.
`rows::an_arc_on_a_wall_is_read_at_the_band_or_at_its_budget` pins the small
cylinder's budget, and goes red when this is fixed.

## Fixed (2026-12-23, `embed/rest-ask-wired`)

Every walk of a face's cells in `part_distance.rs` has one cut, `cell_halves`,
across the side longer in space (`longer_side`). It was not only a cost: with
an edge's rest asked, a valid 10 mm countersunk disc was refused in 6 of 8
poses. The row is now `rows::an_arc_on_a_wall_is_read_at_the_band_at_any_size`.
