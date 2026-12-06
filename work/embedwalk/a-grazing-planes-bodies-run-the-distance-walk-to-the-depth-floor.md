---
id: a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor
kind: issue
title: The grazing plane's boolean bodies run the distance walk to the depth floor, the cylinder against three plane faces, once their both-shared corner is read
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart]
---


## Finding

From `embedchart/both-shared` (2026-12-03), measured through the census door
(`TMP_GATE`, at-rest doors, never acted on) on main `2e381f385` with that
unit's fix, dev profile at opt-level 1.

`a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section`
(which itself fails on main at its `:396`, `ClassificationInvariant`, before
and after): on main its bodies' refusals were all `departure`'s both-stuck
return at depth 0 (10 of 71 asks), the plane's two shared ellipse arcs
against the cylinder's three walls at the vertex. With that corner read,
none refuses there; the asks that refuse now run the distance walk to the
depth floor (`site=distance depth=40`, `Budget { Depth }`), the cylinder
`2v1` (its cell `u ≈ [0.998, 1.0]`, `v ≈ −0.07`) against plane faces `6v5`,
`8v1`, `8v3`: 14 floors and 1 departure floor in the first 72 asks, and the
run passes 600 s at the census door where it took 71 s. Which pairs these are
and why the walk does not part them is not traced.
