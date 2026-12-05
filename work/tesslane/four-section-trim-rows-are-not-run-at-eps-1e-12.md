---
id: four-section-trim-rows-are-not-run-at-eps-1e-12
kind: issue
title: four section-trim rows are not run at ε 1e-12: their checks cost 7 to 19 minutes each
status: open
opened: 2026-12-05
priority: P3
cost: M
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033), on the orchestrator's ruling. A deviation that owes a schedule:
this row is it.

## What

`crates/mesh/tests/spline_section_trims.rs` holds seven rows, each a
quadric pair's six ops built once and read at four δ. At ε 1e-9 and 1e-6
all seven run. At ε 1e-12 three run (the turned ball, the ball centred
outside the wall, the cone against a ball) and four stand down at their
top, saying so (`not_at_the_tightest_eps`):

| row | wall at 1e-12 | build | `tessellate` | its own checks | peak |
|---|---|---|---|---|---|
| `a_ball_centred_inside_a_cylinder_wall_meshes` | 849 s | 189 | 10 | 640 | 5.3 GB |
| `a_thin_rod_round_a_balls_pole_meshes` | 607 s | 157 | 10 | 429 | 3.6 GB |
| `a_thin_rod_by_a_balls_pole_meshes` | 1,482 s | 440 | 14 | 1,012 | 3.4 GB |
| `a_cone_against_a_tilted_rod_meshes` | 1,543 s | 400 | 8 | 1,128 | 4.1 GB |

Each passed at ε 1e-12 on 2026-12-05 (PR 8033's final code, local release
run, 16 GB). The three kept: 171 s (0.5 GB), 461 s (6.5 GB), 548 s
(6.3 GB).

Why: seven rows are 94 minutes one at a time at 1e-12 on every push that
edits the file and in the nightly, whose 1e-12 shards were already at or
past their cap. The checks are three quarters of each row: every
triangle's winding, the enclosed volume against the body's, and the
sampled distance of every triangle from its surface, at four δ on six
ops.

The one-line edit that runs them again: delete the
`not_at_the_tightest_eps` line at the top of each of the four rows.

## Two ways out

- A cheaper check at tight ε (the sampled distance and the volume are the
  cost; the mesh itself is under 20 s a row).
- The booleans' own cost at ε 1e-12, a quarter of each row and all of its
  memory: `work/sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean.md`.

