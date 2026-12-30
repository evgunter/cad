---
id: a-sliver-at-the-floor-beside-an-end-on-a-walls-side-reaches-no-end
kind: issue
title: A box beside an edge's end on a spline wall's side comes to the floor a sliver, reaches no end's box, and refuses
status: closed
opened: 2026-12-30
closed: 2026-12-30
priority: P1
cost: E
branch: splice/floor-box-reaches-the-end
refs: [a-meeting-on-an-open-spline-charts-edge-is-not-isolated, two-crossing-lofts-refuse-every-boolean]
---

## Seen

Two lofts through triangles, corner radii 1, 1.3 and 1 at `z` 0, ½ and 1, whose
corner edges cross at `z` 0.2 and 0.8, one turned 0.9 rad from facing the other,
refuse every Boolean `SplineCrossingUnsettled { why: Floor }` at ε 1e-6. Crossed
at 0.252 and turned 0.903 they do so at 1e-9.

## Why

The corner edge is already split at both crossings, so both ends of the span
that is read stand on the side of the other's walls. The box that refuses lies
beside such an end (`crates/geom-brep/src/curve_face/spline_face.rs`). It was cut
where the residual bends most, and comes to the floor a sliver: 1.5e-5 along `v`,
seven of its own sides from the end. At the floor a box is grown by at most four
of its own sides, so no grown box holds the end, and none accounts for it.

## The cure

At the floor a box is tried again with each side as long, in metres, as its
longest (`Cell::evened`). It is only tried: it settles by the end's bound or by
the test for one solution, each read over the whole of it.

Of 768 spans of this shape at each ε (heights 0.028 to 0.448, turns 0 to 0.99
rad, both walls), 72 that refused now read clear, 30 at 1e-9 and 42 at 1e-6, and
none that read clear refuses. 14 still refuse, in the poses where the wall runs
nearly in the edge's own plane or the two crossings nearly meet.

On bodies, eighty poses with the second loft raised (union and intersection): 28
refused at this reading, and 11 do. Those run nearly in the wall and seem to cross
it again: `an-edge-that-runs-nearly-in-a-spline-wall-and-crosses-it-again-refuses`.

What the pair refuses next is the two walls' own section, for a crossing on a side
of each at once: stop 4 of `two-crossing-lofts-refuse-every-boolean`.
