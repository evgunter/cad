---
id: the-nightlys-1e-12-legs-lose-their-runner-mid-suite
kind: issue
title: The nightly's 1e-12 legs lose their runner mid-suite on most nights, so the 1e-12 row has not reported since 2026-11-27
status: dispatched
opened: 2026-12-05
priority: P1
cost: M
branch: vigil/nightly-1e-12
---


## Measured

Every 1e-12 shard of the scheduled nightlies from 11-28 to 12-05 that left a
log ends `##[error]The runner has received a shutdown signal`. None ran out of
time. Each shard dies at a reproducible point in its order, beside the same
tests on each night:

- **1of3** dies 8–24 minutes in, while the first four priority rows run together.
  These are `sweep::all` `germ_tilted_rod::other_spins_…`,
  `a_near_right_angle_drum_pair::a_turn_a_microradian_…`,
  `a_ringed_wall_divided_by_a_carried_chord::…` and
  `germ_torus_components::a_drum_against_a_moved_donut_…`. The nights are
  11-28, 11-29, 12-01, 12-02, 12-03 and 12-05 (jobs 140902306992,
  141264797840, 142495125233, 143290860273, 144076344669 and 145592358130).
- **2of3** dies about 3,170–3,240 tests in, as
  `mesh::all reach_probes::a_sphere_face_bounded_by_a_spline_section_refuses_in_the_chord_pass`
  starts beside `verbs_germarms2::a_rod_through_a_drum_wall_…` and a
  `cylinder_sphere_frame` row.
- **3of3** dies about 3,080–3,890 tests in, beside two or three
  `mesh::all quadric_pair_sections` rows and
  `germ_torus_components::two_donuts_…`.

That pattern looks like running out of memory: these are the rows that
hold several GB each (the `section-trims` test group's comment in
`.config/nextest.toml` measures 6.4 GB for one row). It was not measured
on the dying runners.

On the dispatched nightly 47580649805 (PR `green/nightly-default-shards`),
the legs ran with 12 GB of swap and `scripts/ci-resource-sampler.sh` in
their logs. One 1e-12 leg of four, 3of4 (job 145890758484), still lost its
runner 67 minutes in: "The hosted runner lost communication with the
server". That kind of loss keeps no log, so the sampler's lines were lost
with it. Shard 4of4 finished with available memory down to 3.4 GB beside
two `mesh::all` processes of 5.5 and 4.3 GB.

## Wanted

Find what the 1e-12 legs hold at the peak, and keep a leg's runner alive
through it. Options: a `threads-required` or test-group cap on the
multi-GB rows at 1e-12, or more swap. Then the 1e-12 row reports whole,
which `full suite coverage` checks.

A lever to weigh (from PR 8430's review): `.config/nextest.toml`'s
`priority = 100` override starts the heaviest rows of the 1e-12 order
first. So in every shard the multi-GB rows it holds run together from t=0,
which is where 1of3 died each night. PR 8430 adds
`reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`
to that list. A lower priority, or a test group capping how many of those
rows run at once, trades the leg's tail time for its memory peak.

Signed: (GREEN lane `green-nightly-shards`)

## 2026-12-07 — the same on `probe.yml`, base and head alike

`heldrecords/lineage-read`'s measurement (`probe.yml`, `-p sweep`, slow
set, ε 1e-12, filtered to tests named `c`–`q` or `r`–`z`) lost its
runner on main `89b6255c7` and on the lane's head alike, twice each
(runs 47926330125, 47926336247, 47926354149, 47926358978, with
re-runs). In flight each time: `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops`,
`…_in_two_loops_turned`, `…_wider_than_the_wall`,
`germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`,
`germ_torus_components::a_drum_against_a_moved_donut_passes_the_germ_mint`,
`germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_builds`,
`verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`,
`reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`,
`verbs_germarms2::a_rod_through_a_drum_wall_builds_at_its_sliced_volume`.
So a lane cannot take a per-test 1e-12 slow-set reading of `sweep`
on `probe.yml` either.

## 2026-12-07 — sweep's 1e-12 slow set on `probe.yml`, main `8eb91f270`

Lane `heldrecords/crossings-one-key` (PR 8734) ran sweep's slow set at
1e-12 on base and head alike, and got no verdict either way.
- With every row (runs 47897961921 and 47897971710), nextest stopped after
  7–8 of 4325 rows. `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops_turned`
  took SIGKILL at about 1850 s, and its neighbours took SIGTERM:
  `a_ball_across_a_cylinder_wall_in_two_loops`,
  `a_ringed_wall_divided_by_a_carried_chord::a_wall_holding_one_balls_ring_is_divided_by_the_others_chord`
  and `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`.
- With those four filtered out (runs 47915855461 and 47915859878), both
  runners lost communication with the server about 65 minutes in.

The fast set at 1e-12 runs green in about 90 s (3068 rows).

## 2026-12-18: the build job's lever, and whether it applies here

PR 9593 (from the test-speed task, not CIW's lanes) runs the nightly's
`full suite, build once` step in a cgroup v2 of its own, with `memory.high`
12 GiB and `memory.max` 14 GiB, after that job lost its runner on 12-17 and
12-18 the way these legs do. On dispatched nightly 50394791717 the capped
build kept at least 2.8 GB available to the runner (500 MB on 12-16), and
`memory.events` read `high 49837`, `oom 0`. The same lever fits these legs:
the multi-GB rows would page themselves out inside the cap, or a row would
take a logged OOM kill at `memory.max`, instead of the agent losing its
server and leaving no log. It is not applied here yet, since a leg's tests
are judged on time and throttling slows the heavy rows. Measure one
dispatched 1e-12 leg under the cap first.
