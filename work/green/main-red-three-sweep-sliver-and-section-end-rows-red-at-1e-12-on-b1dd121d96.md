---
id: main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96
kind: issue
title: Main red at 1e-12: two sliver rows and a section-end row fail on a clean main at b1dd121d96, their filed rows closed
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Found by BOXFINISH's approx-slot lane (PR 9197). Hosted CI run 49179770283 failed its `test (kernel)` job on three `sweep` rows at ε = 1e-12. The lane ran them on a clean `origin/main` worktree at `b1dd121d96` and saw all three fail there in the same way, so they are main's red, not the PR's.

## The rows

- `a_cylinder_split_just_off_its_rim_vertex::at_1e_12_the_sliver_builds_and_its_wall_stops_at_its_floor`
- `a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume`
- `section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation`

## The rows that held them, now closed

- The two sliver rows: `work/atrest/the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides.md`.
- The section-end row: `work/onecopy/main-red-a-section-ends-own-rounding-escalates-at-1e-12-after-angle-reads.md`.

Related open rows, not checked against these payloads:

- `work/quad/a-cylinder-split-just-off-its-rim-vertex-exhausts-the-volume-quadrature-at-rest.md`;
- `work/charttail/an-unresolved-section-carrier-refuses-downstream-untyped-at-1e-12.md`;
- `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`.

## What to do

Bisect each row on main from the merge that closed its holding row, read its payload, and either re-home it on an open row or fix it.

## Seen again, 2026-12-14 (SCALAR, PR 9209)

The same three rows fail on PR 9209's hosted `test (kernel)` at ε = 1e-12 (runs 49181516753, 49185368417, 49194312161), and on a clean `origin/main` worktree at `5de68847c` (`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep`), with messages byte-identical to the PR's. The payloads there:

- `at_1e_12_the_sliver_builds_and_its_wall_stops_at_its_floor` (`a_cylinder_split_just_off_its_rim_vertex.rs:117`): at `d = 1e-9` the sliver reads `[Met, Met]` where the row pins `[Floor, Met]`.
- `a_turned_sliver_validates_and_measures_its_own_volume` (`a_rigid_turn_keeps_a_slivers_volume.rs:96`): the turned body is not finished, `EdgeCertification { AnalyticRung3(KernelLimit { operand: Cylinder, bound: 1.2e-12, width: 4.2e-12 }) }` on one edge.
- `a_section_ends_own_rounding_is_a_kernel_limitation` (`section_end_poses.rs:587`): pose `(0.95, 2, 0.0001, 0.5)`, pinned to escalate `pcurve_map_residual` in `(1.7e-12, 1.9e-12)`, ends `Join(SectionUnresolved { EndpointStart, carrier_endpoint_start, 1.82e-12 })`.

The nightly at `f44fabb512` (2026-12-13 05:26Z) does not list them.

## The section-end row at `a2b5a88c6e` (2026-12-23)

Still red at 1e-12, with other text (a cloud container, opt level 1):
`section_end_poses.rs:568` names the poses `(0.7, 3, 0.0003, 0.3)` and
`(0.95, 3, 0.0003, 0.5)`, each pinned to escalate
`props_chart_junction_closed` and now answering with no escalation. The two
sliver rows were not run there.
