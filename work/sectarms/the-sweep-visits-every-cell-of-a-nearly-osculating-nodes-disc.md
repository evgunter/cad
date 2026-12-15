---
id: the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc
kind: issue
title: The regularity sweep runs out of cells about a nearly osculating node, deciding its critical points only at the floor
status: closed
closed: 2026-12-14
opened: 2026-12-11
branch: sectarms/sweep-slope-second-order
pr: 9313
priority: P1
cost: M
---



Split out of `the-sweeps-survivor-cap-declines-a-unit-scale-saddles-node`
(closed by the PR that filed this), whose fix counts a decided point's
cells once but still decides a point only from cells at the floor.

## What happens

`a-spline-implicit-arc-is-carried-to-its-node` owes a row for a nearly
osculating node: a sphere of radius 1 centred `(0, 0, 1)` resting on the
biquadratic wall `z = 0.505x² + 0.495y²` over `[−0.1, 0.1]²`, its node at
the origin with `φ`'s Hessian about a hundredth of either surface's.

Measured on main plus that fix, at ε 1e-9, the sweep alone
(`pair_section::spline_implicit::sweep::sweep`, debug build): it declines
`Budget` after about 380 s, and the decline is the shared recursion's
cell budget (`ssi::exhaust::SSI_MAX_CELLS`, 200 000 cells), with **no
cell yet at the floor**: the survivor cap (`sweep::REGULAR_SURVIVORS`)
is never reached. Main without the fix takes the same time (396 s) to
the same decline.

The likely cause, not yet measured cell by cell: a cell `h` wide reads
`∇φ = ∇f(S)·S_d` through the wall's jet and the sphere's gradient over
the cell's box, whose widths are of the order of `h` times either
surface's curvature, while `∇φ` itself is `φ`'s Hessian (a hundredth of
that) times the distance to the node. So a cell is neither regular nor
excluded wherever it lies within about a hundred of its own widths of
the node, at every level, and each level holds of the order of `10⁴`
such cells.

## What closes it

The sweep decides a critical point from a cluster of floor cells
(`sweep::critical`, C5: "decides a cell it cannot read at the floor as a
critical point"). A point whose Hessian is small is isolated by the
Krawczyk operator over a box far wider than the floor, so deciding it
from a cell above the floor (the cell's neighbourhood tested as a
cluster's box is, and every cell its region covers accounted by it, as
the floor clusters' regions now are) would stop the recursion at that
scale. Whether that reading of C5 is the clause's or a change to it is
the question to settle first. The other route is reading a cell's slope
through `φ`'s Hessian (a mean-value form about the cell's middle), so
cells near the node read regular at a coarser scale.

Land the nearly-osculating row (the sweep lists the node; then the
section, through the unit above) with it.

## Stages (C5 as PR 9242 re-worded it)

1. The per-cell decision: a cell read neither excluded nor regular is
   read for a critical point at its own width, its region the widest
   square centred on the point the operator proves; the floor clusters,
   the survivor cap and the batch settle retired. PR 9266.
2. `φ`'s Hessian read from the cell's Bernstein second-derivative nets
   in place of `ssi::node::Jets`
   (`nurbs-interval-ders-at-a-wide-parameter-grows-with-translation`).
   PR 9282.
3. The slope read at second order, with the nearly-osculating row.
   PR 9313: `curved::rows::a_nearly_osculating_node_is_listed` lists
   the node in 44 cells (60 at ε 1e-6), under a second in a debug
   build, where main declines `Budget`. The whole section then refuses
   `Pinched { ssi_tube_transversality }` after about 36 s, the open
   half of `a-spline-implicit-arc-is-carried-to-its-node`.
