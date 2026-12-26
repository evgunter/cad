---
id: a-fold-back-reads-a-lines-column-step-by-an-exact-zero
kind: issue
title: graph_read's fold-back (stays_behind) reads a straight other edge's column step by an exact zero, which a turned or mirrored pose rounds to an enclosure of zero
status: open
opened: 2026-12-06
priority: P3
cost: E
---


## Finding

Found by `embedchart/square-run-poses`' sweep (2026-12-06), for the
class it fixed in `corner_extreme` (`crates/topo/src/injective.rs`): a
corner's straight other edge placed by its direction's exact zero on
the column's reference, which as built is exact and turned or mirrored
is a rounding either side of zero (`≈ ±4e-16` on the fat ring less its
bar).

`stays_behind` (`graph_read`'s fold-back, `injective.rs`) has the same
shape: it accepts a step `column.of(l.d)` that is certified and exactly
`[0, 0]`, and otherwise asks `line_advances` for a decided sign. A line
held in the vertex's column as built, posed, reads neither and the
fold-back is not accepted.

No witness is known: the bodies `square-run-poses` measured embed
turned and mirrored without it. Trace on a posed body before fixing.
The `corner_extreme` fix reads the side from the corner's structure
(the line's ends within the vertex's reading, its normal toward the face
leaving the strip). A fix here needs its own argument for the closed
half on the curve's side of the column.
