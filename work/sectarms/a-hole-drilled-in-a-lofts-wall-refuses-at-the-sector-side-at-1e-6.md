---
id: a-hole-drilled-in-a-lofts-wall-refuses-at-the-sector-side-at-1e-6
kind: issue
title: Half the holes drilled in a loft's or sweep's wall at ε 1e-6 refuse at the sector side
status: open
opened: 2026-12-27
priority: P1
cost: H
---

Found by IMPORTGATE's draw of holes in spline walls (PR 11743, 2026-12-27).
The draw takes a loft or a sweep of 0.05 to 2 m and cuts one straight,
countersunk or rounded drill, or cuts or unites a ball: through one wall or
several, over the edge between two, and at a small angle. The Boolean's own
answer, before any export:

| ε | drawn | refused | `PierceCurvature` | `CurvedSectorSideUnsupported` | other |
|---|---|---|---|---|---|
| 1e-9 | 60 | 9 | 3 | 1 | 5 |
| 1e-6 | 38 | 20 | 14 | 4 | 2 |
| 1.37e-12 | 22 | 3 | 0 | 0 | 3 |

At 1e-6 the margins of the `PierceCurvature` refusals (`topo::BoundSideRead::SectorSideCurved`)
are 1.6e-6 to 9.8e-6 m where a number is read, inside the band (1e-6, 1e-5),
and otherwise a bound from 3e-7 m to infinity at a point. The four at
`CurvedSectorSideUnsupported` read 1.5e-7 and 6.1e-7 m where looked at, a
decided Zero.

The other refusals, one each: `RingIslandUnread` on a spline wall (three),
`GermSectionUnbuilt` with `Winds(Unseparated)` on a spline wall against a
cylinder and against a cone, `EdgeInFace` with `CarrierUnread`,
`SectionLoopUndecided`, `EdgeUndescribed` with `Unplaced`, and two bodies that did not
finish at a `SliverDihedral`, one of them the loft itself.

Nothing here is traced. `two-spline-walls-a-hair-off-smooth-at-a-rim-refuse-at-the-sector-side`
and `work/splice/a-swept-caps-corner-leaving-a-cylinder-escalates-pierce-curvature-at-m6-size.md`
refuse at the same reading, on other bodies.

The generators are `wall_holes`, `wall_holes_at_an_edge`,
`wall_holes_at_a_small_angle` and `wall_balls` in the draw's probe. It is not
committed: the drills are cylinders, cones and quarter-torus mouths of 0.02 to
0.15 of the part's size.

## Done when

The refusals above are traced to their causes, and a hole of ordinary size in a
loft's wall is cut at ε 1e-6, or refuses with a reason that its size gives.
