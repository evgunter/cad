---
id: a-lofts-shared-row-junctions-read-an-arc-rims-iso-checks-again-since-pr-9677
kind: issue
title: Since PR 9677 minted a loft's junctions as shared rows, two sweep rows read an arc rim's iso-boundary checks more often than they pinned (a lofted arc wall 2 against 1; the sheath on its blade 56 against 52)
status: dispatched
opened: 2026-12-22
priority: P2
cost: E
branch: embedsmooth/sheath-count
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

Find the new reads. If a shared row's certificate re-derives a check that another reader of the same rim already certified, read it once, as the sheath's history asks ("the rim is certified once, in the reader"). Then lift the two pins, whose counts are still 1 extra and 52. If the reads are the shared row's own and cannot be shared, say so on the two rows and close this.

Reproduce: `cargo nextest run -p sweep --ignore-default-filter -E 'test(/a_lofted_arc_wall_is_a_function_of_the_sections_bulge|a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim/)'` (passes under the pins; remove them to see 2 and 56).

## 2026-12-25: the arc wall's row is answered, the sheath's is left

The two extra reads of `a_lofted_arc_wall_is_a_function_of_the_sections_bulge` are the arc wall's two struts. A strut is stated as the shared row of both walls that it parts, so its edge's certificate checks its image on each of them. Counted over the whole loft: walking the four walls' loops reads 22 iso-boundary `Zero`s (10 on the arc's wall and 4 on each flat one), the build reads 30, and the eight more are four struts times two images. Before PR 9677 a strut was one wall's image. The reads are the shared row's own, one a wall, and no check is read twice. The arc rims' weight margin is read as often by the build as by the walk.

So the row asks for that count and its pin is gone. It counts reads and not theorems: since PR 11061 a gap is metered by the wall's stretch as a bound, a new unknown at each read, and one check read twice no longer has one node. The counts are the same before that PR (30 and 10) and after it.

Left here: the sheath's 56 against 52.

The sheath's row reads 40 on main at `b1937ce5c9` (2026-12-25, ATREST's PR 10814, which reads the same), under both the pin's 56 and the 52 that it asserts, so its pin is red. Which reads went is not traced.

2026-12-25 (LATHE): the sheath on its blade now reads 40 checks, not 56, so its pin (56 against 52) fails: the same at c1fc8c4d34, 5d48996db2 and b0cdf9520a. Not bisected. Which 16 checks are gone, and whether another reader still makes them, was not looked at: that comes before the count is pinned again.
