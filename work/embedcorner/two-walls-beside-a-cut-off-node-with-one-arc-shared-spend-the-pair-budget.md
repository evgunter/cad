---
id: two-walls-beside-a-cut-off-node-with-one-arc-shared-spend-the-pair-budget
kind: issue
title: Two cylinder walls near one shared arc, beside a node a cap cut off, are parted by neither carrier nor the arc's plane, and at ε 1e-6 the pair spends its budget
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

At ε = 1e-6, `sweep`'s `bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it` stops, on the at-rest gate with the pencil through two arcs merged in, at "A's cap δ = 1e-4, re-posed (B, A), ∖": `Budget(Pairs { max_cell_pairs: 65536 })` on `3v1`/`5v7`. At 1e-9 the whole test passes. Without the pencil it stops earlier, at δ = 4.69e-3.

**The cell** (2026-12-24, about 13,800 readings from the middle of that pair's walk, every plane, graph and carrier read on each):

- The pair is near one shared arc, `11v5` (a convex crease, the kept length 0.9999), and no shared vertex: the node where the two arcs of the bicylinder met is cut off by the cap. So `strip_pencil`, which asks for two shared arcs, does not see it, and `arc_pencil`, whose case it otherwise is, asks for the node.
- `3v1`'s cell is off the arc and `5v7`'s lies along the cap's own edge `21v3`, which the pair does not share. Both are 12 µm wide, within about a millimetre of the cut-off node.
- The arc's plane reads both faces, each at a sine of 0.707, **on the same side**, so it parts nothing.
- Neither face's carrier signs the other, and the arc's graph reads one face only.
- In 29 of the readings one carrier does sign the other face, at a sine whose lower end is 1.3e-6, and there the kept length is what refuses it (1.3e-6 × 1 against the band's 1e-5). It is not what stops the rest.

## First step

Compute the walls' true distance at such a cell. If it is inside the band, only a separator of the arc and the cut-off node can part them. If it is not, the cells are too coarse for the distance they stand at, and this is a question of cost.
