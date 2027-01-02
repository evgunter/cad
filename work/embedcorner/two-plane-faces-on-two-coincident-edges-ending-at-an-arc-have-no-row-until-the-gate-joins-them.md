---
id: two-plane-faces-on-two-coincident-edges-ending-at-an-arc-have-no-row-until-the-gate-joins-them
kind: issue
title: join2's shape, two plane faces on one line held as two coincident edges and ending at an arc, is read by PR 10399's cut only where the gate's contact records join the edges, and no row on main reaches it
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Filed 2026-12-24 from the reviews of PR 10399, whose body disclosed it.

## Finding

`sweep`'s `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound` is one of the two tests PR 10399 frees at the at-rest gate. The faces it refuses there without that PR meet along a line that runs straight on into an arc. Asked on main they share no edge: they lie along two coincident edges, and only the gate's contact records join the two into the one shared edge that `present_cut_on_an_edge` reads.

So on main nothing guards that shape as the body has it. The geometry is covered: a line running straight on into the face's own arc is in topo's `cut_corner_rows::on_an_edge` rows. What is not covered is the joined edge, one key for two stored edges with two stored lines and two ends at the vertex.

## What it needs

When the at-rest gate lands, that test is the guard: check that it goes red with the cut on an edge switched off, and close this row. If the gate's contact records come to main earlier, a row beside them that asks this body's two faces.
