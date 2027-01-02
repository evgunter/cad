---
id: a-helix-is-meshed-along-its-straight-flank
kind: unit
title: A thread is meshed along its straight flank, and not at 25,000 triangles a turn
status: closed
closed: 2026-12-27
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: M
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
meshed at 1 mm for it. Now the screw's take 8,564, 15,518 and 26,576.

## Closed

A wall that a straight section sweeps along a screw is laid on the chart
that it is straight along (`crates/mesh/README.md`, `[mesh.sizing]`, "A wall
may name the chart that it is laid on"). Whole bodies, before and after, the
least angle over the walls beside each count:

| thread | δ | before | after |
|---|---|---|---|
| M6 x 1, 1 turn | 0.1 mm | 26,310, 1.7° | 1,780, 2.9° |
| M6 x 1, 1 turn | 0.01 mm | 243,738, 1.5° | 10,080, 2.3° |
| M6 x 1, 20 turns | 0.1 mm | 522,002, 1.6° | 28,744, 3.0° |
| M6 x 1, 20 turns | 0.01 mm | 4,861,734, 1.5° | 180,640, 2.3° |
| the section, climbing 12 mm, 1 turn | 0.1 mm | 26,310, 15.2° | 2,152, 13.7° |
| the same | 0.01 mm | 243,738, 15.1° | 15,666, 12.7° |

- **The steep thread's least angle is 1.5 to 2.4 degrees less** than it was.
- **It closes against what it meets**: square ends, a rounded root whose wall
  is laid on its fit's chart, and the planes of a tapped plate, a die and a bar
  joined on its end.
- **Not tested, since no such body builds yet:** a thread that runs out in a
  shank or a chamfer (`a-screw-wall-meets-a-cylinder-or-cone-on-its-axis`).
- **A wall with a curved section, and an imported thread, keep the count that
  they had.**
