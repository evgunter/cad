---
id: the-bare-embedding-question-tells-a-valid-mouth-and-rod-it-crosses-at-a-rounding
kind: issue
title: The bare embedding question answers Crosses, at a distance of 3e-15, for a valid square mouth united with a rod through its nodes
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

**The cause is not traced.** The gate's branch names two vertices on one
point key as one to the question, and main's does not. The two faces may meet
at a node where the body holds two vertices, which would read as an unshared
meeting on main. That is a guess.

Main asks the question of no finished body, so nothing it builds is refused.
It matters because lanes ask `clearance::embedded` on main directly to
diagnose a body, and here it gives a false answer rather than a refusal.
