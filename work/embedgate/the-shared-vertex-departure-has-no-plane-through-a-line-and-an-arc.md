---
id: the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc
kind: issue
title: The question refuses Departure at a tied point where a line edge crosses a rim circle: the shared-vertex departure has no separator through a line and an arc
status: closed
opened: 2026-12-17
priority: P1
closed: 2026-12-24
---

## Finding

With the circle cut (`embedgate/circle-cut`), a line edge crossing a drum's rim circle square to it, at a point inside both, is tied and cut on all four faces (`record_ties::crossing_wedge`: the unit drum and a wedge whose edge runs `(0, −1.5 + u, 0.5 + u)` through `(0, −1, 1)`, its material about `(0, −1, 1)` off it). The body is valid: the drum and the wedge meet at that point alone, and part at first order.

The question refuses it: `Refused(Uncertified { a: 3v1, b: 5v1, shared: Vertex(<the meeting's key>), arm: Departure })`. The faces are the drum's top (a plane, whose rim at the point is two arc pieces) and a wedge face (whose rim there is two line pieces).

**A separator exists.** It is the plane through the point spanned by the wedge's line and the circle's tangent `x`, normal `(0, −1, 1)`. The top lies on one side, `n·Δ = −x²/2 < 0` off the point, and the wedge face on the other.

**The departure does not build it.** At a shared vertex, `injective::planes_through` (`crates/topo/src/injective.rs:21072`) builds a plane through two line edges (`n = d × e`), or a conic's own plane (`conic`). It has no case for a line and an arc through the vertex. A plane through the line and the arc's tangent would list the line and the vertex, and the arc leaves it only to second order, which `sign_on` must be shown to read at the vertex.

## Next

Spec a line-and-arc arm for `planes_through` at a shared vertex: the plane through the line and the arc's tangent there, listing the line's piece and the vertex, with the arc's second-order departure read by the arc's curvature. Then pin `crossing_wedge` `Embedded` (`record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_refused_typed_at_the_shared_vertex`, where it is the known refusal today).

## Closed (2026-12-24)

The question answers `Embedded` for the body above, which is right by hand (the doc of `record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_embedded`). No plane through a line and an arc was built. Traced: the drum's top is read as one side that runs on through the tied point, and `planes_through` offers it a sphere through the rim's circle, centred on the circle's axis and leaned at the point. The top lies inside that sphere and the wedge's face outside it. Which merge made this body reach that reading was not traced; it does at 3e0af148fe. Wedges leaning into the drum by 2e-11 m to 0.2 m refuse or read `Crosses` at 1e-9, 1e-6 and 1e-12.
