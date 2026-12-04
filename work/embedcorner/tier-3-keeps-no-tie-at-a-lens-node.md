---
id: tier-3-keeps-no-tie-at-a-lens-node
kind: issue
title: Tier 3 keeps no tie at a lens node: two faces tangent at a vertex between the same two shared arcs are no pair of sides tied_vertex reads
status: open
opened: 2026-12-04
---


## Finding

Filed by `embedchart/lens-pencil` on 2026-12-04.

At a cylinder node's lens (two equal unit rods with meeting axes, the top
piece of `A ∖ B`, `boolean::node_probe_rows::lens`), tier 3 keeps no
`TiedVertex` at either node: `Geometric::facts().ties(v)` is empty at both,
and the three node arcs are classed `Crease(Convex)`. That is by
construction, not a refusal: `tied_vertex::tied_vertex_errors` pairs
half-edges on two different edges that leave a vertex along one ray, and at
a node the two ellipses cross at a right angle in the tangent plane, so no
two sides are tied. What is tied is the two faces, which share both arcs and
are tangent at the node; `[topology.tiers]` (PR 8059's sentence, read by Ev on
PR 8077 as covering the lens) names "two faces' corners sharing a ray", and
the lens's two corners share both their rays.

So the embedding question reads the lens's parting itself (`injective::pencil`:
the relative curvature the product of the arcs' planes reads, decided past the
band as a sagitta at the pair's extent), under DESIGN's "where tier 3 holds no
fact, that reading is the only one". Whether tier 3 should keep the lens as a
fact of the vertex (and the question read it, as the brief for the pencil
asked) is a design question, not decided here.
