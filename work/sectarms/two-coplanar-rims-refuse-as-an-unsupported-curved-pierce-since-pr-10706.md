---
id: two-coplanar-rims-refuse-as-an-unsupported-curved-pierce-since-pr-10706
kind: issue
title: Two rims the band reads coplanar refuse as an unsupported curved pierce since PR 10706, where the row expects an escalation on the conic's bend
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

`a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it` (`crates/sweep/tests/a_ruling_lying_on_a_wall.rs`, slow set): at `k = 80`, `t ∪ b` should escalate on `geom_brep::ConicBendRead::Bend`. On main `8d9204a1f14` it refuses `CurvedPierceUnsupported { operand: A, .. }` instead.

Since SECTARMS's PR 10706 (`3dbc1d86467`, "An edge of a glued face lies on its partner by the glue's record"; green at `faff07abfb6` just before it). Bisected locally by GREEN lane B over main's merges from `977a256b55` at the default ε. The PR stops the crossing search and the corner readings for an edge that bounds a glued face, and does not mention this row, so the move is not re-blessed. The row was found by CIW's `work/green/main-red-five-slow-rows-fail-before-the-escalation-pr.md`.

An unsupported pierce is a refusal for want of a reader, where the row expects an honest escalation in the band; so the pose may now be refused for the wrong reason.

## What would close it

Either the pose escalates on the conic's bend again, or the new refusal is the right one and the row states it with PR 10706's reason. The row is pinned at main's reading (GREEN lane B, round 12); the fix takes the pin out.
