---
id: tess-meters-review-probes-restate-the-reviewed-trees-pi-over-4-cap
kind: issue
title: tess-meter's review probes restate the cone schedule at the reviewed tree's π/4 cap; the kernel's cap is 9π/32
status: closed
opened: 2026-12-07
priority: P4
cost: C
branch: embedsmooth/quick-instrtools
closed: 2026-12-26
pr: 11451
---


Found by the angular cap's unit (TESSLANE, PR 8686), whose sweep for π/4 cited as the kernel's cap reached `tools/`.

## What

The mesher's angular cap is 9π/32 (`mesh::sizing::MAX_ANGULAR_TURNS`, (N + 1)/N² of a turn, N = 8), applied once in `sizing::turn_step`, and the step functions no longer cap their own answer. Four `tools/tess-meter` review probes copy the cone arm's schedule with the step capped inside at `FRAC_PI_4`:

- `tests/r1_mesh5_reach.rs`, `cone_schedule` (`let cap = FRAC_PI_4`);
- `tests/r1_mesh5_premise.rs`, `nu_raw` (the same);
- `tests/mesh5_probe.rs`, `schedule` (and its module doc's register of the copies, "`schedule()` restates two kernel constants");
- `tests/mesh5_r2probe.rs`, `r2_overflow_edge_needle_cone`'s comment arithmetic at π/4.

Each says it restates the tree its PR reviewed, and none of their assertions reads the kernel's cap: the reach probe asserts that a head mesh is `Ok`, the premise probe checks closed forms on synthetic patches, and `mesh5_probe` prints its (nu, nv) column as a report beside the live kernel's counts. The cap unit fixed the comments that named the kernel's constant beside `FRAC_PI_4` (they now say the cap is the reviewed tree's) and left the copied schedules as they are.

## What closing it takes

INSTR's call: re-derive each copy at the kernel's form (the cap applied to the count, not the step), or state in each file that the schedule is the reviewed tree's and is not kept in step, or retire the probes whose PRs are long merged. Nothing reds today.

## Closed

By the second of the three ways above: each of the four files says that
its schedule and its π/4 cap are the reviewed tree's, and are not kept in
step with the kernel's. The schedules themselves are unchanged.
