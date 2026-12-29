---
id: a-valid-body-whose-edge-ends-within-the-touch-ball-of-a-tangent-corner-is-refused
kind: issue
title: A valid body whose edge ends within √(2ε/κ) of a corner where two faces are tangent is refused
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Two faces tangent at a vertex part along a direction by `κ·s²/2` at a distance
`s` from it, `κ` their relative curvature along that direction. An edge that
bounds the sector their corners share, and along the whole of which that stays
within ε, reads Zero, so tier 3 refuses the corner (`TiedFacesUnparted`,
`Narrow`), though the body may be valid: beside a shared crease the crease
gives the side. The edge need not be short. `κ` falls to zero toward the
crease, so an edge leaving close beside it may run far.

**A body main builds that this refuses**, found by PR 10175's third review. A
block about (1, 0, 0), x ∈ [0.8, 1.2], y ∈ [−0.14, 0.16], z ∈ [−0.15, 0.17],
less a unit bore about z, kept on one side of a plane through the node
(1, 0, 0), joined to a unit rod about y. The plane holds the tangent direction
at 135° − 6e-5 rad from y toward z, that far off the curve the two walls cross
in, and is tilted 0.1 rad off the crossing's own plane. The open edge there is
1.29 mm long, and along all of it the walls are within ε (1e-9). The review
found six more such planes. At 2e-3 rad off, the same block builds
(`bisector_nodes::a_plane_beside_the_walls_crossing_is_refused_where_they_never_part`).

Ev chose the refusal over keeping the crease's side there, on PR 10175
(2026-12-23), and was told of this body on the same PR. The embedding question
refuses it too, with tier 3's refusal switched off.

## Repair shape

Let a crease that closes give the side beside a rim that reads Zero, as a
separate word in the fact, and have the embedding question prove the two
apart along that rim for itself. PR 10175 built that and took it out; its
history has the code.

