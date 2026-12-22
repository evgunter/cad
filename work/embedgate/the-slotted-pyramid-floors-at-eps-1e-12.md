---
id: the-slotted-pyramid-floors-at-eps-1e-12
kind: issue
title: Main's slotted pyramid is refused at ε = 1e-12: the walk reaches the depth floor on pairs other than the needle's
status: dispatched
opened: 2026-12-22
priority: P2
cost: E
branch: embedgate/pyramid-1e-12
---

## Finding

Main's slotted pyramid
(`topo clearance::vertex_alone_rows::a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier`)
is certified by the at-rest gate's whole-body ask at the default ε, 1e-9
and 1e-6, but refused at 1e-12: the walk reaches the depth floor, and the
floor reads as `EmbeddingUncertified` (about 50 s, local, CI's build
settings). The row allows the refusal at that leg and holds it to the
uncertified finding, never told it crosses.

The needle's corner, the default ε's cause
(`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`),
is not where this leg ends: a probe on `first_order` (2026-12-22) saw the
walk floor on other pairs before the needle's corner was asked, a
finding at the pair 4v1 × 8v1 among them. Which pair floors first, and
why it is not parted, is not read.

The slot is ten bands half-width at every leg, so at 1e-12 it is far
narrower against the chart axes' rounding than at the default; whether
the same in-plane width is what this pair cannot part under is the first
thing to read.
