---
id: two-splines-tangent-on-one-side-at-a-shared-end-escalate-beside-it
kind: issue
title: Two splines that share an end and leave it on one side, tangent, escalate beside the end: the walk reads the pieces there as strangers
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the lane on stacked lofts (SECTARMS), beside its fix to the
polish of two curves that run on into each other.

## What

The walk (`crates/geom-brep/src/curve_pair/walk.rs`) reads each span's
ends first, and so finds a shared vertex. It then bisects as if it had
not: the pieces beside that vertex clear of nothing, stop at the tangency
floor and are polished as a pair of strangers.

Where the two curves run on into each other, the polish reaches the vertex
and the pair reads as its meeting. Where both leave the vertex **on one
side, along one tangent**, they part only as the square of the distance
from it. The polished pair stands where their gap leaves the band, and the
window there bounds nothing.

Traced at ε 1e-9 on the corner edges of two lofts, the inner one
(half-widths 1, 1.14, 1 at z = 0.3, 0.65, 1) tangent to the outer one's
walls (1, 1.2, 1 at z = 0, 0.5, 1) at their common top rim:

- the pair is at parameters 0.99975 and 0.99982, 2e-4 from the shared end;
- its gap is 1.02e-8, just past the band's escalation;
- the window has floor −∞ and reach ∞, on neither side past its span;
- so `Escalated{MeetRead::Window}`, and the boolean says
  `CurvedPierceEscalated{BoundaryMeeting}`, for all three operations in both
  orders. At 1e-6 the same pose stops at `PairWalkRead::PairGap`.

## What would answer it

The meeting at the shared end is known, so what is left to decide is
whether the two meet **elsewhere**. On the pieces beside the end, the gap
grows from it by the tangents' angle and the curvatures' difference, and
where that growth is bounded below there is no other meeting there. Such
pieces could be cleared by that argument, with no polish. The same argument
covers the curves that run on into each other, whatever the polish does.

A tangency whose curvatures agree as well parts later still, and stays a
refusal.

## Reach

Seen on a cup with a knife rim (a loft less a tangent inner one). Nobody
has looked for an everyday shape that meets it; one would raise the
priority.
