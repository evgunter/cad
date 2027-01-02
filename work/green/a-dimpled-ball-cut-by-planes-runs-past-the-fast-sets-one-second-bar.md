---
id: a-dimpled-ball-cut-by-planes-runs-past-the-fast-sets-one-second-bar
kind: issue
title: sweep's a_ball_cut_by_planes_keeps_and_loses_its_own_holes::a_dimpled_ball_cut_by_planes_keeps_the_dimples_on_its_side costs 1.25 s against the fast set's 1.0 s bar and reds a PR off its path
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
cost: E
---


## Finding

From SECTCONE, 2026-12-29. CI run 52413484885 on PR 12050's head `d3766315732` (the merge ref with main at about `ca3d8ac1ac5`) failed `test (kernel)` on the fast set's timing step alone:
`sweep::all a_ball_cut_by_planes_keeps_and_loses_its_own_holes::a_dimpled_ball_cut_by_planes_keeps_the_dimples_on_its_side`
costs 1.247 s scaled (1.534, 1.548 and 1.536 s alone on a runner at 1.230× the median, 2.369 s in the parallel pass) against the 1.0 s bar for any fast-set test. Every row of the fast set passed.

The row came to main with `4f748d4ef11` and `5873a9d0559` (CLEAVETAIL's holed balls cut by planes), merged through PR 12090 (`ca3d8ac1ac5`, 2026-12-29 00:01Z). Main's own pushes skip the kernel job, so main's runs do not time it; any PR whose kernel job runs the sweep fast set meets it. PR 12050 does not touch the row's file. Its pairs (a plane and a sphere, two spheres) are bounded by a sphere's own ball; PR 12050 changes only the ball a sphere pair lists a tangent locus against. Whether the row runs faster on main alone was not measured.

## Done when

The row runs under the bar, or sits in the slow set with its time, as `.config/nextest.toml` asks.

## Closed

Main moved the row to the slow set in `f7abd0af153` ("it costs 1.22 s against the fast set's 1 s"), about twenty minutes after this was filed; PR 12050 merged that main.
