---
id: tier-3-keeps-no-tie-at-a-lens-node
kind: issue
title: Tier 3 keeps no tie at a lens node: two faces tangent at a vertex between the same two shared arcs are no pair of sides tied_vertex reads
status: open
opened: 2026-12-04
priority: P1
cost: H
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

## Ruling (Ev, PR 9909, 2026-12-23)

`crates/topo/README.md`, "A side, and the order it is read at" and "The
body's tangency". Tier 3 reads the side of two faces whose corners overlap
in one tangent plane at a vertex, one sign of their relative curvature over
the shared sector, and keeps it as a tied vertex of two faces. The
embedding question reads that fact and never decides it again.

What the unit makes true:
- One reading for every shape: both rims of the sector shared (this lens),
  one shared (PR 9903's node), none
  (`two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`,
  whose reading this is). It shares its form with the link's lens reading
  (`link::second_order`) and does not make a second one.
- Where a rim is a shared crease, tier 3 takes the sign of check 4's
  closing reading (`geom_brep::contact::end_read`, kept with its end and
  order as `Tier3Facts::closes`) and does not decide that number again. It
  is the crease's sign at that order to within ε, as a distance between the
  faces, and not the sine's derivative at the vertex
  (`geom_brep::contact::CloseOrder`).
- `injective::pencil` and its one-arc form keep the factors' signs and the
  rest within ε, look the fact up, hold the side they prove to it, and lose
  every rate levered at an extent. With no fact the question refuses,
  naming the vertex.
- Both halves land together: until then main keeps certifying lenses.
- Must refuse: a curvature inside the band, a sign that changes inside the
  sector (a crossing), a node opened past ε, a third-order contact.

Left to the build: a crease that closes past order one at the vertex may
refuse there, or be read by the sector's own form.
