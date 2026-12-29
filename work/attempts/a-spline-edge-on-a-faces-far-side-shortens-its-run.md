---
id: a-spline-edge-on-a-faces-far-side-shortens-its-run
kind: issue
title: A spline or spiric edge on the far side of a curved face can still bound how far the face runs from a vertex on the near side
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`star::run::face_run` says how far a face runs along a ray from one of its
vertices, by the first edge the ray meets, seen square to the tangent plane
there. On a curved face the far side is seen through the near one, and an edge
of it is no exit. A line's, a circle's and an ellipse's meeting is one point, and
`face_run` passes it over where the face's normal there is turned more than
square from the vertex's (`crates/topo/src/star/run.rs`, `folded`).

A spline's or a spiric's meeting is a window of its cover (`Ray::meets_window`),
which holds no one point, so it is still met. A run bounded by one is too short,
or not known.

- Too short: a parity reference's side of the next sheet is read over that
  length, and can be in band, so an edge is refused as `LineMaterialUnread`
  where both solids run on.
- Not known: the side is read at the probe's distance, as
  `a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known` says.

An edge of a torus or a spline face is met wherever it is, too: the near side of
such a face can lie in several parts, so which edge ends the run is not told by
the normal alone.

No pose is known that refuses by it. A bore through a loft's curved side with its
mate, turned six ways (2026-12-28), refuses before any run is read, by
`SectionLoopUndecided`, and with a shaft that runs through by
`EdgeCarrierUnsupported`. The circular case was found so: a shaft
flush in a bore, whose union refused at some poses and not at others
(`rest_mate_every_op::full_turn_bore_unions_are_the_closed_form`).

## Done when

A window all of whose points lie on the far side is passed over, with a row: a
wall whose rim is a spline or a spiric arc on the far side of its start.
