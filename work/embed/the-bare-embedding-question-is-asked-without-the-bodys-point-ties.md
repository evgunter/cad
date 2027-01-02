---
id: the-bare-embedding-question-is-asked-without-the-bodys-point-ties
kind: issue
title: The bare embedding question is asked without the body's point ties, so it answers Crosses where a valid body touches itself at a vertex
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Measured on main `a706d710cda`, `f64`, default ε, by EMBEDGATE's
`embedgate/cylinder-node` lane.

**The body**, in the helpers of `crates/sweep/tests/rim_star_nodes.rs`, seams
off the nodes: `union(fin(square_mouth()), fin(across(&rod(-4.0, 4.0))))`, a
brick less a unit rod about `z`, united with a unit rod about `y` through both
nodes `(±1, 0, 0)`. Main builds it as one solid of 14 faces.

**The call**: `topo::clearance::embedded` on that solid. It answers `Crosses`
in under a second:

    Coincidence { faces: (5v3, 8v9),
      stations: [(5.883, 4.0), (8.9e-16, 1.0)], distance: 2.7e-15 }

Face `5v3` is a cylinder wall and `8v9` a plane. The first station is the
node, in the chart of a wall whose seam is turned 0.4 off it.

**The body is valid.** On `embedgate/merge-main` the same union builds
through the at-rest gate, and the question reads it `Embedded` in 3 s.

**The cause**: the body touches itself at the node. Two vertices stand there on
one point key (`15v5` and `37v1`, both on `13v3`) with no edge in common, a tie
the body records and the bare question is not told of. So it reads the plane
`z = 0` against the rod's wall at `(−1, 0, 0)`, `2e-16` apart, as an unshared
meeting. The gate hands the question the body's point ties, which is why the
same body builds there. (PR 9903's probing review.)

Main asks the question of no finished body, so nothing it builds is refused.
It matters because lanes ask `clearance::embedded` on main directly to
diagnose a body, and here it gives a false answer rather than a refusal.

## Merged from `exits-behind-the-lens-once-its-pencil-reads-it` (2026-12-24)

Two more tests hold the shape: a shell that touches itself at a node, where
two coincident vertices stand and the two faces asked share neither.
`bisector_nodes::a_rod_against_a_bore_builds_every_operation` (10 asks) and
`slanted_bores_build_every_operation_one_difference_pinched_to_itself` (6),
at `f64`. The question reads `Crosses(Coincidence)` at the node itself, or
did run to its depth floor there; both are the true touch, read by a door
that ignores the records.

## 2026-12-28: a boss over a hole tangent to it inside

A review of PR 12038 found three more: a leaning boss of radius 0.4 on a plate,
over a hole of radius 0.2, 0.15 or 0.3 that leans alike and is tangent to the
boss's rim inside, each at another azimuth of the touch and with its rims in one to
three arcs. `clearance::embedded` answers `Crosses(Coincidence)` at once, the
cap over the hole against the boss's wall, the two stations 1.4e-15 to 1.6e-15
apart at the touch. PR 12038's reading, on or off, does not change it.

It is this row's shape. Two vertices stand on one point key there (`4v3` and
`12v5` on `7v1`, for one), and the union's contact record cites them. Tier 3
passes each body, and tier 3′ passes it with that record.
