---
id: the-clip-walk-orders-two-crossings-on-an-edge-by-quotients-by-their-sines
kind: issue
title: The clip walk certifies the order of two crossings on one edge from their fractions, each a quotient by its own pair's sine, so at small angles the ends' rounding can order them wrongly
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the sweep of
`a-chart-region-crossing-is-placed-by-a-quotient-by-the-segments-sine`.
Read, nothing run.

`crates/topo/src/chart_region.rs`, `intersection_pieces`: two crossings on
one edge are ordered by their fractions `ta` (or `tb`), and the
`ChartRegionRead::CrossOrder` row decides `(t_j − t_i)·|edge|` positive.
Each fraction is `proper_crossings`' quotient by its own pair's
determinant (`Line2::meet`), so the ends' own rounding, `u·C` at a
distance `C` out, moves each place along the edge by about `u·C / sin φ`
of its pair, uncharged. Two crossings whose places are past the band apart
can then be read in the wrong order, decided, where one pair's angle is
small: at ε 1e-12 and 100 m out that is `sin φ` under about 1e-3.

That holds on main and on `charttail/crossing-by-its-ends` alike: the
branch decides whether a pair crosses from its ends, and still places the
crossing by the quotient once it is decided.

**What a wrong order does is not traced.** The walk's enter/exit
alternation is the backstop the row's doc names, and a mis-sort it catches
is `Corrupt`, which aborts the whole query rather than refusing in band.

**What would close it.** Order two crossings on one edge without dividing
by either sine: each crossing lies where the edge passes from one side of
its partner segment's line to the other, so their order along the edge is
which partner line the edge reaches first, readable from the two partner
lines' sides of the edge's ends and of each other's crossing segment.
