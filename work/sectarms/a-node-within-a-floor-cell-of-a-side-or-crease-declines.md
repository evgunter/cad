---
id: a-node-within-a-floor-cell-of-a-side-or-crease-declines
kind: issue
title: A node within a floor cell of a chart side or crease declines the regularity sweep at Floor
status: open
opened: 2026-12-14
priority: P3
cost: M
---

Found by PR 9266's review (stage 1 of
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`).

## What happens

The regularity sweep (`pair_section/spline_implicit/sweep.rs`, `sweep`)
reads a cell it finds neither excluded nor regular for a critical point
at its own width, and accounts a cell only when a decided point's region
holds it. A region (`sweep/critical.rs`, `region`) is a square centred
on the point that lies strictly inside its piece, as it must: a region
across a crease would claim cells of the next piece, where `∇φ` is
another function. So a node nearer a chart side or a crease than about
a floor cell has a region narrower than the floor cell that holds the
node. No region holds that cell, and the sweep declines `Floor` there.
Main decided the node from a cluster of floor cells, whose box was cut
to the piece and accounted its own cells, and listed it.

Measured on PR 9266 against `z = 0`, the cross `(x − d)(y − ½)`
(`sweep::rows::a_node_within_a_floor_cell_of_a_side_declines` pins
`d` = 1e-12 at the default ε):

| ε | d = 1e-12 | 1e-10 | 1e-8 | 1e-6 |
|---|---|---|---|---|
| 1e-9 | `Floor` | `Floor` | one node | one node |
| 1e-6 | `Floor` | `Floor` | `Floor` | `Floor` |
| 1e-12 | `Floor` | one node | one node | one node |

Main, over the same table (measured by the delta re-review):

| ε | d = 1e-12 | 1e-10 | 1e-8 | 1e-6 |
|---|---|---|---|---|
| 1e-9 | one node | one node | one node | one node |
| 1e-6 | one node | one node | one node | `Floor` |
| 1e-12 | `Floor` | one node | one node | one node |

So five of PR 9266's seven `Floor` cells are regressions. At 1e-6 the
regression is three cells wide (`d` = 1e-12 to 1e-8). The row pins the
chart side only; a crease has no row yet.
The review measured the same decline for a node 1e-8 from a crease at
1e-6. The decline is loud, and C5 ("a cell still unread at the floor
declines") reads it so; the pose is read whole.

## What closes it

Account a floor cell that holds a decided point whose region is cut
short by the piece (the point's own cell, read as a cluster was), or
let a region reach the piece's edge where the edge is the chart's side
rather than a crease. Either is a reading of C5 to settle first.
