---
id: main-red-three-sweep-sliver-and-section-end-rows-at-1e-12-at-5de68847c
kind: issue
title: Main red at 5de68847c: three sweep rows fail at eps 1e-12 (the rim-vertex sliver's floor, the turned sliver's finish, a section end's own rounding)
status: open
opened: 2026-12-14
priority: P2
---

Found by SCALAR's `the-fitted-chart-image-enters-at-its-door` lane (PR 9209): hosted `test (kernel)` on the PR's merge of main ran these at ε = 1e-12, and each fails the same way, message for message, on a clean worktree of `origin/main` at `5de68847c` (`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep`). The nightly at `f44fabb512` (2026-12-13) does not list them, so a merge between the two moved them.

- `sweep` `a_cylinder_split_just_off_its_rim_vertex::at_1e_12_the_sliver_builds_and_its_wall_stops_at_its_floor` (`crates/sweep/tests/a_cylinder_split_just_off_its_rim_vertex.rs:117`): at `d = 1e-9` the sliver reads `[Met, Met]` where the row pins `[Floor, Met]`.
- `sweep` `a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume` (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs:96`): the turned body is not finished, `EdgeCertification { AnalyticRung3(KernelLimit { operand: Cylinder, bound: 1.2e-12 }) }` on one edge.
- `sweep` `section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation` (`crates/sweep/tests/section_end_poses.rs:587`): pose `(0.95, 2, 0.0001, 0.5)`, pinned to escalate `pcurve_map_residual` in `(1.7e-12, 1.9e-12)`, ends `Join(SectionUnresolved { EndpointStart, carrier_endpoint_start, 1.82e-12 })`.

Not bisected.
