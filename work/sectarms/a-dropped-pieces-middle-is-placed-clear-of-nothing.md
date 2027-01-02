---
id: a-dropped-pieces-middle-is-placed-clear-of-nothing
kind: issue
title: A dropped piece's middle is placed clear of nothing, so a brick a few ε off a reflex corner's bisector refuses in one operand order
status: open
opened: 2026-12-26
priority: P1
refs: [10478]
---


The fate reading asks which side of an edge a direction inside the dropped
sector lies on (`fate::inside`, `crates/topo/src/boolean/fate.rs`). It takes a
placed cut where one lies in both corners, and else the middle of the sector.
A cut is placed clear of what is read beside it. The middle is not.

**The pose.** The L `(0,0) (2,0) (2,1) (1,1) (1,2) (0,2)` over `[0, 1]`, and a
brick `0.9 × 0.7 × 1` with its corner at the L's reflex corner `(1, 1)`, turned
225° and `k` ε, `k` from 2 to 10 (or 135° less `k` ε). With the L first,
`∩` and `∖` refuse at `FateRead::WedgeBeforeArriving` in
`Coincidence(Sectors)`; the two unions, and `∩` and `∖` with the brick first,
build. The margin is `k` ε at every ε, so it is no rounding. 
**The two orders ask two questions.** Traced at 1e-9 and `k = 5`: with the L
first the directions read are the middles of the brick's sectors, which lie
along the L's walls but for 5 ε; with the brick first they are the middles of
the L's, which stand 45° off every wall. Either names the piece rightly.

**A second class**, at `FateRead::WedgeAfterLeaving`, where the L's reflex
corner has a short edge:

| pose | turn | `k` | margin |
| --- | --- | --- | --- |
| the L's edge 300 ε long, the brick, `∩` L first | 135° | 1, 3, 8 | 1.06, 2.98, 7.89 ε |
| two Ls corner to corner, one's edge 20 ε | 0°, 90° | 0 | 7.65 ε |
| the same two | 315° | -14, -30 | not noted |
| the L and the brick, turned and mirrored together | 135° | 1 | 1.00 ε |

The first of these is traced, and reads the brick's middles likewise. The
others are the review's of PR 10478, not traced; 7.65 ε is 20 ε · sin 22.5°,
half of a 45° sector. All 18 operations build where every cut the walk made
is taken to be in doubt, which loses 44 others.

None of these is a build that PR 10478 lost: main refuses the first class in
both orders, and the second in the same one. Refusals of one order only, over
all the review's own families (the reflex corners make up the difference):

| ε | with PR 10478 | main |
| --- | --- | --- |
| 1e-6 | 69 | 32 |
| 1e-9 | 71 | 33 |
| 1.37e-12 | 75 | 39 |

What would close it: a direction inside the dropped sector chosen clear of the
edges and planes at the point, as a cut is, with these turns in both orders as
its row.

**P1 since 2026-12-30: an ordinary body lost to it.** A flared round loft
(radius 1 to 11) cut by a leaning plane, met loft first with a box flush on
the cut, refuses three operations at `FateRead::WedgeAfterLeaving` by 2.01 ε
on main 7dd9b81e64e: seven over the offsets 0 and ±0.99 ε. They built on an
older main. With the box first they build.
