---
id: main-red-the-surface-door-gate-finds-the-inside-touch-rows
kind: issue
title: Main red (slow set): live::tests::the_public_surface_door_is_read_only_outside_the_crate finds inside_touch_rows.rs reading face_surface
status: open
opened: 2026-12-24
priority: P1
cost: E
---


`crates/topo/src/live.rs`'s source scan fails: "the public surface door read
inside the crate: crates/topo/src/boolean/inside_touch_rows.rs". That file
calls `y.face_surface(face)` at lines 654 and 668 on main at `9b8bb98f043`.
Inside the crate a face is read through `proven_face(face).surface()`.

The scan is in the slow set, so a pull request runs it only when it edits
topo's source. PR 10478's hosted run failed it, a pull request that does not
touch the file.
