---
id: nurbs-surface-aabb-is-a-second-spelling-of-the-net-cover
kind: issue
title: geom::surfaces::boxes::nurbs_surface_aabb has no production reader and spells the spline carrier's net cover's box a second time
status: closed
opened: 2026-11-08
priority: P4
cost: E
refs: [cover-app-readers, cover-kind-match-gate]
closed: 2026-12-24
---


Found by `cover-app-readers` (2026-11-08).

`crates/geom/src/surfaces/boxes.rs` `nurbs_surface_aabb` boxes a
NURBS surface's control net, with a poison screen
(`net::any_poison`). Since `face_box` moved onto the cover, nothing in
any crate's `src/` calls it. The doc citations of its convex-hull
assumption in `editor-core`'s `mate::reach` and `eval::measure` were
retired in `cover-app-readers`, and `topo/src/census.rs` keeps one
comment naming it. The spline carrier's cover is
`Surface::cover` → `Cover::net`, whose finite screen refuses a net
with poison anywhere, and whose `aabb` is the same box.

Its readers are tests: `geom/tests/surfaces/boxes.rs`,
`geom/tests/net_finiteness.rs` (the poison box never prunes)
and `geom/tests/net_finiteness_interval.rs`, plus the
`geom-core/tests/bounds_census.rs` roster line.

**The fix:** delete the door and its module; re-point the
containment and poison rows at `Surface::cover` (a refusal for a
poisoned net, which a pruning reader turns into `Aabb::poison()`
itself); drop the roster line. `cover-kind-match-gate`'s tree gate
would catch a new reader of it.

## Closed (2026-12-24, `boxes/cover-leftovers`)

The door and its module are deleted, and its rows read `Surface::cover`: a
net that is not finite refuses with `PoisonedNet`, and a finite one's box is
the net's. Three citations above were stale. The screen was
`NurbsSurface::is_finite`, not `net::any_poison`. The `bounds_census.rs`
roster went in `fed844b404f` (it is now a marker on each door and
`scripts/gates/sole-bounds.sh`), so its line went with the door. The comment
in `topo/src/census.rs` was already gone. `Cover::aabb` stands one ulp
outside the net on each side, so the row that asks the exact box reads
`Cover::box_in`.
