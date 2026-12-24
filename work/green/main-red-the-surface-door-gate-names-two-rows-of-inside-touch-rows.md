---
id: main-red-the-surface-door-gate-names-two-rows-of-inside-touch-rows
kind: issue
title: Main red (slow set): topo's surface-door gate names two reads in inside_touch_rows.rs
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`topo live::tests::the_public_surface_door_is_read_only_outside_the_crate` is
red on a tree whose `crates/topo/src/boolean/inside_touch_rows.rs` is main's at
`340bbeb34`: it names that file, which reads `y.face_surface(face)` twice (its
rows near lines 654 and 668 on main at `f268050575`). A face inside the crate
is read through its view (`live.rs`). The row is on the slow list, so the
per-PR set does not run it.
