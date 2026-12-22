---
id: tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact
kind: issue
title: Tier 3 decides a tied vertex (two faces' corners, or one face's two edges, leaving it along one ray) from its jets and keeps it as a fact of the vertex in the verdict
status: closed
opened: 2026-12-03
priority: P0
cost: H
refs: [a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties, 8059]
pr: 8097
branch: embedcorner/tied-vertex
closed: 2026-12-03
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


## Closed

PR 8097, with its dual-review fix pass. Tier 3 reads every pair of
half-edges leaving a vertex along one ray (`crates/topo/src/tied_vertex.rs`):
a pair is no tie only where the sine between their tangents, levered at
the shorter one's extent from below, is decided past the band, or their
senses are decided opposed. A tie is decided by the size of its parting
square to the ray, as a sagitta at the shorter side's extent read from
below and from above and acted on only where the two agree; at one
face's corner, the side it turns to is then read about the face's
outward normal through `geom_brep::tied_germ_turn` (the horn, `Cusp`,
or the whole turn but it, `Slit`; where two faces' corners are the
pair, the horn is kept). A decided tie is kept as `TiedVertex` in
`Tier3Facts`, read through the bundle (`Geometric::facts().ties(v)`):
the two sides, the ray, the direction they part along, κ_rel, the arm,
the horn. Every other tie refuses `ValidationError::TiedVertexUnread`,
naming the vertex and its two edges: in band (the lever, the relative
curvature's reciprocal), unread (a curvature that does not read, or an
escalated corner normal reads in band), or higher order (the parting
reads Zero at both bounds). The one exception is two straight sides,
which coincide: the census reads two overlapping line edges against the
body's records at tier 3′ (`census::ee_collinear_lane`). Check 9's
corner arm reads the order of two tied sides at one vertex from the
kept tie (`TieReads::ray_pair`), closing RESTFRONT's third bullet.

Residue: `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`
(P2: reading the refused higher-order case; an edge tangent into
another face's corner), `a-sides-departure-is-read-twice-levered-two-ways`
(P2), CENSUSREAD's `a-census-overlap-corner-reads-a-tied-corner-at-first-order`,
BIND's `tie-refused-is-a-rung-under-tied-vertex-unread`.
