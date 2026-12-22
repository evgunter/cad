---
id: a-weak-node-past-the-sweeps-held-cells-declines-by-arrival-order
kind: issue
title: A weak node past the regularity sweep's held cells declines or is decided by the order its cells reach the floor
status: closed
closed: 2026-12-14
branch: sectarms/sweep-per-cell-decision
pr: 9266
opened: 2026-12-14
priority: P2
cost: M
---


Found reviewing and fixing PR 8958
(`the-sweeps-survivor-cap-declines-a-unit-scale-saddles-node`).

## What happens

The regularity sweep (`crates/geom-brep/src/pair_section/spline_implicit/sweep.rs`,
`sweep`) holds the floor cells outside every decided point's region. At
`REGULAR_SURVIVORS` (256) it decides the clusters they form, and again
each time the count doubles; past `REGULAR_HELD` (4096) it declines
`Budget`. A cluster is decided only once its box, the hull of the cells
held so far plus a pad, reaches its point, and the first cells to reach
the floor in depth-first order can all lie to one side of it. Below
`REGULAR_HELD` that only delays the decision (the cluster is decided
again from more cells, and at the latest from all of them at the end).
Past it, whether the node is decided hangs on its position against the
dyadic grid, not on the node.

A node's in-band disc holds of the order of `300/|H|²` floor cells at
unit scale (`H` the Hessian of `φ` in the chart), so the regime is
nodes with `|H|` below about a quarter. Measured on PR 8958 at ε 1e-9,
against `z = 0` over `[0, 1]²`:

| wall | node(s) | verdict |
|---|---|---|
| `0.1(x − ½)(y − ½)` | `(½, ½)` | one node |
| `0.1(x − 0.75)(y − 0.25)` | `(0.75, 0.25)` | one node |
| `0.1(x − 0.4)(y − ½)` | `(0.4, ½)` | `Budget` |
| `0.1(x − 0.3)(y − 0.4)` | `(0.3, 0.4)` | `Budget` |
| `0.1(x − ⅓)(y − ⅓)` | `(⅓, ⅓)` | `Budget` |
| `0.1(x − 0.501)(y − 0.499)` | `(0.501, 0.499)` | `Budget` |
| `0.07`, `0.05`, `0.03` × `(x − 0.4)(y − ½)` | `(0.4, ½)` | `Budget` (also at 1e-6, 1e-12 for 0.05, 0.03) |
| `(x − 0.4)(x − 0.6)(y − ½)` | `(0.4, ½)`, `(0.6, ½)` | `Budget` |
| `(x − 0.45)(x − 0.55)(y − ½)` | `(0.45, ½)`, `(0.55, ½)` | `Budget` |
| `(x − 0.4)² − 0.02(y − 0.45)²` | `(0.4, 0.45)` | `Budget` |
| `(x − ½)² − 0.02(y − ½)²` | `(½, ½)` | one node |

With no bound on the cells held, `0.1(x − 0.4)(y − ½)` decides its node
after 8255 floor cells, `0.05(x − 0.4)(y − ½)` after 33 023, and the
two nodes 0.2 apart after 12 382; each still within the recursion's
cell budget. `sweep::rows::a_weak_node_past_the_cells_held_declines`
pins `0.05(x − 0.4)(y − ½)` at `Budget`.

Every decline is safe: the pose is read whole. But a weak node's section
then marches through the node unlisted, as a unit-scale saddle's did
before PR 8958.

## What closes it

Decide a weak node whatever order its cells arrive in. Raising
`REGULAR_HELD` moves the line (the decline costs a walk to that many
floor cells, against main's decline at 256: measured in debug on a
loaded box by the PR 8958 re-review, 7 s for weak crosses, 13 to 75 s
for two-node pairs, 45 to 53 s for a weak lens, 55 to 135 s for a circle
crossed by two lines with weak nodes; deciding at the last batch took
72 to 102 s).
Deciding a point from a cell above the floor, the route
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc` names,
would close this regime too; whether that reading of C5 is the clause's
is the question that item settles first.

## Closed by PR 9266

The sweep reads a cell for a critical point at its own width, so a
weak node is decided from the first cell that proves it, whatever order
the cells arrive in, and `REGULAR_HELD` is gone.
`sweep::rows::a_weak_node_is_decided_wherever_it_lies` lists every wall
of the table above at its node(s), `LoopFree`, in 282 cells across the
nine walls at the default ε.
