---
id: two-walls-each-read-past-a-tied-vertex-are-refused-before-the-tie-is-asked
kind: issue
title: Two walls each read past a vertex they share alone are refused as stuck before the tie between their rims is asked, so a valid boss beside a tangent hole is refused
status: review
opened: 2026-12-23
priority: P1
cost: E
---

## Finding

A boss beside a hole, both leaning 0.3 rad and cut by one plane, has two
ellipse rims tangent at one vertex. The two walls share that vertex alone and
leave the plane on opposite sides. The union is valid, and the embedding
question refused it at once: `Uncertified { Vertex, Departure }`.

Each rim runs on through the vertex, so each wall is presented by its rim read
past it. `injective::stuck` types such a face stuck, because the first-order
separators read a past curve only against a partner whose zero is on the
shared cell (`past_read`). Two stuck at one vertex are refused with no split
(`stuck_together`). But the tied-vertex arm (`tied_apart`) reads two past
curves, by the tie tier 3 kept between the rims, and parts these. It was never
asked.

Found by EMBEDGATE's diagnosis of the at-rest gate's "tangent at a vertex"
refusals
(`work/embedgate/fourteen-bodies-refused-where-two-faces-meet-at-one-vertex.md`
on `embedgate/tangent-at-a-vertex`, cause 4), and reproduced on main at
`b7109b6bc4`.

## Fix

`first_order` leaves a pair of past curves with a tie between them to the
tied-vertex arm (`past_at_a_tie`, whose doc gives the argument). The arm is
unchanged: the tie admits the pair and proves nothing. A pair the arm does not
part now splits, where it was refused at the root.

## What it does not reach

- The same rims as two arcs, with a vertex of each at the touch: each wall is
  read by a corner whose straight sides are not the rims (cause 7).
- A rim read on along a second arc of another statement (`RunOn`), which the
  arm does not read (cause 6).
