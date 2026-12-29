---
id: main-red-a-vertex-confirmed-by-its-trim-refuses-as-a-stale-contact
kind: issue
title: Main red (slow set): a vertex on a curved face, confirmed by its trim, refuses as a stale contact
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: E
---

`sweep reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` at ε 1e-9 (slow set) fails with "refuses
undecided: StaleContactDeclaration" (`crates/sweep/tests/reach_wall_chord_rows.rs`, line 487). Found by BAND's lane for PR 12267 and
run by it on main with a branch that does not touch the row (2026-12-29): it fails there too. `work/embedwalk` has the row green in its
tables, so the cause is newer than those. The commit was not looked for.

## Done when

The commit is named, and the row passes, or its new answer is shown to be right.

## Closed 2026-12-29 (CENSUSREAD, `censusread/rim-in-band`)

The commit is PR 11081's merge, `d0ce4af3fa6`. The row hands a swept elbow
a record that ties a vertex to a spline wall that the vertex is not on, and wants
the census to say so. It said it twice before: the record is stale, and the
sides at the vertex are `Curved(Unreadable)`. The second read the vertex in a
link with a wall that it is not on. The gate no longer reads a stale record's
point (`census::inside_edges`, `forget_unmet`), and the stale record alone is the
finding, at the same vertex and wall. No finding of anything true was lost, so the
row holds the one now.
