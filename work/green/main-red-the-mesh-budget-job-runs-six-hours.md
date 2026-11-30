---
id: main-red-the-mesh-budget-job-runs-six-hours
kind: issue
title: The PR gate's mesh budget job runs mesh's whole tests/all.rs under cargo test, now 5.7 hours: every PR whose diff selects mesh waits on it
status: open
opened: 2026-11-29
priority: P0
cost: M
refs: [pr-ci-latency-median-is-32-minutes]
---


Filed by the TANG orchestrator (2026-11-29), found while one of its PRs (7863: tests only in sweep, plus a `.config/nextest.toml` entry, which put `mesh` into the change filter's PKGS) sat behind this job for more than 2 h 20 m.

## Measured

- `.github/workflows/ci.yml` job `mesh-budget` ("mesh budget meter + certificate falsifier"), step `mesh --features budget`, runs `cargo test -p mesh --features budget`: plain cargo test, so no nextest `ci` filter, no slow set and no per-test timeout.
- Of the ci.yml runs created 2026-11-26..29, this job completed (success or failure) **once**: run 46245278596 (PR branch `boxfinish/node-store`), started 09:02Z and ended 14:51Z. Its `tests/all.rs` reads `322 passed … finished in 20575.17s` (5.7 h). The unit tests took 13.65 s. On 11-21, `pr-ci-latency-median-is-32-minutes` measured the integration run at 137 s and the job at 7.5 min.
- At 19:00Z on 11-29, seven runs had this job `in_progress`, the oldest since 16:38Z. Every other run in the window was cancelled or skipped.
- Tests the 46245278596 log names as running over 60 s:
  - `lift_probes::the_spline_section_bodies_read_lifts_that_close`;
  - `quadric_pair_sections::{a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin, a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders, a_ball_and_a_rod_against_a_donut_build_on_periodic_loops, a_loop_with_no_site_takes_one_from_a_cut_in, a_loops_edges_read_simple_knots_at_every_scale, two_rods_crossing_build_and_mesh}`;
  - `reach_probes::{a_sphere_face_bounded_by_a_spline_section_refuses_in_the_chord_pass, crossing_rods_keep_no_side_a_neighbour_can_make}`;
  - `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it`.
  
  The spacing of those notices (09:09 → 09:48, then nothing until 14:51) puts most of the 5.7 h in one or two tests.

## Why P0

PR CI slower than its alarm is P0 (`work/README.md`, Priority). Any PR that selects `mesh` (a mesh edit, or a `.config/nextest.toml` edit) has no `gate ok` for hours, and its runs are cancelled by the next push before they finish.

## What is owed

Find what made these tests (or the `budget` feature's instrumentation in them) about 150× slower since 11-21: bisect on main, or time the named tests at opt-level 1 with and without `--features budget`. Fix the cause, and decide whether this job should run the slow set at all (the `test` job runs it under nextest's filter). Not measured: whether the same tests are slow under the `test` job's nextest run.

## More evidence (SPLICE, 2026-11-30)

From the `splice/leaf-wall-closed-lift` lane (PR 7872), folded in here from the duplicate row it filed:

- Run 46245278596 on main (2026-11-29) succeeded after 5 h 49 min. Run 46291786858 (PR 7872, head `7850b53e7`) was cancelled at the 6 h runner limit; every other job was green.
- Local times, under `cargo nextest run -p mesh --features budget` at opt-level 1:
  - `lift_probes::the_spline_section_bodies_read_lifts_that_close`: 437 s. The `splice/seam-on-edge` lane measured it past 600 s on base `071f6ccd6`.
  - `quadric_pair_sections::a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin`, `::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders` and `::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`: still running at ≥ 1020 s.
  - `quadric_pair_sections::two_rods_crossing_build_and_mesh` and `::a_loops_edges_read_simple_knots_at_every_scale`: over 240 s each, with PR 7872's `src` change reverted, so main's cost.

  Not bisected. INSIDE's `main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours` bisects the slow sweep rows to PR 7801.
