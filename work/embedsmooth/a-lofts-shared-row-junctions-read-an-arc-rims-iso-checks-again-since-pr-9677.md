---
id: a-lofts-shared-row-junctions-read-an-arc-rims-iso-checks-again-since-pr-9677
kind: issue
title: Since PR 9677 minted a loft's junctions as shared rows, two sweep rows read an arc rim's iso-boundary checks more often than they pinned (a lofted arc wall 2 against 1; the sheath on its blade 56 against 52)
status: open
opened: 2026-12-22
priority: P2
cost: E
---

Found by GREEN lane B on 2026-12-22, sorting `work/green/main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2.md`.

## What

Two sweep rows that count how often an arc rim's iso-boundary checks are read (the `pcurve_iso_boundary` verdicts that answer `Zero`) read more since PR 9677 (`embedsmooth/loft-shared-row`, merge f243c72b6e). PR 9677 mints a loft's wall-to-wall junctions as shared rows of both walls' charts.

- `a_loft_computes_its_walls_in_t::a_lofted_arc_wall_is_a_function_of_the_sections_bulge` (`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs:71`, its pin there, its count at :176 in the row at :86). The build read exactly one rim theorem once more than the loop-winding walk (its one stated rim image's edge certificate). Now two theorems are read once more: 2 against the walk's 1, and 4 against its 3.
- `a_sheath_grafted_on_its_blade::a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim` (`crates/sweep/tests/a_sheath_grafted_on_its_blade.rs:108`, its pin there, its count at :166 in the row at :123). It reads 56 checks where it read 52, in both orders.

Both pass at f2a51e8cb0 (the merge's first parent) and fail at f243c72b6e. Both builds were local, sweep's `all` at opt-level 1, as CI. The nightly shows them green on 12-20 and red on 12-21. GREEN pins both red at every ε (`test_utils::pinned_red::row`, on main's 2 and 56) and they cite this row.

## Why (not traced)

PR 9677 states each strut and interior line rim as a shared row. Its edge certificate, or the pcurve mint's new shared-row schedule (`nurbs_iso_derive`, `crates/topo/src/pcurves/mint.rs`), plausibly reads a neighbouring arc rim's image checks a second time. Which read is new is not traced.

## Fix

Find the new reads. If a shared row's certificate re-derives a check that another reader of the same rim already certified, read it once, as the sheath's history asks ("the rim is certified once, in the reader"). Then lift the lofted arc wall's pin, whose count is still 1 extra. The sheath's pin is lifted: since the interior-loop guard certifies a side that two walls share once, whole, and not the edges along it, the row reads 44, with these 4 extra reads still in it. Restate its count when they go. If the reads are the shared row's own and cannot be shared, say so on the two rows and close this.

Reproduce: `cargo nextest run -p sweep --ignore-default-filter -E 'test(/a_lofted_arc_wall_is_a_function_of_the_sections_bulge|a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim/)'` (passes under the pins; remove them to see 2 and 56).
