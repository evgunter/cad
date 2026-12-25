---
id: an-edge-re-anchored-or-offset-stores-the-view-of-its-loop-and-not-the-loop
kind: issue
title: An edge that a face move carries unchanged or translates stores the clamped view of its loop, and not the loop
status: open
opened: 2026-12-25
priority: P2
---

Found by SCALAR's `scalar/a-views-ends-are-the-loops` while it asked who
stores the end of a loop's view.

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
The other sites were read and not run, and no scalar but `f64` was tried.
