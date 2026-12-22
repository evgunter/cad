---
id: a-line-crossing-a-bores-rim-at-a-tied-point-has-no-plane-that-parts-it
kind: issue
title: A line edge crossing a bore's rim at a tied point is refused Departure on a valid body: the rim bends to the line's side, so no plane parts the faces
status: open
opened: 2026-12-22
priority: P2
refs: [the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc]
---

## Finding

A plate with a round bore, and a wedge whose edge passes through the bore's rim circle square to it, at a point inside both, the meeting tied. The body is valid: the two meet at that point alone and part there at first order, and tier 3′'s reading of the sides rests. The question refuses it `Uncertified { shared: Vertex, arm: Departure }`. Row: `record_ties::line_and_arc::a_line_crossing_a_rim_circle_refuses_departure_on_valid_bodies` (`crates/topo/src/record_ties/line_and_arc.rs`, ignored), its case "over the bore".

It is the drum's case (`work/embedgate/the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc.md`) with the rim bent the other way, and that row's fix does not reach it:
- the only plane that could part the faces is the one through the edge and the rim's tangent, since each face's sector holds a whole line of it;
- the rim bends to the wedge's side of that plane, so it does not part them;
- the sphere through the rim has the plate outside it, and the edge, tangent to it at the point, runs outside too.

## Next

A curved separator that holds the edge and bends past the rim would part them: with `n` the plane's normal, `x` the rim's tangent and `Δ` the offset from the point, `n·Δ − c(x·Δ)²` for a `c` over half the rim's bend. It is not built or tried. DESIGN's separators are "a face's own surface, a plane, an edge's curve continued past its end", so whether a chosen quadric is one is a question for Ev before it is built.

I have not looked for a body on main that has this shape.
