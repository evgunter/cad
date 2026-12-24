---
id: main-red-the-cylinder-face-with-two-vertices-on-one-point-fails-its-triangulation
kind: issue
title: main red (slow set): the pinched cylinder face with two vertices on one point refuses its triangulation
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`sweep::all pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`
(`crates/sweep/tests/pinch_faces_tessellate.rs`, slow set, ε 1e-9) is red
on main in its last case, "Lbot cyl fib4 psi=0.9 seam cp S": a cylinder
less a prism, meshed at δ = 1. The subtraction builds the body, and
`mesh::tessellate` refuses it with `Triangulation { face: 7v5 }`. The face
`7v5` is on the cylinder and its boundary has two vertices on one point.
The case's own comment says the chart lane meshes it at every δ from 1 to
0.05.

Reported by the landing-census lane on 2026-12-24, and before that as one
bullet of `green/four-sweep-slow-rows-are-red-at-f80a820d87-with-no-row`
(red at `f80a820d87`, 2026-12-22). `green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures`
names the same case and says it passes. Not run or diagnosed for this row:
which change turned it, and why the triangulation fails, are not known.

## Beside it

On the gate's branch the same body is refused earlier, before it is meshed:
the embedding question does not read cylinder `7v5` against plane `12v1`
across the ellipse they share (edge `32v1`, `Uncertified`, `Departure`).
That is EMBEDGATE's to free, and freeing it leaves this red.
