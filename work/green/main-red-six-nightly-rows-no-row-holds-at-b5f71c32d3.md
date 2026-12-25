---
id: main-red-six-nightly-rows-no-row-holds-at-b5f71c32d3
kind: issue
title: main red: six tests red at every eps in the 12-24 nightly (main b5f71c32d3) that no row holds
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
---


The nightly of 2026-12-24 (run 51517239357, main `b5f71c32d3`) has
37 failing tests that the 12-23 nightly (51255719130, `d35fffba5b`)
did not have. Every open row was searched by each test's name. 31 of them
are held by open rows. These six, each red at default ε, 1e-6 and 1e-12
unless noted, are held by none:

- `editor-core::all a_flush_pair_unions_over_a_box_interval::a_block_flush_inside_another_unions_and_intersects_over_a_box_on_its_slide`
- `editor-core::all m10_5_r1_probes_interval::the_bvh_prune_decides_inside_the_band_where_the_funnel_would_not`
- `editor-core::all m10_5_r1_probes_interval::the_fold_is_the_same_under_both_driver_schedules`
- `sweep::all a_sheath_grafted_on_its_blade::the_guard_reads_the_walls_with_their_shared_rims_handed_in`
- `sweep::all two_wedges_glued_round_a_hole_keep_one_ringed_face::two_wedges_round_a_boxed_hole_merge_to_one_ringed_face_at_interval` (1e-12 only)
- `viewer::all range_reading::a_settled_side_says_more_time_will_not_help` (also red in the nightly's viewer-app job)

`nightly-attribution` gave up: 603 commits lie between the two nightlies,
over its 200-commit cap. So each test needs its own bisection.

The nightly's job-level reds are each held already: k-lint's diecomposed
triangle count (`main-red-k-lint-release-budget-finds-diecomposed-triangles-up-1-14x`),
the wasm32 check (`main-red-the-nightlys-wasm32-check-stops-at-dev-externals`),
the interval-square gate's self-test
(`the-square-gates-self-test-plants-two-register-entries-and-the-register-holds-one`),
and the first-refusal mutant's spline-cylinder pin
(`the-spline-cylinder-rims-any-climb-pin-passes-under-the-first-refusal-mutant`).
The `--all-features` suite lost its runner to a shutdown signal.

## Done when

Each of the six is green on main, re-blessed with its merge's reason, or
pinned at main's reading with a fix row on the owner that names the
bisected merge.

## Closed (2026-12-25)

All six are green on main, and none traces to nearpoint's PRs.
- The three editor-core tests pass on main `56c7fdcc43` at every ε (GREEN, lane A). Bisected locally over first-parent merges:
  the flush pair's union and intersection came back with BOXFINISH's PR 10008 (`101e25b51f`), which rewrote that row to box a slide
  on the placement (red "the node read a gap" at `3ce826a0c5`, green at `101e25b51f`); the prune row and the two-schedule fold came
  back with SCALAR's PR 10173 (`a10af2512f`), which moved both rows' claims (red at `2a947c9313`, green at `a10af2512f`).
- The sheath guard: CIW's PR 10327 moved the row tangency's key, and CIW's PR 10379 brought the test along.
- The two wedges at 1e-12: ONEROUND's PR 10718.
- The viewer's settled-side line: UX's PR 10235 changed the wording, and UX's PR 10272 updated the row.
(GREEN lanes B and C, PR 10760.)
