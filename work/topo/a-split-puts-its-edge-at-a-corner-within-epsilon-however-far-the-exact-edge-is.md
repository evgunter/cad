---
id: a-split-puts-its-edge-at-a-corner-within-epsilon-however-far-the-exact-edge-is
kind: issue
title: A split puts its edge at a corner that is within ε of the plane, however far off the exact edge is, and nothing says so
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
refs: [answers-that-turn-on-something-the-kernel-picked, 11426]
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

## What is wrong

A corner within ε of the cutting plane reads as on it, so the cut runs through the corner. Where the face there leans shallowly, the plane exactly crosses it elsewhere.

**Run**, at eps 1e-9, against 1e-11:

| Split by z = 0 | Exact edge | At 1e-9 | At 1e-11 |
|---|---|---|---|
| slab [-50, 1] leaning 0.3 ε per metre, beside a wall; its corner 0.3 ε above the plane | x = 0 | x = 1 | x = 0 |
| the same, corner 0.3 ε below | x = 1 | x = 1 | x = 1 |
| the slab alone, corner above | x = 0 | not cut | x = 0 |

A ledge 400 m long that climbs 0.3 ε per metre does the same through `pncad-py`: the upper half's area reads 6 m2 where the exact shape has 8. Shorter ledges refused.

The solid is within ε of the exact one point for point. The kernel can't do better than the corner, since the first two rows differ by a sign inside ε. What is wrong is that a length to the edge comes back as a bare number.

At an ordinary angle it is small, not nothing: a corner 0.3 ε off on a wall at 5 degrees puts the edge 3.4 ε away.

## The question

PR 11426: such an answer should say how far off the place may be. The two designers there agree on a width, the distance that the edge stands off its surfaces over the sine of their angle. A pose can't carry one, so a pose read off such an edge refuses past ε. Open: how wide the answer is at a tangent joint, on curved faces, and at a vertex where several such edges meet.

P2: it needs a face within a few ε of the plane at a corner, and no drawing is known to have met it.
