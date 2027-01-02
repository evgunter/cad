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

**A ray along a straight row of a strongly twisted wall spends it too.** Beside
the row, how far a cell moves along the line and across it shrink together. So
the cell shortens until the twist over its length is under the share at which
the other side is halved (`FLAT_SHARE`, `crates/geom-core/src/bisect.rs`), and
from there on the cells grow with twist × width / section height. One wall of
degree 2, the ray along its end row, ε 1e-9, cells read at three shares:

| half width / section height | turn over a section (rad) | none | 1/250, as it is | 1/16 |
|---|---|---|---|---|
| 1 / 1 | 0.2 | spent | 4,967 | 381 |
| 1 / 1 | 0.5 | spent | 15,317 | 1,233 |
| 1 / 1 | 0.7 | spent | spent | 1,539 |
| 1 / 0.25 | 0.1 | spent | 9,909 | 751 |
| 1 / 0.25 | 0.2 | spent | spent | 1,535 |
| 10 / 1 | 0.05 | spent | 12,103 | 863 |
| 10 / 1 | 0.1 | spent | spent | 1,845 |

So low, wide, twisted lofts meet it. A square loft with a turn of 0.7 over
sections 1 high, or 0.2 over sections 0.25 high, cut in three and united ends
first, casts ten such rays, and is built at the right volume all the same. A share of 1/16 for this walk
alone would cure all seven. The share is one number for every walk that asks,
and the regularity sweep of a spline wall against an implicit surface loses a
proof at 1/16.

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
written here; and no ray along a straight row in the table spends it.
