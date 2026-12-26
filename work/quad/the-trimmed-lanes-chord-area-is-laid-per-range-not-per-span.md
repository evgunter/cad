---
id: the-trimmed-lanes-chord-area-is-laid-per-range-not-per-span
kind: issue
title: the trimmed lane's chord-area pass is laid per chord range from the chart's lowest v, so a tiled chart is not read on the whole chart's cells
status: open
opened: 2026-10-30
priority: P3
cost: M
---


(QUAD per-span lane, PR 6092.)

## What

`chord_polygon_area` (`crates/geom-brep/src/props/quad/trimmed.rs`)
integrates the area under each sub-chord as a column from the region's
own lowest `v` up to the chord. The column's base and its grid
(`chord_area_cuts`, `CHORD_AREA_CELLS`) belong to the whole region and the
chord's range, not to the knot spans that the cells lie in. So a trimmed
chart that is split into per-span tiles reads other cells than the whole
does, since a tile's columns start at its own lowest `v`.

The cost half of this row is done: the pass answers the cells that it read
and the lane charges them to the call (`w_trimmed_area`,
`Run::charge_entry`).

## What was tried

Making the pass per span through `knot_aligned_cuts` took about 576² cells
under a chord of a 9 × 9 chart against about 64 × 73, and
`q16_the_composite_arm_holds_an_independent_reference_across_knots` went
from 30.6 s to 69.7 s, so PR 6092 put the per-range grid back.

## Owed

A per-span-consistent rule: the column's base taken per `v` span (each
span's own Green primitive), and the cells per span. That is a change to
the Green decomposition, not a constant.

(2026-12-24) Banded P3: `[tolerance.measure]` asks that a reading not
depend on how a surface is cut, but the area is a lever and a gauge here,
so what moves is its width.

## Since `quad/area-refines` (2026-12-26)

The columns from the region's lowest `v` are gone. The area is read over
blocks that each lie in one knot-span cell (`crates/geom-brep/src/props/quad/area_blocks.rs`), so a tile's blocks lie where
the whole chart's do. What is left is the first reading's cells: a trimmed
chart's spans share 64 cells each way between them (`AreaSource::read`), so a
tile of one span starts with more cells to the span than the whole chart does,
and starts narrower. Refinement goes on from either alike.
