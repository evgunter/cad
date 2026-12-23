---
id: the-planar-lanes-end-on-face-reads-the-end-on-the-plane-not-in-the-trim
kind: issue
title: The planar lane's end_on_face reads a span end on the plane, not in the face's trim, so a graze beside it can go unrecorded
status: closed
opened: 2026-12-01
priority: P3
cost: E
closed: 2026-12-21
pr: 9688
---


## Finding

From the GERM U4c review (PR 7818, note n2).

The planar lane's tangency arm (`end_owned_tangencies`,
`crates/topo/src/boolean/reduce.rs:1483-1503`) sets aside a
`Unsettled(Tangency)` window beside an end whose vertex reads on the face.
`end_on_face` asks `vertex_face_side`, which reads the vertex against the
face's plane, not against the face's trim. A vertex on the plane but
outside the trim then owns the window, and the vertex rows, which do read
the trim, may record nothing there: a graze inside the trim beside that
end goes unrecorded.

## What is needed

`end_on_face` reads the end on the face, the trim included (the vertex
rows' own reading), or the arm states why a vertex on the plane outside
the trim cannot sit beside a graze inside it. A row with an end on the
plane just outside the trim and a graze just inside.

## Closed

2026-12-21, by PR 9688 (SPLICE `one-owner-of-an-end`), which deletes the arm this row names: `end_owned_tangencies`, its `end_on_face` and its predicate `bool_plane_end_tangency` are gone. No vertex owns a window beside it any more. A tangency beside an end is `cross`'s answer: the end's meeting where the end rule gives it the end, read through the face's trim by `span_verdict` as every meeting is, and otherwise a window that refuses (`plane_refused`). The plane is never read in place of the trim for it. `planar_lane_rows` holds the touches beside an end that the deleted arm set aside.
