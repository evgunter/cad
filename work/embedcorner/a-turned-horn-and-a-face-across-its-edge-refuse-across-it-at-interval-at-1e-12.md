---
id: a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12
kind: issue
title: At the least ε and Interval, a fillet joint's horn and the prism's back face refuse Uncertified across their edge, mirrored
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
trace keys it. The edge `37v1` runs, as built, from `(−1, Y, 1)` to the
fillet's arc at 45° on it, `(−0.9 − s, Y, 1)`, where `s = 0.1/√2` and
`Y = 1.4 + s` is the prism's back (probe 50566988394, the edge's ends
matched against the operands' corners placed in the pose). So `15v1` is
the prism's back face, the other face at that edge.

The same cell is embedded at ε 1e-6 and at the default ε. At `f64` it
is embedded at every ε.

Not PR 9515's reading: that PR cuts a corner only at a vertex shared
alone, and this pair shares an edge. The pair was not traced. Trace
first: the corner at the joint, read across the shared line at ε 1e-12.

Pinned: the body row's `Interval` turned cell below ε 1e-9, across
that edge (`Pinned::AcrossHornBack`).

## A hundred units out too, once the joint is cut

`embedcorner/horn-far-corner` (PR 9614) cuts the horn at the joint as
built and a hundred units out at `Interval`, where its root cell holds
its line's far corner. Probe 50534277348 (ε 1e-12, the PR's first head
`6eaad75486`): a hundred units out the pair past the joint refuses the
same way, `Uncertified { a: 11v5, b: 15v1, shared: Edge(37v1), arm:
Departure }`, and as built it is embedded. Before that PR the cell
refused at the joint first, so this pair was never asked there.

Pinned: the body row's `Interval` cells turned and a hundred units out
below ε 1e-9, across the same edge (probe 50566988394).

## Mirrored too, at the right joint

The same body, each operand mirrored across the plane through
`(0.1, −0.2, 0.4)` normal to `(1, 2, 3)`. At `Interval` and ε 1e-12 the
door refuses `Uncertified { a: 9v3, b: 15v1, shared: Edge(28v3), arm:
Departure }`. The edge `28v3` is, as built, the right joint's mirror of
`37v1`, from `(1, Y, 1)` to `(0.9 + s, Y, 1)` (probe 50566988394), so
the pair is the right joint's horn and the prism's back face: this
row's shape, mirrored. Probe 50536912800 (main at `bba16986e5`) reads
the same refusal, and PR 9614's probe 50535707833 with its fix.

Before that, on PR 9515's base, the union itself refused at that cell,
`BooleanError::Escalated` with `bool_curved_contain_carrier` in band;
which merge moved it was not traced. This was its own row,
`a-mirrored-fillet-joint-union-escalates-a-containment-predicate-at-interval-at-1e-12`,
folded here once the edge showed it to be this pair.

Pinned: the body row's `Interval` mirrored cell below ε 1e-9, across
the right joint's edge (`Pinned::AcrossHornBack(1.0)`).

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`): at the least admitted
ε, 1.37e-12, the turned cell and the one a hundred units out refuse on
another pair.** `Uncertified { a: 5v1, b: 14v1, shared: Vertex(17v1), arm:
Departure }`: the vertex is the right joint `(1, 1.4, 1)`, `5v1` the right
fillet's cylinder wall under it and `14v1` the prism's wall on `x = 1`
over it, tangent to each other there and sharing the joint alone. Main
`05e52453b8` reads the same from ε 1.2e-12 up. The cells are embedded from
3e-12 up. The mirrored cell reads its horn as before (`28v3`), and at
3e-12 and 5e-12 refuses at a shared vertex too (`7v1`, `16v1`, `18v1`,
not traced), embedded from 1e-11. The body row pins the first pair as
`Pinned::WallsAtJoint(1.0)`.

**2026-12-29 (EMBEDGATE, PR PRNUM): the mirrored cell alone is left.** At 1.37e-12
on main `aae50539f22` the turned cell and the one a hundred units out are
`Embedded`. The mirrored one refuses `Uncertified { a: 10v3, b: 15v1, shared:
Edge(20v3), arm: Departure }` at depth 40, the right joint's horn against the
prism's back face. The body row pins it as `Pinned::AcrossHornBack(1.0)`, and
`Pinned::WallsAtJoint` is gone.
