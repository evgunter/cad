---
id: the-area-pass-at-32-cells-a-span-halves-a-one-span-faces-resolution
kind: issue
title: the area pass at 32 cells a knot span halves a one-span face's area resolution
status: open
opened: 2026-10-30
priority: P3
cost: M
---


(QUAD per-span lane, `quad/per-span-round-zero`.)

## What

The rectangle lanes' area pass (`area_midpoint_taylor`, `crates/geom-brep/src/props/quad/area.rs`) is an O(h) rule at a fixed cell count, built once per face. It was 64 cells per axis over the whole rectangle; it is now `AREA_CELLS_PER_SPAN = 32` per knot span. A many-span patch gets far more area cells than it did (the 9 × 9-span conic torus's area pad went from 29.1 m² to 7.3 m²), and a one-span face gets half, read over hull blocks a quarter of a span wide where they were an eighth. The one-span area brackets are 2–4.6× wider than main's (PR 6092's review): `m6_loft_body`'s polynomial walls 0.1896 → 0.3425 m² (1.8×), a rational wall 3.3×, the extreme-weight hypar 4.6×, which now sits at about 31% of the A2 tripwire against 7% on main.

## Why 32 and not 64

At 64 cells a span the whole torus pays 81 × 4096 area cells a wall per entry, about 5.6 s, and its at-rest gate (`gate3`) about 6 s against main's 1.86 s. At 32 (with 4 hull blocks a span) the gate is 2.35 s.

## Owed

A higher-order area rule (the flux's Taylor remainder has one; the area's Lipschitz pad is first order because `|S_u×S_v|` kinks where the cross product vanishes), or a cheaper area cell (`Ladder::cross_num_at` collapses six grids' three channels each; the weight net needs one), would buy the one-span resolution back without the cost.

## The hull blocks, the same trade

`HULL_BLOCKS_PER_SPAN = 4` (`cells.rs`): a one-span face had 8 blocks a direction and has 4, so its Taylor-remainder hulls and its area pads are read over wider blocks. At the work wall (a one-span face's round 7) the composite arm's one-span carriers are about 2× wider than they were: the R = 2 m quarter torus 4.687e-8 → 9.301e-8 m, the unit sphere octant 2.920e-8 → 5.794e-8 m (`review_r1_rational_probes`' pins, ε = 1e-12). Both still certify the 1.024e-6 m default target, by 11× and 18×. At 2 blocks a span the whole 9 × 9 torus's at-rest gate cost 1.7 s against 2.6 s at 4 under the per-span-cell wall this PR first carried (2.35 s at 4 under the per-face wall; main: 1.86 s), but the one-span carriers are 3.5× wider, and the extreme-weight hypar's area width (38 against a 6 m perimeter) trips the A2 tripwire at ε = 1e-6, a release panic; at 8, about 5 s.

(2026-12-24) Banded P3: a wider area bracket on one-span faces, sound, with the flux unmoved.

## The rational half is met (CANAL, `canal/band-measure`, 2026-12-24)

A rational cell of degree at most four is read by the high-order rule of
`props/quad/ellipse.rs`, whose area is no wider than the grid's and
usually ten times narrower or more. It is of second order without a kink,
since it takes the root out: `|M| = (|M|²/σ + σ)/2 − (|M| − σ)²/(2σ)`.
What is left of this row is the polynomial lane, and the cells that the
rule declines.

## The polynomial half, and the cells that the rule declines (`quad/area-refines`, 2027-01-02)

The pad of a whole cell takes the mean distance from its middle and not the
greatest, which halves it at the same cells and the same work
(`cell_mean_reach`, `props/quad/cells.rs`), and a question that waits on the
area refines it, block by block. A cell that the high-order rule serves is one
block, and halves by that rule (`AreaSource::by_rule`,
`props/quad/area_blocks.rs`). What is left is the last section's: the flux's hull
blocks at four a span.
