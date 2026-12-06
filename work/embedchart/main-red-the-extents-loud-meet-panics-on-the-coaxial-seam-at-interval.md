---
id: main-red-the-extents-loud-meet-panics-on-the-coaxial-seam-at-interval
kind: issue
title: Main red since PR 8266: the extent's loud meet panics at Interval on the coaxial seam (two end readings disjoint by 1.5e-14)
status: closed
closed: 2026-12-05
pr: 8306
priority: P0
cost: E
opened: 2026-12-05
---

## Finding

Reported by the `embedchart/grid-on-line` lane, on main `bbb6b10` (dev
profile, opt-level 1, debug assertions on). Two slow-set rows panic:
`sweep::all a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval`,
and the `Interval` arm of `…::the_coaxial_seam_off_the_grid_refuses_at_its_reflex_vertex`.

The panic is `meet_readings: two readings of one real are disjoint,
[-0.5235987755983028, -0.523598775598293] and
[-0.5235987755983187, -0.5235987755983146]`, raised at
`geom-core` `interval.rs` `meet_readings` ← `clearance::extent_of` ←
`boundary_of` ← `window_of` (`Interval`). The body is the coaxial
seam's `B − A`; the tube A alone also panics through a census door.

PR 8266 made the joint meet loud at `Interval` off any singular set. It
took the lift's convention that two consecutive rows' end enclosures
enclose one chart point, and here they miss each other.

In release the reading is fail-closed: a NaI gives no extent. Brief:
`fix-extent-meet-disjoint.md`.

## 2026-12-05 — closed by PR 8306

`Meet::Loud` became `Meet::Enclosed`: two overlapping end readings are
met as before, and a disjoint pair is not met — the mover keeps its own
end, so the extent there is the unmet hull (main's reading before PR
8266). Review A (single tier) approved: a wider extent only refuses, the
lift reads its corner as the meet of the held values, and the unmet hull
holds every row's own ends. Its MINOR-1 (a disjoint pair of any width is
now silent, so 8266's turn-shift detector is gone) is filed as
`a-disjoint-end-pair-of-any-width-meets-silently-in-the-extent`.
