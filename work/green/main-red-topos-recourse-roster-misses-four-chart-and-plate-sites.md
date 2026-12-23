---
id: main-red-topos-recourse-roster-misses-four-chart-and-plate-sites
kind: issue
title: Main red: topo's recourse roster misses four indirect sites (three charts of the fitted joint, one plate)
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P2
cost: E
---


`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
(`topo`, slow set) fails on main `8247333d98`, run on a clean checkout on
2026-12-23. It reads four "indirect site not listed", in
`crates/topo/tests/recourse_roster.rs`'s `INDIRECT`:

- `pcurves/decision.rs: decide_plain_joint_from: chart`
- `pcurves/fitted_arm_rows.rs: a_fit_arriving_at_a_joint_is_charged_its_allowance: chart`
- `pcurves/fitted_arm_rows.rs: joint_gap_reads: chart`
- `injective/crossing_search_rows.rs: a_notched_plate_over_a_family_ends_at_its_verdict: plate`

The first three came with PR 9245 (merge `10324d64ab`), the last with
PR 9857 (merge `d35fffba5b`). Neither PR's gate ran the row, which is the
gap `a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`
holds.

Found by EMBEDGATE placing PR 9903, whose diff touches the roster, so its
gate runs the row and is red on the sites main already misses.

## Closed

2026-12-23. None of the four is a decided name, so each is listed with
what it is. The three `chart`s are the joint's `DescribedChart`, handed on
to `decide_joint`: `NOT_A_NAME`, as `decide_plain_joint: chart` is. `plate`
is a body handed to that row's own closure `bounded`, which shares the
declared `ConicRows::bounded` carrier's token: `SAME_NAMED_READINGS`.
