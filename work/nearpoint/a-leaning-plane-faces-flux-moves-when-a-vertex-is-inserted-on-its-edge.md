---
id: a-leaning-plane-faces-flux-moves-when-a-vertex-is-inserted-on-its-edge
kind: issue
title: A plane face whose record leans off it reads a different flux when a vertex is inserted on one of its edges, because its anchor, the vertex mean, moves
status: closed
opened: 2026-12-19
priority: P2
cost: M
closed: 2026-12-26
---


Found by the review of PR 9529 (`nearpoint/closed-loops`), and measured
there.

A plane face is read through its record at its anchor `a`, the mean of
its vertices' stored points (`[geom-brep.face-anchored.plane]`,
`.anchor`; `planar_face`, `crates/geom-brep/src/props/mod.rs:1163`;
`anchor_points`, `mod.rs:1099`):
`flux = a·A⃗ − ((a − o)·N)(A⃗·N)/(N·N)`. Where the face lies on its
record, `(a − o)·N` is zero for every point of the face, so the reading
does not depend on `a`. Where the record leans off the face, the
record term moves with `a` by `a`'s step times the lean, and inserting
a vertex moves the mean.

Measured: a unit square on `z = 0` read through a record through its
corner `(0, 0, 0)` with normal `(0, −sin θ, cos θ)`, and the same
square with a vertex inserted at `(0.5, 1, 0)`, exactly on its top
edge's carrier. The mean moves from `(0.5, 0.5, 0)` to `(0.5, 0.6, 0)`,
and the flux moves by `0.1·θ` at every lean tried: `1.0e-10` at
θ = 1e-9, `1.0e-7` at 1e-6 and `1.0e-4` at 1e-3. The area does not
move. `.closed` says that inserting a vertex changes no reading; the
re-subdivision row (`a_vertex_inserted_on_a_line_moves_no_reading`,
`mod.rs:1288`) holds only because its face lies on its record, where
the record term is zero.

A cure that keeps the reading at the vertex mean would need the record
term not to depend on the anchor, which it does by construction; a cure
that changes which point the face is read at changes the ratified
anchor clause, which is a question for Ev.
