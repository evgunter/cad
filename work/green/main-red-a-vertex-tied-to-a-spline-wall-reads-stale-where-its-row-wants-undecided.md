---
id: main-red-a-vertex-tied-to-a-spline-wall-reads-stale-where-its-row-wants-undecided
kind: issue
title: Main red: a vertex that a record ties to a spline wall it stands off reads stale, where its row pins an undecided crossing
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`sweep::all reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim`
(slow set) fails on main 831cb8dc2bc at ε 1e-9, at its last assertion
(`crates/sweep/tests/reach_wall_chord_rows.rs`):

```
the vertex the record ties to the NURBS wall refuses undecided:
[StaleContactDeclaration { declaration: VertexOnFace { .. } }]
```

The row wants `BoundaryCrossesItselfUndecided { why: Curved(Unreadable) }` beside
it. The record is false (the vertex stands off the wall), and it is named; what is
gone is the second finding, that a crossing was left undecided. Likely the wall is
read now, and the row should say so. Read, not bisected.
