---
id: a-hole-touching-its-outline-at-one-point-has-no-door
kind: issue
title: a hole touching its face's outline at one point has no body from today's doors
status: open
opened: 2026-12-23
priority: P3
cost: C
refs: [tier3-never-checks-a-planar-loop-is-simple]
---

A hole whose boundary touches its face's outline at one point (a round
through hole tangent to a plate's edge) is a shape today's doors do not
build. Measured by PR 9830's review, with `subtract` on finished bodies:

- a round through hole tangent to a plate's edge refuses
  `CarryRefused { row: Found, refusal: Unread }`, or `EdgeInFace { gap:
  Tangent }` where the tangency is on the plate's `+x` edge;
- a conical pocket whose rim is tangent to the edge refuses
  `CurvedPierceUnsupported`.

So nothing yet asks how such a face is held. If a door comes to build it
as one loop through the touch, the outline's vertex there is collinear
and of valence 2, and the join of maximal edges may take it away; as two
loops, check 9 refuses the ring's contact with its outline
(`crates/topo/src/validate.rs`, `ring_outer_contact`). That gap is
question 2 of PR 9726, which was inferred and not measured, and is not
decided.

Owed when a door builds the shape: the measured body, and question 2
asked with it on its own `[ev]` PR. Until then nothing here is wrong: each
door refuses loudly.
