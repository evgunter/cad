---
id: two-plane-faces-tied-by-a-line-and-an-arc-along-one-tangent-are-parted-by-nothing
kind: issue
title: Two plane faces that meet at one vertex, a line of one and an arc of the other leaving it along one tangent, are parted by no separator
status: open
opened: 2026-12-24
priority: P2
---

## Finding

Two plane faces share one vertex and nothing else. A straight edge of one and an arc of the other leave it along one ray, and tier 3 ties them. The question refuses `Uncertified { shared: Vertex, arm: Departure }`, at every size tried.

**The body.** A block standing over a ledge and a round wall: the block's front is the plane `y = 0`, its underside the plane `z = 0`, bounded by the wall's rim, a circle of radius 2 tangent to `y = 0` at the origin. The front's lower edge and the underside's rim leave the origin along `x`. The two faces are square to each other, so the body is valid there. Seen at ε 1e-9 while building `step-import`'s `ledge_over_a_round_wall`, which has a cone for the underside for this reason. The refused pair was read off the refusal, not traced.

**Why nothing parts them, read off the code.** Neither face's plane does: the front's plane holds the arc's tangent, and the underside's holds the line. A plane between them holds the ray, and the arc leaves it only at second order. The order-two reading off the other face's own carrier (`injective::tangent_at`) is asked where that carrier holds the whole of the other face, as here the front's plane does for the underside; whether it is refused for the tie, the sine or the other end was not traced.

## Next

Trace the pair's exits, then say which reading should take it.
