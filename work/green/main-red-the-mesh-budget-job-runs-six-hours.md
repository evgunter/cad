---
id: main-red-the-mesh-budget-job-runs-six-hours
kind: issue
title: The PR gate's mesh budget job runs mesh's whole tests/all.rs under cargo test, now 5.7 hours: every PR whose diff selects mesh waits on it
status: closed
opened: 2026-11-29
priority: P0
cost: M
refs: [pr-ci-latency-median-is-32-minutes]
closed: 2026-12-03
pr: 8080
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

## Evidence from PR 7872 (SPLICE `splice/leaf-wall-closed-lift`, 2026-11-30)

- Run 46291786858 (head `7850b53e7`): the job was **cancelled at the 6 h
  hosted-runner limit** (18:19 → 00:19 UTC), so `gate ok` failed with every
  other job green.
- Locally, one box, `cargo nextest run -p mesh --features budget` at
  opt-level 1 (the job's test profile):
  - `lift_probes::the_spline_section_bodies_read_lifts_that_close`: 437 s;
  - three `quadric_pair_sections` ball rows still running past 1020 s;
  - `two_rods_crossing_build_and_mesh` and
    `a_loops_edges_read_simple_knots_at_every_scale`: over 240 s each with
    that PR's only `src` change (`topo::spline_trim`) reverted to
    `origin/main`'s.

  So the cost is main's, and nextest's process-per-test spelling is slow
  as well, not only `cargo test`'s.

## Evidence from PR 7659 (ONEHOME `onehome/anchor-at-a-point`, 2026-12-01)

- The job on head `59e900a2ab` was cancelled, so `gate ok` failed
  with every other job green. The PR merged on this row.
- Locally, `cargo nextest run -p mesh --features budget` at opt-level 1
  on that head, with three rows filtered out
  (`lift_probes::the_spline_section_bodies_read_lifts_that_close` and
  the two ball rows
  `quadric_pair_sections::{a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin, a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders}`,
  each over 12 min on main `6f34471d47`): 572 of 573 passed in
  minutes, and
  `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`
  alone ran until it was killed at 4820 s (80 min).
- So four or five rows hold the whole job. The rest of `tests/all.rs`
  is fast.

## Suggested, for the row's owner (not done here)

- Give the job a `timeout-minutes` (it has none, so it runs to the
  6 h runner limit and its `gate ok` fails only then). About 45 minutes
  would make a slow run fail with its cause instead of hours later.
- Run it under nextest's `ci` profile filter, so the rows above go to
  the slow set the `test` job already runs, and the budget job keeps
  only what it meters.

## Evidence from PR 7818 (GERM U4c `germ/u4c-planar-lane`, 2026-12-02)

- The job was cancelled at the 6 h limit on heads `96c61bdca3` and `8c6c338b0b`. On `8c6c338b0b`, `a_loops_edges_read_simple_knots_at_every_scale` ran from about 23:22 to 04:14 UTC. Main's nightly `k-lint (dev-budget)` step was also cancelled at 6 h on 2026-11-30 and 2026-12-01.
- Timed locally, with the job's profile env (opt-level 1, line tables) and `cargo test -p mesh --features budget --test all -- --exact quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`, the test alone under a 45-minute cap, RSS sampled each minute:
  - main `4966c9b680`: still running at 2700 s; RSS about 680 MB until about 950 s, then about 6.0–6.2 GB;
  - the branch `8c6c338b0b`: the same profile, still running at 2700 s, about 690 MB until about 950 s, then about 6.0–6.2 GB.
  
  The step at about 1000 s is the same on both, so the test's cost is main's.

## 2026-12-02: the job gets a timeout and the `ci` profile (PR 8040)

PR 8040 (TESSLANE's refine-lookup unit, taken over after its lane stopped) gives `mesh-budget` `timeout-minutes: 45`. It also runs the suite as `cargo nextest run -p mesh --features budget --profile ci`, so the slow set leaves this job as it leaves the `test` job. The whole suite under this feature stays at the nightly's `dev-budget` row. The same PR makes the hot loop cheap: on one 4-core box the old `cargo test` spelling's `tests/all` finished in 705 s rather than hours (INSIDE's row has the timings, and the cost that is left). This row stays open until a hosted run of the job is read on main.
- PR 8040's hosted run on `b30c7b9d0d` (run 46945794376): the job passed in 5 min 38 s (its test step 4 min 56 s).

## Closed (2026-12-03, PR 8080)

PR 8040 (`79aaa81`, merged 2026-12-02 20:28Z) is the fix: `timeout-minutes: 45` and `cargo nextest run -p mesh --features budget --profile ci`, so the slow set leaves this job and the whole suite under `budget` stays on the nightly's `dev-budget` row. The rows the job exists for (`tests/budget_meter.rs`, `tests/cert10r1_assembly_accounting.rs`) are not in the slow set and still run here. The job is skipped on main pushes, so it was read on PR runs past `79aaa81`: 23 successful runs before 2026-12-03 06Z, wall time 5.2 / 6.6 / 8.0 min (min / median / max), e.g. run 47036753495 (`9fa0904142`, 8.0 min, test step 7.5 min) and 47036662011 (`ad4a581906`, 6.2 min).
