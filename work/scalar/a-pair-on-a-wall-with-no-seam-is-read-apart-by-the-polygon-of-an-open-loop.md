---
id: a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop
kind: issue
title: The chart-region door reads two faces that share an area as apart where a wall with no seam has stepped rims
status: open
opened: 2026-12-25
priority: P0
---


**The wrong answer.** `glued_pair_overlap` and `chart_region_overlap`
(`crates/topo/src/chart_region.rs`) answered `Empty`, a proof that the
two faces share no area, for faces that share one. `loop_uv_polygon`
took each loop's chart points, as its lift places them, and joined the
last to the first. A loop that runs round the surface does not close in
the chart (`Lift::winding` is not zero), so that polygon bounds no region
of the face. Where the rim is level the polygon has no area and the
orientation check refused it (`DegenerateLoop`). Where the rim is stepped
it has one, and the pair was read by it.

**The body.** `topo::test_support::seamless_drum` with a corner cut from
its top and one from its bottom by two subtractions, against a block with
the matching hollow. Both are finished. Over 40 blocks and 32 pairs of
cuts, 688 pairs share an area by construction, and on main at
`9b3929cc23f` they read:

| answer | pairs |
| --- | --- |
| `SeamBranch` | 439 |
| `Empty`, wrong | 137 |
| `DegenerateLoop` | 88 |
| `Escalated` | 21 |
| `TouchingBoundary` | 3 |

No pair that shares nothing read `PositiveArea`.

**What it reached.** `finish` refused a true record of that contact as
`StaleContactDeclaration`, which says that the faces do not touch. The
at-rest census of the two solids refused with and without the record, on
curved faces within reach of each other, so no body was seen to pass a
gate by it. The unions tried built.

**Mended** by a refusal of its own, `ChartRegionError::LoopWinds`, read
from the lift before any polygon is. Rows:
`crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`.
Reading such a wall's region is not built, and is no part of this row.
