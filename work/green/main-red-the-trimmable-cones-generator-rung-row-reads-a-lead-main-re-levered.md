---
id: main-red-the-trimmable-cones-generator-rung-row-reads-a-lead-main-re-levered
kind: issue
title: main red: topo's a_trimmable_cones_generator_rung_is_levered_over_its_balls_run fails in the fast set at 1e-9 and 1e-12 since PR 7628 met PR 7661
status: open
opened: 2026-12-01
priority: P0
cost: E
---


Filed by the ONEROUND orchestrator, whose two merges met to make it; the fix is
dispatched (branch `oneround/cone-generator-rung-row`), and this row is here so
that other lanes can attribute the red meanwhile.

**The red.** `topo` `solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`,
in the `ci` profile (so every PR's `test (kernel)` job), at ε = 1e-9 and 1e-12:
"the lead decides over the run, and the crossings read". Seen on main
`c39d8ac2d` by `oneround/conic-pair-readers`' lane on 2026-12-01.

**Why.** The row came with PR 7628 (`oneround/sizes-from-geometry`, merged
01:48Z on 2026-12-01). PR 7661 (`oneround/reach-from-the-read-point`, merged
01:05Z) re-levered the cone lead the row reads: `curve_face::pose::line_cone_read`
levers it at the run's exact reach from the apex's foot where it read the run's
length. Each PR's hosted run was green on a merge ref that lacked the other.

**Not a kernel defect as far as known:** a row's premise met a reviewed change
of lever. The fix re-poses the row over the lever main has, or says what the
row pinned is gone.
