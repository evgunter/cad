---
id: probe-yml-has-no-memory-cap-so-a-1e-12-slow-set-run-loses-its-runner
kind: issue
title: probe.yml has no memory cap or extra swap, so sweep's slow set at 1e-12 loses its runner there and reports nothing
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Moved out of `the-nightlys-1e-12-legs-lose-their-runner-mid-suite`, whose
fix is in the nightly's legs alone.

## Measured (2026-12-07)

- `heldrecords/lineage-read` ran `probe.yml` with `-p sweep`, the slow set,
  ε 1e-12, tests named `c` to `q` or `r` to `z`. It lost its runner on main
  `89b6255c7` and on the lane's head, twice each (runs 47926330125,
  47926336247, 47926354149, 47926358978, with re-runs). In flight each
  time were the long `cylinder_sphere_frame`, `germ_tilted_rod`,
  `germ_torus_components`, `germ_sphere_torus_placements`,
  `verbs_cylcyl_r1_review_probes`, `reach_cone_root_lane` and
  `verbs_germarms2` rows.
- `heldrecords/crossings-one-key` (PR 8734) ran the whole slow set at 1e-12
  (runs 47897961921, 47897971710). nextest stopped after 7 or 8 of 4,325
  rows, with `a_ball_across_a_cylinder_wall_in_two_loops_turned` killed at
  about 1,850 s. With four rows filtered out (runs 47915855461,
  47915859878) both runners lost communication about 65 minutes in.

So a lane cannot take a per-test 1e-12 slow-set reading of `sweep` there.
The fast set at 1e-12 runs in about 90 s.

## Fix

Give `probe.yml`'s test step the cgroup and the swap of the nightly's
`full suite` legs, once a scheduled night has shown them to hold. With
three users (the build, the legs, the probe) the setup belongs in one
script under `scripts/`.

- 2026-12-24 (UX, PR 10762): **at the default ε too.** 837 slow rows of
  `editor-core`, named in one probe (run 51640365857, on `536dccda6c`), lost
  the runner after 95 minutes of tests. No log was left.
- 2026-12-26 (BOXFINISH): **the build step too, at the default ε and at
  1e-6.** Probes of `topo`, `sweep` and `editor-core` together lost their
  runner while compiling (runs 52012388247, 52017179554, 52018091738), as
  the nightly's build used to. The build step now runs through
  `scripts/capped-build.sh`, whose swap stays on for the tests. The test
  step's own cgroup is still to be done, so this row stays open.
