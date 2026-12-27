---
id: three-blocks-in-band-of-one-line-less-their-slab-refuse-under-one-order-of-the-blocks
kind: issue
title: Three blocks in band of one line, less the slab that they stand on, refuse under one order of the blocks
status: open
opened: 2026-12-27
priority: P2
cost: E
---

**Found** by the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`. Main
before it builds the operation, by leaving the face uncut.

One body of three blocks, each `z` in [0, 0.5], stands on the slab `[-2, 3] × [-2, 2] × [-0.5, 0]`.
At ε = 1e-9, `f64`, at rest:

| block | `x` | `y` |
|---|---|---|
| 1 | 0.25 to 1 | -0.6 to 0 |
| 2 | 1 to 1.25 | -0.6 to -0.9 ε |
| 3 | 0 to 0.75 | 0.6 ε to 0.6 |

Blocks ∖ slab refuses `Escalated`, `FateRead::WedgeAfterLeaving`, with the blocks written in this
order. Written 3, 2, 1 it builds, at 0.525. It is 1 of 18,000 drawn operations on bodies of two or
three solids.

Unions of such a body meet this class too, on main before the unit as well, and by the corner's
other side (`WedgeBeforeArriving`) as by this one.

**What is asked.** Every corner is decided on the line, and the outline that the blocks draw on the
slab steps between their edges, by up to 1.5 ε. At the corner that blocks 1 and 2 share, block 2's
edge leaves along +x, and the corner (`star::corner::corner_holds`) runs from an edge that leaves
along -x, tilted by that step, to one along -y. The edge's side of the first bound reads in band. Yet
it is decided outside the second, and the corner turns by a quarter, so it is outside whatever the
first reads. The reading asks the first side alone and hands its refusal on.

What is known already: a direction that both sides hold, or neither, asks nothing of the corner's
turn that cannot bear on it. This is the same question of a **side**. A side in band may also be the
direction running along that bound, which is another answer than outside, so it is passed over only
where the two are decided to point apart.

**Done when** the operation builds under each of the six orders, and a side that can bear on the
answer still refuses in band.
