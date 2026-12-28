---
id: a-crease-station-whose-box-holds-a-knot-leaves-its-crossing-open
kind: issue
title: A crease's station whose place crosses a knot over a box leaves WedgeChartRead::Crossing open at any width, so no box about it certifies
status: open
opened: 2026-12-26
priority: P2
---

Found by the draw of `edge_wedge.rs`'s
`a_box_of_walls_turning_together_answers_as_every_member`, 2026-12-26, in the
symbolic scalar.

A wall is ruled off a quadratic edge with one knot at a half, and the walk ends
where a station of it stands on the knot. Over a box of that end, the crease reads
its convexity, and the station leaves `geom_brep::WedgeChartRead::Crossing` open
beside it. About 40 such boxes, from ± ε to ± 1e-6, at ε = 1e-9, 1e-6 and 1.37e-12:
every one open, none clean.

| box ± | `Crossing` over |
|---|---|
| 1e-9 | `±1.12e-8` |
| 1e-6 | `±1.12e-5` |

The reading's width follows the box's, so in these no split settles it: one half
always holds the knot. A walk whose own end crosses the knot, with no station
there, answers clean. No document is known to do it: it needs an edge whose span
moves against its carrier's knots.

**To settle**: whether the normal's jump across a knot of one continuity is asked
where it need not be, or whether a box this narrow is the one the driver accepts
as refused.
