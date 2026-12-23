---
id: main-red-topos-recourse-roster-lists-spline-composite-root-on-which-its-src-no-longer-decides
kind: issue
title: Main red: topo's recourse roster lists spline_composite_root_on, which nothing in its src decides
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
---

`crates/topo/tests/recourse_roster.rs`'s
`every_decided_name_has_its_door_and_every_site_is_read` (slow set) is red
on main at `05d1cfe40`:

> `spline_composite_root_on` is listed as topo::boolean::BooleanError's,
> but nothing in the crate's src decides it — a stale entry

The name is decided in `geom-brep` (`curve_face/composite/walk.rs`,
`ROOT_ON`), and `topo`'s `boolean/mod.rs` only words its ending. Found by
PR 10069's lane, and seen with every crate's source at main's.

## Closed

`78da75f8eb` (PR 9907) took the entry out of the roster before this row reached main.
