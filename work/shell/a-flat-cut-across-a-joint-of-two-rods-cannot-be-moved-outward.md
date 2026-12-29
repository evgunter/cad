---
id: a-flat-cut-across-a-joint-of-two-rods-cannot-be-moved-outward
kind: issue
title: A flat cut across a joint of two rods cannot be moved outward, since a face move reads a loop edge on its old interval and stores that
status: closed
opened: 2026-12-25
closed: 2026-12-28
priority: P1
refs: [replace-face-writes-a-loop-edges-reading-back-as-its-stored-carrier]
branch: shell/reanchor-on-the-loop
pr: 12060
cost: M
---

Found by SCALAR's `scalar/a-views-ends-are-the-loops` while it asked who
stores the end of a loop's view.

Join two rods at a right angle, cut the joint flat, and push the flat face out
by a centimetre: the kernel refuses, at every size of the move, though the
curve of the joint goes on past the cut (measured below). Pushed in, the face
moves, and the edge then stores only the stretch that it had, so a later push
back out past it refuses too.

An edge on a closed spline loop stores the whole loop (`Curve3::Periodic`),
and its readers read the loop's clamped view over the edge's own interval.
`EdgeCurve::carrier` answers that view, and `EdgeCurve::stored_carrier` the
loop. These sites write `carrier()` into the edge's new `EdgeCurveSpec`, so
afterwards the edge stores a net clamped to its old interval:

- `crates/topo/src/replace_face.rs`, `plan_reanchors`: a neighbour's edge
  whose end a face move slides. **The one that matters**: an end that slides
  past the old interval refuses, though the loop has a curve there (measured
  below).
- `crates/topo/src/offset_axial.rs`, the `held` arm: an edge whose two charts
  stay, its window read again.
- `crates/topo/src/replace_face.rs`, the moved edge's `old_carrier`, translated
  by `transport_curve`, and `crates/topo/src/offset_together.rs`'s seam arm
  (`translate_curve`). The interval is kept, so the translated view covers it.
- `crates/topo/src/shell.rs`, `along`: a new edge on a stretch of the open
  face's seam, at that seam's `carrier()`.

`IntersectionDraft::of` (`crates/geom-brep/src/certify.rs`) also takes
`carrier()`, and a draft that keeps the edge's carrier hands back only its
description, so no view is stored there. `transform`, `mirror`, `combine`,
`merge_faces`, `session_box` and `seqgen` carry `stored_carrier()`.

**None takes the view on purpose**: no comment at any of them says so, and the
translating ones would translate a loop as well (`translate_curve` maps one).
What is lost besides room to slide: two edges of one loop no longer share a
carrier, so a join of the two reads two curves, and a certificate of the whole
loop (`geom_brep::LocusCertificate`) no longer covers the edge.

## Measured, 2026-12-25: a false refusal, and no wrong body

A rod of radius 1 along `z`, united with one of radius 0.5 along `x`, split by
the plane `y = 0.1`; then `replace_face_offset` on the flat face, which slides
both ends of the rim's arc along the loop (`f64`, ε = 1e-9, both halves).

| flat face moved | answer |
|---|---|
| outward 0.01, 0.05, 0.15, 0.3 | `ReanchorPastCarrierEnd`, its gap the whole move |
| outward 3ε | `Escalated` at `VertexAgreement`, in the band |
| outward ε/2 | accepted at the view's end knot, 5.0e-10 from the vertex; `finish` passes |
| inward 0.01, 0.05, 0.15, 0.3 | accepted; `finish` passes; the edge stores the net on its old interval |

After an inward move the arc is within 1.1e-11 of both walls at 401 samples.
The push back out after an inward move was read off the stored interval and not
run. Nor were the other sites, `replace_faces_offset` on more than one face, a
move that carries the end past a whole turn, or any scalar but `f64`.

## What a fix meets

SECTARMS' `replace-face-writes-a-loop-edges-reading-back-as-its-stored-carrier`
found `replace_face`'s site in November and says why it was not switched in
place: the plan's readers (`read_ends`, `plan_reanchors`, `solve_corners`) take
a spline's foot on `Curve3::Nurbs`, and refuse `NurbsLaneUnsupported` on a
`Curve3::Periodic`. So the plan has to keep the loop and its span while its
readers read a view, and for an outward move that view has to be wider than the
edge. It also names what storing the net costs besides: `edge_join::crease_at`
reads its clamped ends as creases. A fix here closes that row.

## Closed, 2026-12-28 (PR 12060)

Every site above is stated on `EdgeCurve::stored_carrier()`, and
`EdgeCurve::carrier_as_read`, by which a door could store what a reader reads,
is gone. A corner on a loop is a root found round it from the end's old place,
so an outward move is served, and one with no place on the loop refuses. PR
12060 has the counts over a family of joints. What stays is a copy of the
curve for each edge that a moved face carries with it, as on every other
curve: `work/leafrecord/an-offset-and-a-blend-state-one-curve-once-for-each-edge.md`.
