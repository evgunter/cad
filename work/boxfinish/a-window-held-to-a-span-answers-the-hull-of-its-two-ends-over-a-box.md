---
id: a-window-held-to-a-span-answers-the-hull-of-its-two-ends-over-a-box
kind: issue
title: A crossing left open at an edge's end is handed on over the whole edge, since the clip to the span picks an end by a sign that is open over a box, so a ray test cannot tell the crossing is off its path
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: E
---

A crossing the band cannot place at an edge's end is a window about it, a reach of
the band wider (`curve_face::widened`), held to the edge's span (`on_span`). Where
the window only touched the span, the clip answered a reach of the end it touched,
and chose that end by the sign of where the window stood. Over a box astride the
end the sign is open, and `select_le_zero` answers the hull of its two sides: from
the one end to the other, the whole edge.

**Found by** a disc standing on another of its radius and turned, 0.7 rad, with the
prototype rule of
`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`
and one witness for a shared run. The seam vertex `(1, 0, 1)` of the lower disc is
asked against the half wall of the upper that does not hold it. Every ruling path
from it meets the rim's other crossing, at `(-1, 0, 1)`, open since the rim was split
there. It is 2 m off the path and known to about 1e-3 rad, and its window ran the
whole arc, so its side of the leg read `[-2.2, 0.43]` and no path answered.

**Cured** by a clip that chooses nothing (`curve_face::held_to`): the low side at most
a reach short of the span's stop, the high side at least a reach past its start,
both inside the span. With it no ray walk is lost on that union at ±1e-4, ±1e-3 and
±1e-2. What then stops the union is
`a-rims-sweep-is-read-back-against-its-ends-so-over-a-box-its-whole-turn-stays-open`.
