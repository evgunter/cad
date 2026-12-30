---
id: main-red-a-section-end-at-the-band-edge-escalates-at-1e-6
kind: issue
title: main red at 1e-6: sweep section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds (WallTilt dd -0.001, ba U: Escalated Coincidence(Section, Moot) at 2.03e-6)
status: closed
opened: 2026-12-28
priority: P2
pr: 12113
closed: 2026-12-29
---


Found by PR 12050's fix pass (`sectcone/every-pair-own-region`) in a hosted slow-set probe at ε 1e-6 over the touched rows, and replayed red on `origin/main` at `81670a8232d` (probe 52390759390, branch `sectcone/every-pair-own-region-probe37` at main's sha). Red the same on the PR's head (probe 52385653340).

`sweep` `section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` (`crates/sweep/tests/section_end_poses.rs:285`, the assert at `:382`): at ε 1e-6, the pose `WallTilt { dd: -0.001 } t1e-6 ba` escalates `Coincidence(Section, Moot)` on `PlaneCylinderParallel` in the union, intersection and difference at margin `2.0302896443898147e-6`. The row admits that escalation only at the margin its `WALL_FIRST` table spells exactly (`:272-276`, `"2.0302896443898143e-6"`), so a margin a few ulps off reads as wrong. At the default ε and at `least` the row is green (probes 52385679075 and 52385705321 on the PR head).

Not looked into further: which main commit moved the margin's last digits, and whether the row should compare the margin within a tolerance rather than by its printed value.

## Closed by PR 12113

PR 12113 reads plane × cylinder over the pair's own region, and re-pins `WALL_FIRST` at that region's lever (`1.118·t`), each margin as the head prints it at 1e-6 (`1.1180469886997084e-6`, `1.1180469877497084e-6`). The row is green at 1e-6 on the PR's head (hosted probe 52447041955, and locally), where main is red on it (probe 52461819787, main `ff193070fd0`). The row still matches the margin as a printed string, so a few ulps of drift would turn it red again; whether it should compare within a tolerance is left as the body above leaves it.
