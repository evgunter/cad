---
id: a-boolean-ties-the-two-vertices-of-a-pinch-that-a-split-names-apart
kind: issue
title: At one touch on a bore's rim a split names the pinch's two vertices apart, and a boolean ties them
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Scene

A block x and y from -2 to 2, z from 0 to 1, less a cylinder of radius 0.5 about
the z axis. The plane holds the bottom rim's tangent at azimuth 0.4 and leans 0.3
into the bore. The material on the axis's side is pinched at the touch, so a body
that keeps it holds two vertices there.

| Operation | What the two vertices say of the rim |
|---|---|
| `Split` by the plane | one enters, the other leaves: two names |
| `Subtract` of a big block with that face | `Crossing`, `Outside`, both: one tied name |
| `Intersect` with the block on the other side | `Crossing`, `Inside`, both: one tied name |

Found by the review of PR 11226. The subtract's tie was measured again in that
PR's lane; the intersect's is the review's reading.

## Why

A split reads the crossed edge at each vertex, against that vertex's own part of
the material. A boolean reads the edge whole, against the *other operand's* body,
which has one answer for the point (`names/README.md`, Vertices).

## A corner of the tool on the target's wall

A cut can hold a corner of its tool as two vertices that no edge joins. Both
are that corner (`names/README.md`, Vertices), and where one wall divides them
nothing tells them apart. A block 1..2 × 0..2 × 0..3 less the union of
two prisms, a post with the outline (1,2) (2,1) (3,2) (2,3) from z 2 to 4 and
a slab with the outline (0,1) (1,0) (2,1) (1,2) from z 0 to 3: at (2, 1, 2)
the result has one vertex under the post's foot and one on the slanted side that
post and slab share. A face of the corner reaches each, and both are the
post's corner divided by the block's wall x = 2, one tied name. Until
PR 11356 the second was named as a point of the seam of the wall and the
slanted side, so the two had a name each. In 1,500 random cuts by two or
three such parts, 5 have it (found by the lane of PR 11316).

## The question, for Ev

Whether a boolean parts the two as well. It changes what `Crossing` says, so it is
asked before anyone builds it. For it: a user who cuts by a block and not by a
plane cannot select either vertex. Against it: `Crossing` states a fact of the
edge and the other operand, and which cone of the result a vertex is on is
another fact.

## Done

When Ev has answered, and the page says what a boolean's pinch is named.
