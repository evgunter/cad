---
id: two-faces-that-do-not-meet-a-slot-of-one-to-two-bands-apart-are-refused-by-budget
kind: issue
title: two faces that do not meet, across a gap of one to two bands beside a trim, are not cleared by the walk's distance
status: closed
closed: 2026-12-20
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

Found by a designer reading placement for the fork on what the
boundary-part reading asks (2026-12-06); **read, not run**: no body is
built, and the verdict below is predicted from the code.

`cell_region_lifted` decides a cell of a face's chart outside its trim
only when the cell's ball clears every boundary edge and vertex by the
band (`crates/topo/src/cell_region.rs:269`,
`decide(row, Margin::of(distance - self.reach), band)`, only `Positive`
clears). Surface up to one band outside a face's edge is therefore never
dropped, and the walk's distance between two faces is then asked against
the band again (`crates/topo/src/clearance.rs:3708`). Two faces that do
not meet and are more than one band apart, but less than about two,
where the gap is measured past one face's edge over its surface
continued, can not be cleared: the bound from below sticks at gap minus
one band. The predicted case is two coplanar faces across a slot 15 nm
wide: valid by `[topology.tiers]` (more than the band apart), refused by
budget.

This is the same window the boundary-part prototype measured between
two faces that share an edge (`work/embed/log.md`, 2026-12-06 08:10Z,
"the fringe window is (10ε, 20ε]"), on the reader that already exists on
main.

## What to do

Build the slot (two coplanar plane faces of one body, edges parallel,
1.5 bands apart) and read main's verdict before anything else. What
replaces the bound is being decided for the boundary-part reading (the
fork above); this row takes the same answer on the walk's arm, and
closes with a row that pins the slot's verdict.

## Measured (2026-12-20, placement-at-certified-error lane)

**The prediction is refuted.** The slot was built: a block `[0, 3] × [0, 1] × [0, 1]` with a slot `1.5·K·ε` wide and half deep cut down its top. Every face is a plane and every edge is its faces' intersection. Two pairs were read through `clearance::embedded` at ε `1e-9` (band `1e-8`, slot `1.5e-8`), on main `3cee88e99a` and with PR 9642's placement mend:
- the two coplanar top faces, `w` apart across the slot;
- the slot's two walls, `w` apart.

Both read **`Embedded` on main as on the mend**. The walk's distance is not stuck at the gap less a band: readings beside placement already clear it. The predicted bound from below, a cell's ball cleared of the trim only past one band, is not the reading that settles these pairs.

The row closes on that measurement. The fixture was not kept as a row, since it pins nothing the mend changes (its verdict is the same with the mend off).
