---
id: a-narrow-convex-corner-of-two-arcs-is-typed-stuck-in-a-cell-wider-than-one-that-reads-it
kind: issue
title: A narrow convex corner of two arcs on a plane is typed stuck at its vertex in a wide cell, and a smaller cell reads it
status: open
opened: 2026-12-28
priority: P2
---

## Finding

Found while reviewing PR 10475 (EMBEDGATE, 2026-12-28), and on main without it.

*Stuck* says that no cell holding the vertex is read, at any depth. Two unit
arcs leave a vertex of a plane 37° off its chart's axis, `δ` apart, and the face
is the narrow sector between them. In a cell reaching 0.05 about the vertex, and
in every halving down to about `δ`, the chart's own axes answer *stuck*. In the
next halving the same axes read the corner. At ε 1e-9:

| δ, radians | halvings of 0.05 answered *stuck* | then read, down to 36 |
|---|---|---|
| 0.03 | 2 | yes |
| 1e-4 | 10 | yes |
| 1e-8 | 23 | yes |
| 1e-9 | 26 | yes |

So a pair that holds such a corner is refused at once, where splitting would come
to a cell that reads it. The table is of unit arcs bending apart; unit arcs
the other way round and an arc of radius 1 beside one of 1,000 do the same, and
two of radius 10⁴ from δ 1e-8 down.

## Where

`graph_read` (`crates/topo/src/injective.rs:24202`), the arm of a curved next
edge. In the wide cell the next edge is not decided onto the face's side, since
it bends back over the curve within the cell. So the two are asked for as one run,
and `curve_onward` answers `Structural`, since the next edge leaves against the
run. That is so at every depth, but only of the run: a smaller cell decides the
next edge onto the face's side and reads the curve alone. The arm of a straight
next edge passes a `Structural` on only where the corner is decided reflex or
nothing but the run could read it. The curved one passes it on always.

## What it would take

The same condition in the curved arm: `Structural` where the corner is decided
reflex, where the curve stops at the vertex, or where the pair shares the vertex
alone; else `Local`. A tied horn is not decided reflex either, and it has to stay
refused at once (`two_arc_horn_rows`), so the arm needs to tell a horn from a
narrow corner. The enclosures of the two directions at the vertex do that without
an ε.
