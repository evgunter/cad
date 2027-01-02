---
id: a-cut-that-leaves-a-short-piece-of-a-leaning-top-beside-the-floor-refuses-mergeable-faces
kind: issue
title: A cut that leaves a short piece of a leaning top beside a floor within eps of it refuses MergeableFacesAtRest
status: open
opened: 2027-01-02
priority: P2
cost: M
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner]
---

Found on 2027-01-02 by PR 11488's lane, on the merge of main into it, at eps 1e-9 and 1e-6, with slabs of 50 and 200. Main refuses the cut before this one (`LoopCrossesItself`, the P0 in `refs`), so it does not reach it.

**The body.** A slab from z = -1 to a top leaning 0.3 eps per unit of x, over the outline (1, 0), (1.5, 0.5), (1, 1), (-L, 1), (-L, 0.9), (0.9, 0.9), (1.3, 0.5). It is united with a wall over (1, 0), (2, 0), (2, 1), (1, 1), (1.5, 0.5) from z = -1 to 1, less the wall's part over z = 0. That much builds, tier 3 green, at the right volume.

**The refusal.** Less the box x 0.7 to 1.7, y 0.3 to 0.7, z -0.5 to 0.5: `ResultInvalid`, with the one finding `MergeableFacesAtRest` on an edge of two faces.

**A reading, not traced.** The box cuts the leaning top in two. One of the pieces is short, at (1, 0), and all of it is within eps of the floor beside it. The long piece parts from the floor by 15 eps and more. So the short piece and the floor became mergeable by this cut, and no stage merged them. The same box over the other nine shapes of the P0's row refuses nothing.

P2: a legal cut refused, loudly, between two faces that barely part.
