---
id: two-side-faces-part-only-along-an-oblique-line-so-a-turned-pair-needs-a-wider-gap
kind: issue
title: Two bodies turned off the axes need a gap of 53 eps to certify apart, against 24 eps lined up: a pair of side faces has only the oblique line between its anchors to part along
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [separation-grants-disjointness-only-along-world-axes]
---

## Measured

Probe run 51928715390 (branch `ciw/probe-apart-a`, main at a5aafe0293,
`f64`, ε = 1e-9, K = 10): two unit blocks, facing faces a gap apart, as
built along x and then turned together 40° about (1,2,3) and 65° about
(2,-1,1). The least gap that certifies, by bisection:

| | as built | either turn |
|---|---|---|
| `SolidSeparation`, two solids of one body | 24.001ε | 53.159ε |
| `Separation`, the prototype itself turned | 24.001ε | 53.159ε |
| `Separation`, only the placements turned | 24.001ε | 24.001ε |

As built, the padded hull boxes miss, which takes both pads, 24ε. Turned,
they meet, and every face pair whose boxes meet must part on its own
(`census/face_pair.rs` `faces_parted`). The turned gap is still what was
asked for: the corners of each facing face lie within 3.2e-7 ε of it from
the other's plane.

No boolean changed: the union gave two solids and the intersection none at
each of nine gaps from 11ε to 40ε, in all three poses.

## Why, by arithmetic and not checked pair by pair

A direction parts two faces where the gap along it, less both pads, is
decided positive: 34ε. The facing faces part along their shared normal at
that. Two side faces, one of each block, have normals that don't point
across the gap, so what is left to them is the line between their anchors
(`separating.rs` `parted_by`). It is oblique, by θ, and the gap along it is
shorter by cos θ. 34 / cos θ is 53.159 at 1/cos² θ = 22/9, which fits such
a pair. The probe counted the pairs left unparted at 40ε (4 of 20 or 21) and
did not print which they are.

If so the threshold depends on the blocks' shape as well as the turn.

With the allowance rule that PR 11431 proposes, about 12ε lined up
against 19ε turned would remain, by the same arithmetic.

## Beside it

`separating.rs` `anchor` calls itself the mean of a face's boundary
vertices. It takes each edge's `he_plus` start, which may be the same
vertex for two edges of a loop, so it can count one twice and miss another.
Read, not run.

## Owed

A direction across the gap for a pair of faces whose own normals give none
(another face's normal of either body is one, and is a direction the two
bodies hold), and a row that two blocks certify at one gap however the pair
is turned.

## The census's check between two solids has it too

`census.rs`, `backstop_face_proximity`, reads the world's axes first and then the
same search. So a drum that stands over a block's top edge, across the block's
side plane, parts from the block's side along the world's vertical where the two
are square to the axes. Turned, the side's normal, the line between the anchors
and the offsets square to the drum's axis are what it has, and none parts them:
the drum's own axis is not proposed. By reading, not measured. A finding there
refuses `validate_pseudomanifold` and a STEP import.
