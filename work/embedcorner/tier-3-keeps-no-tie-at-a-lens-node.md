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
piece of `A ∖ B`, `node_lens::node_lens`), tier 3 keeps no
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

## Note from EMBEDCHART (2026-12-05)

PR 8236 merged with the pencil reading the parting itself. Both of its
dual reviewers judged this question Ev's call (it reads Ev's PR 8077
ruling, which names the lens as a tied vertex) and non-blocking: the
pencil's reading stands under DESIGN's "where tier 3 holds no fact, that
reading is the only one". It needs an `[ev]` PR before anyone changes
tier 3.

## Note from EMBEDGATE (2026-12-23): the sentence this rests on was replaced

PR 9753 (2026-12-22) rewrote the part of `[topology.tiers]` this row and the
pencil cite (now `crates/topo/README.md`, "The body's tangency"). "Where tier 3 holds no fact, that reading is the only one" now
covers the proof's own tangencies alone. Two faces whose corners overlap in
one tangent plane at a vertex are the body's tangency, and "where tier 3 has
not read a tangency of the body, the question refuses". A lens node is that
case, and tier 3 keeps nothing there, so `injective::pencil` parts it on a
reading the text no longer licenses. Nothing is changed for the lens here:
Ev has ruled on it in PR 9909, which this row carries.

A node where the walls share one arc (`injective::arc_pencil`) reads tier 3's
tie between the two walls' own edges there, and refuses where it holds none.
