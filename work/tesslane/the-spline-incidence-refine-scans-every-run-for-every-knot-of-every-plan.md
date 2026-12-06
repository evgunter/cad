---
id: the-spline-incidence-refine-scans-every-run-for-every-knot-of-every-plan
kind: unit
title: refined() looks each knot up by a scan of the runs, for every knot of every insertion plan: cubic in a section net's knots, the hot loop of main's slowdown since PR 7801
status: closed
closed: 2026-12-02
opened: 2026-12-02
priority: P0
cost: M
refs: [main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours]
branch: tesslane/spline-incidence-refine-cost
pr: 8040
---


Cut from INSIDE's open P0 row
`main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`
by TESSLANE's orchestrator on 2026-12-02, under "friction is a finding"
(`memories/orchestration-model.md`): INSIDE's track has no orchestrator,
five other programs have added sightings to that row since 2026-11-26
and none a fix, and three of TESSLANE's lanes are waiting hours on it. This unit
takes the row's hot loop and the job's missing timeout, and nothing
else of it: the wrong `point_in_solid` answer that row records (PR
7801, `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form`)
and whatever cost is left once the loop is cheap stay INSIDE's.

## What is measured

- The hot spot, by gdb on every stuck test (ONEROUND's lane, on that
  row): `geom_brep::pcurve_cache::spline_incidence::refined`, its `held`
  closure. Read in the tree at `9fa1871031a`: `held` finds a knot's
  held value by `runs.iter().find(..)`, a scan of every run; it is
  called once per knot of `plan.knots()` after every insertion plan. If
  `refine_plan` returns a plan per inserted knot (its doc reads that
  way; the plan count is the lane's first measurement), one refine of
  a net with N breakpoints costs about N·p plans × N knots × N runs. The
  section loops the booleans fit carry 160 to 2,937 controls
  (TESSLANE's projected-spline lane, same day).
- What it costs (TESSLANE's certificate-decides lane, 2026-12-02):
  `mesh` `lift_probes::the_spline_section_bodies_read_lifts_that_close`
  takes 1,096.6 s on `origin/main` `985009a7b7` alone, against 15.9 s
  on the main of 2026-11-23; `quadric_pair_sections`' rows 20 to 37
  minutes each. The stack on each: `refined` ←
  `curve_face::composite::walk::pieces` ← `curve_face::cross` ←
  `OnSurface::meet` ← `topo::region::landings`.

## The unit

Tier: single review, FULL (a change inside a certifying reader: the
claim to falsify is that every answer is bit for bit what it was, at
every scalar). Letter: M.

1. **Measure first.** Time two or three witnesses on `origin/main`
   (the `mesh` row above; `sweep`'s
   `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall`)
   and take the share of `refined` in each. If the loop is not the bulk
   of the time, stop and report before building.
2. **Make the lookup cost what a lookup costs**, with every value the
   function returns unchanged at every `T: Decide`: the held knot for a
   value found without a scan per knot, and `values` carried from plan
   to plan without re-reading every knot where one insertion moves one.
   Whether a refined row is also asked for again and again for one net
   (and so wants keeping) is a measurement to take and report, not to
   build without one.
3. **Rows.** A row that holds the answers unchanged against the present
   spelling kept as a test-only oracle, over seeded nets at `f64` and
   `Interval`, red under a lookup that returns a neighbouring run. No
   timing assertion: the timings go in the PR body, before and after,
   like builds compared with like.
4. **`mesh budget meter`'s job gets a `timeout-minutes`** in `ci.yml`
   (it has none, and waits out GitHub's six hours when a row hangs),
   sized from its time once this lands, with room.
5. **INSIDE's row** gets the before and after timings as a dated
   section, and is NOT closed by this unit.

## Closed (2026-12-02, PR 8040)

`refined` looks a knot up in a sorted table and carries values across plans. Its answers are held to the old scan's bit for bit by `a_refined_row_is_the_scanned_rows_bit_for_bit`, which is red under the `spline-refine-neighbour-run` mutant. The mesh budget job has `timeout-minutes: 45` and runs nextest's `ci` profile. On the PR's run on `b30c7b9d0d` it passed in 5 min 38 s, where every run since 11-26 had been cancelled at 6 h. Locally, `tests/all` under the old `cargo test` spelling took 705 s rather than hours. Item 1's share measurement was taken after the fact rather than first. gdb shows the remaining cost in `algebra::refine_plan` (a plan per inserted knot), recorded on INSIDE's row, which stays open with the wrong `point_in_solid` answer. The plan count and whether one net is refined repeatedly were not measured.
