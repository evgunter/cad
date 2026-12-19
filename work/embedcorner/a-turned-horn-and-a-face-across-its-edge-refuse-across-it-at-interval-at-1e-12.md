---
id: a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12
kind: issue
title: At ε 1e-12 and Interval, a turned fillet joint's horn and the face across one of its edges refuse Uncertified across that edge
status: open
opened: 2026-12-17
priority: P3
cost: M
---

Found by `embedcorner/sectors-at-a-vertex` (PR 9515), measuring its
body row
`rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`.

## What

The body is the union of the filleted block `[−1, 1] × [−1, 1.5]`
(fillets of radius 0.1) and the resting prism. Each operand is built
turned 0.7 rad about `(2, 3, 6)/7` through `(0.3, −0.2, 0.1)`.

At `Interval` and ε 1e-12, the door refuses
`Uncertified { a: 11v5, b: 15v1, shared: Edge(37v1), arm: Departure }`.
`11v5` is the prism bottom's horn at the left joint, as the as-built
trace keys it. `15v1` is the face across the edge `37v1`; the
measurement did not identify it.

The same cell is embedded at ε 1e-6 and at the default ε. At `f64` it
is embedded at every ε.

Not PR 9515's reading: that PR cuts a corner only at a vertex shared
alone, and this pair shares an edge. The pair was not traced. Trace
first: the corner at the joint, read across the shared line at ε 1e-12.

Pinned: the body row's `Interval` turned cell below ε 1e-9.

## A hundred units out too, once the joint is cut

`embedcorner/horn-far-corner` (PR 9614) cuts the horn at the joint as
built and a hundred units out at `Interval`, where its root cell holds
its line's far corner. Probe 50534277348 (ε 1e-12, the PR's first head
`6eaad75486`): a hundred units out the pair past the joint refuses the
same way, `Uncertified { a: 11v5, b: 15v1, shared: Edge(37v1), arm:
Departure }`, and as built it is embedded. Before that PR the cell
refused at the joint first, so this pair was never asked there.

Pinned: the body row's `Interval` cells turned and a hundred units out
below ε 1e-9.
