---
id: the-planar-lanes-end-on-face-reads-the-end-on-the-plane-not-in-the-trim
kind: issue
title: The planar lane's end_on_face reads a span end on the plane, not in the face's trim, so a graze beside it can go unrecorded
status: open
opened: 2026-12-01
priority: P3
cost: E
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
