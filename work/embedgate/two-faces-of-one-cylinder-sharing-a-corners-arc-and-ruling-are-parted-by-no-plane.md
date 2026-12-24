---
id: two-faces-of-one-cylinder-sharing-a-corners-arc-and-ruling-are-parted-by-no-plane
kind: issue
title: Two faces of one cylinder that share a corner's arc and ruling are parted by no separator near both, so a half rod on a rod is refused at rest
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: embedgate/two-shared-sides
closed: 2026-12-24
---

## Finding

`sweep::all a_ruling_lying_on_a_wall::a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`,
at the at-rest gate: `half ∪ rod` refuses `Uncertified { Vertex, Departure }`
on `1v3`/`3v1` at `9v1`, and on `3v1`/`7v11` at `2v5`. The body is valid. Its
walls are pieces of one cylinder that do not overlap.

At each vertex the two walls share two edges, the rim's arc and a ruling, one
wall holding a quarter of the vertex's chart and the other the other three. The
cells there are near both edges. No plane holds an arc and a ruling, and each
wall's carrier is the other's, so no separator reads the pair at any depth.

This is cause 12 of
`fourteen-bodies-refused-where-two-faces-meet-at-one-vertex` on
`embedgate/tangent-at-a-vertex`, which has the walls sharing the vertex alone.
They share both edges.

## Fix

A pair near two shared edges that nothing parts is asked near each edge alone
(`injective::parted_at_one_edge`), where the edges share an end as well. A
certificate near one edge says the cells meet on it alone, which is more than
was asked.

## Closed

By PR 10264. What the two readings cost where neither parts the pair is
`a-pair-near-two-shared-edges-is-asked-twice-more-where-neither-reading-can-part-it`.
