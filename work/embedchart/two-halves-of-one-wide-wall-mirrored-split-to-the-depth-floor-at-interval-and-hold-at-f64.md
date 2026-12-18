---
id: two-halves-of-one-wide-wall-mirrored-split-to-the-depth-floor-at-interval-and-hold-at-f64
kind: issue
title: Two halves of one radius-13.7 cylinder wall, sharing two rulings, mirrored across a generic plane, hold in 12 cells at f64 and split to depth 40 at Interval (cause not isolated)
status: closed
opened: 2026-12-03
priority: P2
cost: M
closed: 2026-12-17
branch: embedchart/p2-triage
pr: 9544
---


## Finding

Found by the review of PR 8044 (`embedchart/unparted-vertex`, reviewer
B's pose probe on `origin/embedchart/unparted-vertex-review-B`
`67f9d26bec`), placed by its fix pass on main `4bb86614b` + the unit,
dev profile at opt-level 1.

The body: `rod_on_a_half_rod_at(13.7, 0.9, 0.3, (0.1, 0.9))` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs` (a full rod
of radius 13.7 over `z ∈ [0.1, 0.9]` united with a half rod of the same
radius to `z = 0.3`), as built, then `mirrored_across` the plane through
`[0.3, 0.7, -0.2]` with normal `[-0.4, 1.3, 0.55]`; `injective` at
`BUDGET`.

- Whole body: `f64` `Holds` (509 discharged, 481 splits, 0 abandoned);
  `Interval` `Refused(Budget { Depth { max_cell_depth: 40 } })` (868
  discharged, 864 splits, 23 abandoned).
- Every pair of the seven faces alone, at both scalars: all agree but
  one. **The site is the pair `3v1 × 4v1`**: two cylinder faces on one
  carrier (radius 13.7, the mirrored frame), sharing the two line edges
  `4v1` and `9v1` (rulings) and no other cell, each bounded by three
  circle arcs besides. `f64`: `Holds`, 12 cells, 9 splits, 4
  certified. `Interval`: `Budget { Depth 40, a: 3v1, b: 4v1 }`, 332
  discharged, 353 splits, 37 certified, 23 abandoned.

## What it is not

- **Not PR 8044.** With that PR's reading of a circle's side through a
  vertex switched off (the measurement switch `TMP_UV_OFF`), the pair
  reads the same `Budget { Depth 40 }` at `Interval` and `Holds` at
  `f64`. Before the PR the whole body refused at both scalars on a
  vertex pair (`Uncertified { Departure }` at the rod's rim), which
  masked this pair; the PR certifies those and the whole body then
  reaches this pair's budget.
- Not the vertex-alone pairs: the three cylinder pairs at a vertex alone
  hold alike at both scalars in this pose.

## Unprobed, and the first thing to test

Which cell splits to depth 40: trace the pair with the departure trace
(`TMP_TRACE`, `origin/embedchart/remeasure-main-b`) and read each face's
presentation and the separator offered there. Two faces on one carrier
across a ruling are a shared edge whose plane through the ruling
(`planes_through`) has both faces tangent to it; at `Interval` the
bisector of two near-opposite headings off a wide (`r = 13.7`) wall in
a mirrored frame is the first suspect, as in the block's case of
`a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64.md`.
Whether other radii or poses reach it: reviewer B's probe saw it only
mirrored, at this radius.

## Valid or in band

Valid: the mirror image of a valid solid that holds as built, turned
and moved, at both scalars.

## Closed by `embedchart/p2-triage` (2026-12-17)

Re-measured on main `bf4bee2c0d` with the probe
`p2triage_probe_wide_wall_mirrored` on `embedchart/p2-triage-measure`
`dbc79f6977`. The probe builds `rod_on_a_half_rod_at(13.7, 0.9, 0.3, (0.1, 0.9))`,
mirrors it across the row's plane, and asks `injective` at `BUDGET`, dev
opt-level 1. The whole body `Holds` at both scalars, with 76 splits and
0 abandoned at each. The row had `f64` 481 splits, and `Interval`
`Budget { Depth 40 }` with 864 splits. Every pair of its faces,
`3v1` × `4v1` among them, `Holds` at both scalars. What moved it was not
bisected.
