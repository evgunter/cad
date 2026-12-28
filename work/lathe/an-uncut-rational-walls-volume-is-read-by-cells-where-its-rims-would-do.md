---
id: an-uncut-rational-walls-volume-is-read-by-cells-where-its-rims-would-do
kind: issue
title: An uncut rational wall's volume is read cell by cell over the whole wall, where its rims alone would give it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Seen by LATHE's spline-repeats lane (2026-12-25), measuring
`a-trimmed-spline-walls-straight-rim-is-integrated-by-a-second-order-rule`.

## Measured

CPU, medians of three, one full circle lofted through three sections,
release, main `0db62fc2e7`:

| Step | ms |
|---|---|
| Construct and finish | 352 |
| The tiers | 336 |
| The measure | 1099 |

So the measure is 61 % of what a user waits for on an uncut loft, some 275 ms
a wall. On `lathe/loft-exact-wall`, one wall, the uncut ring is measured in
960 to 1310 ms, and the same ring with a notch in its rim in 276 with the rims
read along themselves. The whole wall costs four times the cut one.

## What

A wall whose trim is its whole rectangle goes to the rectangle lane
(`crates/geom-brep/src/props/quad/rational.rs`), which bounds the flux over
cells in `u` and `v`. By Green's theorem the flux is the integral along the
rims alone, and where the weights stand still along `v` each rim is read once,
to about its rounding, by `OuterRule::along` and `props/quad/series.rs`.

## Owed

One rule for a rim in both lanes and not two. Not measured: how much of the
rectangle lane's time is the flux and how much the area, which this leaves as
it is.
