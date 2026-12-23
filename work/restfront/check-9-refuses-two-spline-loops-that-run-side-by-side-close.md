---
id: check-9-refuses-two-spline-loops-that-run-side-by-side-close
kind: issue
title: check 9 refuses a planar face whose two spline loops run side by side closer than about a thousandth of their length, though they stand apart
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges, the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges]
---

Check 9 reads a ring's edge against an outer edge on a spline through
`geom_brep::curve_pair::meet` (`validate::spans_meet`, arm 6). `meet`
walks the two spans under one budget. Two splines that run side by side
for their whole length, much nearer each other than they are long, use it
up, and the face refuses `RingContactUnread`
(`MeetFault::Unsettled(Exhausted)`). A thin skin between a spline outline
and a spline hole is such a face: a metre of outline and a millimetre of
skin. Before arm 6 it finished, its two loops not read against each other.

Measured on the reader alone, not on a finished body (opt 1, ε 1e-9, two
clamped cubics round a circle of radius 1 over 6 rad, the same ±0.02 wave
on both, the second moved out by the gap):

| spans | gap 0.05 | 1e-3 | 1e-5 | 1e-7 |
|---|---|---|---|---|
| 1 | apart, 2 ms | apart, 18 ms | exhausted, 20 ms | exhausted, 13 ms |
| 8 | apart, 8 ms | apart, 10 ms | exhausted, 12 ms | exhausted, 12 ms |
| 32 | apart, 12 ms | exhausted, 22 ms | exhausted, 22 ms | exhausted, 27 ms |
| 128 | apart, 48 ms | exhausted, 62 ms | exhausted, 70 ms | exhausted, 72 ms |

So the budget holds the cost of one pair under 0.1 s, and what it gives up
is the answer. No body in topo's, sweep's or the tour's rows reaches it.

**What would close it:** read the pair a piece at a time, each piece within
its own budget, as `curve_pair::beside` reads a kept side: two spans are
apart where every two of their pieces are. Rows: an extruded plate whose
spline hole stands a thousandth of its length inside its spline outline
finishes, and one that crosses it still refuses. The same reading is what
`the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges` needs for a
loop against itself.
