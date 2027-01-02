---
id: a-helix-is-meshed-along-its-straight-flank
kind: unit
title: A thread is meshed along its straight flank, and not at 25,000 triangles a turn
status: dispatched
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: M
branch: newverbs/screw-mesh
---

Both directions of the mesh's lattice run round the thread, so both pay for
its curvature at a 0.1 mm tolerance: about 25,000 triangles a turn, which
fills the viewer's budget of a million at about three 15-turn bolts. The
flank is straight along a diagonal that the lattice never uses.

**Review: single, full; letter M.**

**A square-wire spring pays it too, and ten times what a loft of the same
coil does** (2026-12-29, LOFTMATCH, the tour's `springs`,
`demos/tour/src/springs.rs`): four turns on a 50 mm radius, a 20 mm wire,
40 mm climbed a turn. The loft through placed sections is `sweep_body`'s
along the helix; its `u` runs across the wire and its `v` along it.

| deviation | the screw's triangles | the loft's |
|---|---|---|
| 2 mm | 109,772 | 10,734 |
| 1 mm | 210,038 | 21,920 |
| 0.5 mm | 401,824 | 35,148 |

(`pncad::mesh::tessellate`, ε 1e-9, main `1d9d98c7692`.) The scene is
meshed at 1 mm for it.
