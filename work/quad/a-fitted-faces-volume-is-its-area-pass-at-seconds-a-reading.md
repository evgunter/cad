---
id: a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading
kind: issue
title: A fitted offset's volume still takes seconds, most of it the area pass's midpoints, which the high-order rule could read
status: open
opened: 2026-12-24
priority: P2
cost: E
---


(CANAL implementer, `canal/fitted-volume`.)

## What

The rectangle lanes read a spline face at a fixed grid a knot-span
rectangle, so a face costs its spans. A fit has hundreds. What is left of
its volume, now that no reading pays for the whole net, is that grid, and
mostly the area's: `area_midpoint_taylor`
(`crates/geom-brep/src/props/quad/area.rs`) at `AREA_CELLS_PER_SPAN` = 32
each way.

## Measured

Release, a 4-core cloud container, one run each.

- **An offset's fit**, bicubic, 75 × 7 control points, 288 span
  rectangles: 3.0 s a reading. The area pass is 82% of it, and 66% is
  `Certification::between`, the de Boor step at the area's midpoints. The
  exact flux rule is 15%.
- **A blend's chamfer**, cubic along and linear across: 0.05 to 0.06 s
  at ε 1e-6, and 0.28 to 0.37 s at 1e-9 (131 and 197 points along).

A blend's fillet is rational, and is read by the high-order rule
(`props/quad/ellipse.rs`): 1,162 readings at 257 × 3 points, in about a
twenty-fifth of the time that the grid took.

## Owed

The high-order rule reads a rational cell's area no wider than the grid's,
at a few readings of 81 nodes for the grid's 1,024 midpoints. A polynomial
patch is one whose weight is one, so the rule serves it as it stands where
both degrees are at most four. What is owed is to read this lane's area by
it, cell by cell, and the grid where it declines. The flux keeps its exact
rule. A fit with fewer knots costs less by as much
(`work/encl/an-offset-fit-keeps-every-knot-it-refined-to.md`).

## Since `quad/area-refines` (2026-12-26)

The grid of a first reading is what it was, so this stands. Two things to
build on: a cell's pad is half what it was (`cell_mean_reach`), so 16 cells a
span would read about as wide as 32 did; and the first reading need not be
narrow any more, since a question that waits on the area refines it
(`props/quad/area_blocks.rs`). A coarser first reading is then the cheap way
out, at the price of a wider `area_pad` beside a volume that did not need it.
