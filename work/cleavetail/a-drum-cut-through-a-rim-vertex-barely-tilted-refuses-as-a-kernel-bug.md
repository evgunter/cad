---
id: a-drum-cut-through-a-rim-vertex-barely-tilted-refuses-as-a-kernel-bug
kind: issue
title: A drum cut by a plane through its rim's vertex, tilted so that the rim's far side is 30 tolerances below, refuses as a desync (CellUnstated)
status: open
opened: 2026-12-25
priority: P2
cost: M
---



Found while the side readers of ATTEMPTS'
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`
were driven over boxes (2026-12-25). It is at a plain point, at `f64`, and has
nothing to do with a ladder or a box.

`crate::splitting::split` of a valid drum refuses with

    Finish(Desync(CellUnstated { side: Above, cell: Edge(EdgeKey(5v1)) }))

`FinishDesync` is the kernel's own bookkeeping, so a valid cut is told as a
kernel bug. The refusal is loud, and no wrong body was seen.

**The pose**, at ε = 1e-9: `test_support_fixtures::seamless_drum(1.5, 1.0, tol)`,
whose rims are each one closed edge at the vertex `(1.5, 0, z)`. The plane goes
through the bottom rim's vertex `(1.5, 0, 0)`, with the normal `(-s, 0, 1)`
before it is made a unit, where `s = -30 ε / 3`. The offset of the rim's far
point `(-1.5, 0, 0)` is then 30 ε below, past the band, and the rest of the rim
lies between the two. With `s` of the other sign, `30 ε / 3`, the drum lies
wholly on one side and the split answers.

The same refusal comes at every member within 0.1 ε and 3 ε of that tilt. Nearer
the band the reduction refuses the sector or the crossing first
(`SliverSector`, `CrossingEscalated`), as it should.

What it needs: the cell that the finish finds unstated, which was not traced. It
is an edge on the side above.
