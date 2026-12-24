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

Two faces tangent at a vertex part by `κ·s²/2` at a distance `s` from it, `κ`
their relative curvature. An edge of one of them that bounds the sector their
corners share and ends within `√(2ε/κ)` of the vertex (45 µm at ε = 1e-9 and
κ = 1/m) reads Zero along the whole of itself, so tier 3 refuses the corner
(`TiedFacesUnparted`, `Narrow`), though the body may be valid: beside a shared
crease the crease gives the side. Ev chose the refusal over keeping the
crease's side there, on PR 10175 (2026-12-23), seeing no use for edges that
short.

No valid body is known that reaches it. The row that holds the refusal states
the two readings by hand (`tied_faces::rows::an_open_rim_that_reads_zero_beside_a_crease_is_refused`).
The poses that put a cut 3 to 42 µm from a node
(`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`)
have the short edge elsewhere at the corner and an open rim 2 m long, so they
keep no fact and are not refused.

## Repair shape

Let a crease that closes give the side beside a rim that reads Zero, as a
separate word in the fact, and have the embedding question prove the two
apart along that rim for itself. PR 10175 built that and took it out; its
history has the code.

