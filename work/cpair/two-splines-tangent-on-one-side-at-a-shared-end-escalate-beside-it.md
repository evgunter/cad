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
  orders. At 1e-6 the same pose stops at `MeetRead::PairGap`.

## An arc that ends on a spline's inside, tangent to it

**Measured** on main `3dbc1d86467`, `f64`, ε 1e-9: the same fault where the
end is one curve's alone. The end lies on the other curve's inside, and what
the walk stops at beside it is read as meetings of its own.

- **On a body's own curves.** A meridian arc of the torus `R = 1.5`, `r = 0.5`
  ends at (1.31887, 0, -1.50352) on the fitted section of a prism's wall with
  that torus, tangent to it: every such section leaves the outer equator along
  the meridian. The walk lists the end and 18 meetings of undecided kind within
  5 µm of it, and two neighbours escalate at `MeetRead::Stretch` with
  [3.6e-11, 4.2e-7]. Its mirror image does the same.
- **Drawn small.** An arc of radius 0.5 that ends at the origin along `x`,
  against the quadratic `y = k·x²` over `[-1, 1]`, for `k` of 0, 0.5, 0.9, 1.5,
  3 and -1, in the arc's plane and turned 0.8 rad out of it about `x`: 12 poses.
- **All 14 poses, the two on the body among them, refuse in both orders of the
  spans**: 23 of the 28 readings at `Stretch`, two at `MeetRead::Window` (`k`
  0.9 in the plane), two at `MeetRead::PairGap` (`k` 1.5 in the plane) and one
  at `SpanRead::EndChord` (the mirror image, its spline first).

**PR 11002** (BOXFINISH, "a meeting that the walk has found answers for its own
stretch") does not answer them. At its head `0c113b35fda` all 28 readings
refuse with main's margins, digit for digit. On a line that starts 0.9 ε off a
spline and crosses it at a milliradian, which that PR says it answers, the same
program answers there and refuses on main.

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

The arc's case refused a donut united with a prism in one operand order
(`a-donut-unites-with-a-prism-in-one-operand-order-only`). The join asked for
that arc when it looked for the piece that holds a ring, and since PR 11206 it
looks from the piece's own boundary. No body known today meets it.
