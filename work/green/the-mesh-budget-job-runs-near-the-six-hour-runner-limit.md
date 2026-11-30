---
id: the-mesh-budget-job-runs-near-the-six-hour-runner-limit
kind: issue
title: The PR gate's mesh-budget job runs about six hours, at the hosted runner's limit: quadric_pair_sections rows take over 17 minutes each
status: open
opened: 2026-11-30
priority: P1
cost: M
---

Filed by SPLICE's `splice/leaf-wall-closed-lift` lane (PR 7872), whose
gate the job failed by running out of time.

## What

`.github/workflows/ci.yml`'s `mesh-budget` job (`cargo test -p mesh
--features budget`, run when the change filter selects it) took
7.5–12.1 min on 2026-11-22 (`work/green/log.md`, PR 7364). Since then:

- run 46245278596 (2026-11-29): success after **5 h 49 min**
  (09:02 → 14:51 UTC);
- run 46291786858 (PR 7872, head `7850b53e7`): **cancelled at the
  6 h hosted-runner limit** (18:19 → 00:19 UTC), so `gate ok` failed
  with every other job green.

So the job's run time sits at the runner limit, and a PR that selects it
goes red, or goes green only by luck.

## Measured locally (one box, test profile at opt-level 1, as the job)

Under `cargo nextest run -p mesh --features budget`:

- `lift_probes::the_spline_section_bodies_read_lifts_that_close`: 437 s;
- `quadric_pair_sections::a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin`,
  `::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders` and
  `::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`: still
  running at 1020 s or more;
- `quadric_pair_sections::two_rods_crossing_build_and_mesh` and
  `::a_loops_edges_read_simple_knots_at_every_scale`: over 240 s each,
  with PR 7872's only `src` change (`topo::spline_trim`) reverted to
  `origin/main`'s, so the cost is main's, not that PR's.

Which change on main between 2026-11-22 and 2026-11-29 made these rows
slow was not bisected. Neither was whether `cargo test`'s in-process
threads (the job) or nextest's process-per-test is the slower spelling.

## What would close it

Find what made the quadric-pair rows slow, and restore it or move them
to the nightly. Then re-time the job so that it is well clear of the
runner limit.
