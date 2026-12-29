---
id: main-red-a-vertex-confirmed-by-its-trim-refuses-as-a-stale-contact
kind: issue
title: Main red (slow set): a vertex on a curved face, confirmed by its trim, refuses as a stale contact
status: open
opened: 2026-12-29
priority: P1
cost: E
---

`sweep reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` at ε 1e-9 (slow set) fails with "refuses
undecided: StaleContactDeclaration" (`crates/sweep/tests/reach_wall_chord_rows.rs`, line 487). Found by BAND's lane for PR 12267 and
run by it on main with a branch that does not touch the row (2026-12-29): it fails there too. `work/embedwalk` has the row green in its
tables, so the cause is newer than those. The commit was not looked for.

## Done when

The commit is named, and the row passes, or its new answer is shown to be right.
