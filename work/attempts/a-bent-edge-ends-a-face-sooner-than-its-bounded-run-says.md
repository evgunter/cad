---
id: a-bent-edge-ends-a-face-sooner-than-its-bounded-run-says
kind: issue
title: Where a face touches itself at a point, its bounded run does not count a bent edge that leaves the point
status: open
opened: 2026-12-29
priority: P3
---

Where a face touches itself at a point and a corner's divider lies where the face
is not, or along the tangent of a bent edge, `star::run::bounded_run`
(`crates/topo/src/star/run.rs`) bounds the face's run from below by its nearest edge
that has no end at the point. A bent edge that leaves the point is not counted: at
an angle `φ` off its tangent, on the side that it bends to, a circle of radius `R`
ends the face at `2 R sin φ`, which can be less.

A tie of two sheets could then be read past where the face runs. Before, such a
sheet had no run at all and was read at the probe's own distance, so this is no
worse than it was, and no wrong class is known. The poses with bent edges in
`crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs`, turned 60 ways,
answer as they do square.

## Done when

The bound counts the edges that leave the point, or a row shows that no reference
is drawn so near an edge's tangent.
