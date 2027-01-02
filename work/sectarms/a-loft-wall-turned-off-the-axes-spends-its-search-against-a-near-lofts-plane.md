---
id: a-loft-wall-turned-off-the-axes-spends-its-search-against-a-near-lofts-plane
kind: issue
title: A union of two near lofts turned together spends its section search on a wall against the other loft's plane, where as drawn it builds
status: closed
opened: 2026-12-29
priority: P0
cost: M
refs: [a-spline-pair-turned-off-the-axes-runs-out-of-search-cells, a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart]
closed: 2026-12-29
---

The poses are *slid* and *past* of
`work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`,
both bodies turned together about the line through the origin along
`(0.3, −0.5, 0.81)`. The refusal is typed, in both orders, and nothing wrong
is built.

## Seen

*Slid* at `d` 1e-3, ε 1e-9: the section search
(`crates/geom-brep/src/ssi/exhaust.rs`, `sweep`; the count is
`section_search_cells`, of 200,000) of one wall against the other's plane.

| turned by | answer | the most cells one search takes |
|---|---|---|
| nothing | unites, both orders | 691 |
| 0.7 rad | unites, both orders | 515 |
| 2 rad | `GermSectionUnbuilt`, `Nurbs` × `Plane`, both orders, after 10 s | 200,000, spent |

Turned by 2 rad, *slid* and *past* both refuse `GermSectionUnbuilt` at every
`d` tried past the band: 1e-7 to 1e-3 at ε 1e-9, 1e-4 and 1e-3 at 1e-6, and
5e-11 to 1e-3 at 1.37e-12 (*slid* at 5e-11 in the one order that finished in a
minute). *Short* does not refuse there. The refusal is older
than the edge walk's reading along a direction: the walk before it let *slid*
through at 1e-3 at ε 1e-9, and it refused the same.

The refusal comes and goes with the frame, as the row on two spline walls
turned off the axes says of that pair, whose cure reads a wall in a frame of
its own. That cure takes its frames off two charts, and a plane has none.

## Cause

One side of the wall lies on the plane. The boundary pass asks how steeply the
wall leaves the plane over a strip beside that side
(`crates/geom-brep/src/ssi/boundary.rs`, `side_region`), and read the slope off
the box of the wall's derivative on the world's axes. That box also holds what
the derivative does along the plane, which over a loft's wall runs both ways.
On *slid* at 1e-3, turned 2 rad, a slope of −1 read −2.07 to 0.07. So no strip
was taken, and the pass went on to look for the roots of a side that is on the
plane from end to end: no cell of it is ever excluded.

## Cure

The slope is read in the plane's own frame, as it is against every curved
partner, and there it is −1 to 2e-14. Rows:
`a_walls_slope_across_a_plane_does_not_widen_with_the_turn`,
`a_side_near_a_plane_reads_alike_however_the_pair_is_turned`
(`crates/geom-brep/src/ssi/implicit_chart.rs`) and
`crates/sweep/tests/a_loft_set_a_small_gap_off_another_unites_with_it.rs`. The
other readings against a plane stay on the world's axes:
`work/sectarms/a-chart-constant-across-a-plane-loses-its-refusals-name-in-the-planes-frame.md`.

## Done when

Each pose has one answer however the two bodies are turned together.
