---
id: a-patch-walk-that-spends-its-cells-takes-up-to-a-second
kind: issue
title: A patch walk that spends its cells takes up to a second, most of it in the winding of cells it can't decide
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## What

A line read against a spline wall that touches it across the chart's grid still
spends the walk's cap of 16,384 cells
(`crates/geom-brep/src/curve_face/line_patch.rs`), as
`a_walk_along_a_touch_that_runs_out_of_cells_says_so` does. No loft or pose of
`a-loft-cut-in-three-takes-forty-five-seconds-to-unite` casts such a ray: there
each ran along a straight row, and a cell on one is now halved across it.

A cell that is not decided may cost 25 times another. Measured before that
change, release, ε 1e-9, on two barrels of one shape:

| the barrel's corners | rays that spent the cap | cells | time |
|---|---|---|---|
| exact | 72 | 1.2 million | under 3 s, about 2 µs a cell |
| computed by a cosine and a sine, an ulp off | 55 | 0.9 million | 51 s, about 56 µs a cell |

Six of nine stack samples of the second were in `row_parity`, the reading of how
the residuals wind along a cell's boundary, or in what it calls. Why the exact
barrel's cells don't reach it is not traced.

## Done when

A walk that spends its cap takes under 0.1 s in release, or why it can't is
written here.
