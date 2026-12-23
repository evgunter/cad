---
id: main-red-topos-and-editor-cores-recourse-rosters-miss-five-sites-at-748ca6ae39
kind: issue
title: Main red: topo's recourse roster misses four indirect sites and editor-core's the const MATE_POINT_HELD (slow set, at 748ca6ae39)
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by BOXFINISH's PR 9853, running the rosters locally. Confirmed on
plain main `8247333d98` (2026-12-23): both rows red, on these sites.
`topo`'s four go with PR 9878, which lists them; if it merges first, what is
left here is `editor-core`'s `MATE_POINT_HELD`.

- `crates/topo/tests/recourse_roster.rs`
  `every_decided_name_has_its_door_and_every_site_is_read`, "an indirect
  site not listed":
  - `injective/crossing_search_rows.rs`:
    `a_notched_plate_over_a_family_ends_at_its_verdict`: `plate`
  - `pcurves/decision.rs`: `decide_plain_joint_from`: `chart`
  - `pcurves/fitted_arm_rows.rs`:
    `a_fit_arriving_at_a_joint_is_charged_its_allowance`: `chart`
  - `pcurves/fitted_arm_rows.rs`: `joint_gap_reads`: `chart`
- `crates/editor-core/tests/recourse_roster.rs`
  `every_decided_name_is_read_and_every_site_is_listed`: a site names the
  const `MATE_POINT_HELD` (`mate/coset.rs`), not declared a carrier.

**What done is.** Each site listed with its reason, or the const declared.
