---
id: a-lune-whose-carriers-have-no-closed-form-distance-is-read-at-its-vertex
kind: issue
title: A lune whose carriers have no closed-form distance is read at its vertex, four times too wide
status: open
opened: 2026-12-05
priority: P3
cost: M
refs: [tier-3s-tie-reads-a-lunes-width-four-times-too-wide-so-a-union-keeps-an-in-band-lune, a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner]
---

Filed 2026-12-05 by the EMBEDCORNER lune-width lane.

## Finding

Tier 3 reads a pair of edges that meet again at their far ends, a lune or
a lens, at its width: the height of one edge's span off the other's
carrier (`geom_brep::span_height::span_height`, called from
`topo::tied_vertex`'s `lune`). That reading covers a span on a line, a
circle or an ellipse off a carrier that is a line or a circle, the
carriers whose point distance is exact in closed form. Every other pair
returns `None` (an ellipse, a spiric or a spline as the carrier both ways
round, or a spline span). Such a pair falls through to the vertex reading
(`tied`, `read_tie`), which levers the sine and the parting at the arm, the
whole shorter edge. For a lune whose sides part at a constant rate, that
reads its width four times too wide (`2d²` for `d²/2`), so a lune of
two ellipses or two splines that is in band can pass tier 3.

## What a fix needs

The span's lower bound already reads on any carrier with a
`Curve3::clearance`. The upper bound needs the carrier's distance from
above at the span's ends, and the carrier's bulge over the chord between
its feet. On an ellipse that bulge is the sagitta of `a/b²` at the
carrier's arc between them, and that arc needs the feet's parameters
(`Curve3::foot`'s polished foot certifies none).

## Not measured

Whether any body in the suites reaches the fallback: the lane did not
instrument for it.
