---
id: a-meeting-the-pre-pass-puts-on-a-vertex-keeps-the-tangent-of-the-edge-it-was-found-inside
kind: issue
title: A meeting the pre-pass puts on a vertex is stored with the tangent of the edge the boundary pass found it inside
status: open
opened: 2026-12-23
priority: P2
cost: M
---

The boundary pass reads a meeting on a boundary edge by its parameter
there, and the pre-pass places its point on a cell by the band. The two can
name different cells: the pass a place inside an edge, the pre-pass that
edge's vertex, where the place is within the band of the vertex and its
parameter is not read as the end.

The body stores the swept edge's parameter `t` with the tangent of the
*edge's* equation (`geom_brep::curve_pair::Meeting`), at
`reduce::spline_face` (`crates/topo/src/boolean/reduce.rs:4268`) and
`face_reading::on_the_trim` (`crates/topo/src/boolean/face_reading.rs:510`),
and joins it to the *vertex*. The vertex moves as its own inputs say, so
the point `carrier(t)` and the vertex it is joined to can move apart at a
rate that is not small, though their values agree to the band.
`carrier_cross::stored_at` (`crates/topo/src/boolean/carrier_cross.rs:296`)
takes the vertex's equation for a place that a search ended at, so the two
sources differ there.

Read from the code. No body was built that reaches it, and the rate was not
measured.

Settled when a meeting joined to a vertex has the tangent of the foot of
that vertex, with a row at a dual, or it is shown that the two passes cannot
name different cells.
