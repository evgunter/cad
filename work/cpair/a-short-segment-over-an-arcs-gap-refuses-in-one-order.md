---
id: a-short-segment-over-an-arcs-gap-refuses-in-one-order
kind: issue
title: A segment that spans an arc's narrow gap with an end on the arc either side refuses in one order: the far end takes the arc's stop into its own meeting
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Found by the differential of PR 10191. **Measured**, `f64`, ε 1e-9. A needless
refusal, and never a wrong answer.

## What is so

A circle of radius 0.875, an arc of it from its start `J` round to 100 ε short
of `J`, and the tangent at `J`, 300 ε long, ending at `J` and running back over
the gap onto the arc. The segment meets the arc's start, crosses the gap, and
lies along the arc from its stop on: two meetings.

`meet(arc, segment)` reads both. `meet(segment, arc)` refuses, on
`curve_pair_meet_stretch`. So it does at a gap of 30 ε for segments of 50 to
1,000 ε, and at 100 ε for 300 and 1,000. At 100 ε with 120 or 150, and with
either gap at a millimetre, where the segment has left the circle, both orders
answer.

Both of the segment's ends read on the arc. `joined_to_ends`
(`crates/geom-brep/src/curve_pair.rs`) starts at the far one, joins the arc's
stop to it and takes the stop off the list. What is left are the segment's two
ends, and the point halfway between them can lie on the arc, so `stretches`
finds two meetings in what looks like one stretch.

Where a step holds a gap, the meeting at the gap's edge already stands for the
stretch before it. Here no step reaches over the gap, since the next meeting is
the segment's other end, and the walk steps only to meetings inside.

Of 60,000 random draws near a tangent, 456 are of this kind. Each refuses in
the same order on main, which answers one meeting in the other order.

## Owed

The walk's last step, from the last meeting joined to the span's other end, is
asked for a gap as the others are. Where it holds one, the meeting at its edge
stands for the stretch.

**Closes when** the segment above reads two meetings in both orders.
