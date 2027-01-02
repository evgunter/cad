---
id: main-red-a-vertex-confirmed-by-its-trim-refuses-as-a-stale-contact
kind: issue
title: Main red (slow set): a vertex on a curved face, confirmed by its trim, refuses as a stale contact
status: closed
opened: 2026-12-29
priority: P1
cost: E
closed: 2027-01-01
---

`sweep reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` at ε 1e-9 (slow set) fails with "refuses
undecided: StaleContactDeclaration" (`crates/sweep/tests/reach_wall_chord_rows.rs`, line 487). Found by BAND's lane for PR 12267 and
run by it on main with a branch that does not touch the row (2026-12-29): it fails there too. `work/embedwalk` has the row green in its
tables, so the cause is newer than those. The commit was not looked for.

## Done when

The commit is named, and the row passes, or its new answer is shown to be right.

## Closed (GREEN, lane C, PR 12400)

Bisected in release at 1e-9: it turned at **CENSUSREAD PR 11081** (merge
`d0ce4af3fa6`, "a record's meeting is read for its sides"); the merge before
(`3ac759d1da6`) passes. The PR says so on purpose: a stale record is no longer a
tie for the self-touch reading (`forget_unmet`), so the vertex off the NURBS wall is
refused as the stale record alone. Lane B re-blessed the row to that on main in
PR 12404. Nothing traces to NEARPOINT.
