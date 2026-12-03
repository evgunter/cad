---
id: tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact
kind: issue
title: Tier 3 decides a tied vertex (two faces' corners, or one face's two edges, leaving it along one ray) from its jets and keeps it as a fact of the vertex in the verdict
status: dispatched
opened: 2026-12-03
priority: P0
cost: H
refs: [a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties, 8059]
branch: embedcorner/tied-vertex
---

## What

Decided on PR 8059 (Ev, 2026-12-03): `[topology.tiers]` tier 3 now reads "its ends (a cusp, a knife
slit) legal only where the tangency is jet-determinate, and so is a
**tied vertex**, where two faces' corners leave it along one ray or one
face's two edges do, each kept as a fact of its edge or vertex", and
the embedding question reads "a tied vertex" from the verdict among
what tier 3 decided.

Today tier 3 is silent there. `validate.rs`'s `pinch_corner_errors`
(doc at :9297) names "two sides leaving along one tangent, and a cusp
corner whose own two sides do: first order cannot order them" as
residue. RESTFRONT's
`the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties`
carries the same gap (its third bullet), P3. This row closes that
bullet.

## The shape to give

- Tier 3 reads every first-order tie at a vertex from the jets of the
  two departures (one face's two edges, or two faces' corners), at
  second order where first order ties.
- A decided tie is kept in the verdict as a fact of the vertex, the
  vertex analogue of `EdgeClass::End`, with what the question needs to
  read it (the shared ray, the two sides, the relative curvature's
  enclosure).
- A tie that is not jet-determinate refuses at tier 3, typed, naming
  the vertex.
- Reuse the second-order sign that `splitting::neighborhood::chord` and
  `geom_brep::tied_germ_turn` already read; do not mint a third
  (`a-germs-second-order-sign-is-spelled-twice`).

`validate.rs` is RESTFRONT's ground: announce the seam on its log.

## Witnesses

The two EMBEDCORNER rows this decision came from:
`a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`
(the horn, the lens) and
`a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`
(a plane tangent to a hole at a vertex they share alone).

