---
id: a-carried-plane-spline-chords-at-rest-certificate-costs-half-a-second
kind: issue
title: A carried plane x spline chord's at-rest certificate costs about half a second, and the spline census tripled
status: open
opened: 2026-11-12
priority: P2
cost: M
---

Filed by the `sectarms/join-reads-spline-implicit` lane's fix pass.

## Measured

Debug build, one run each, timers around the pipeline's stages
(`ops::through_the_join`'s glue, reduction, guard and connect; the
section table's classification and whole reading; the Euler op's
`certify_stated` call), on a box shared with other builds:

- **A brick across the loft prism's flat wall, wholly inside the
  wall's face** (`x ∈ [−0.25, 0.25]`, `y, z ∈ [0.75, 1.25]`), union: 7.30 s. The
  four pairs' classifications and whole readings take 0.56 s; the
  reduction 0.94 s in all; the join's 12 chord edges each pay the
  at-rest certificate (`policy_lane::certify_stated`, the plane × NURBS
  lane) 0.49 to 0.65 s, 6.4 s in all. It then refuses at the ring lane
  (`a-ring-on-a-spline-wall-closed-by-carried-chords-has-no-winding`).
  On main it refused at the germ frame in about 0.4 s.
- **A brick across the flat wall at its rim**
  (`z ∈ [−0.25, 0.25]`): 7.5 s. Three whole readings take 0.38 s, the
  reduction 0.65 s, and 12 at-rest certificates 0.48 to 0.68 s each,
  6.6 s in all; it refuses at containment.
- **A ball of radius 0.25 across the flat wall**: the one whole reading
  takes 7.0 s, of which the pad (`spline_implicit::pad_of`) 1.8 s; it
  refuses in the reduction.
- **The nightly census** `spline_subtract_intersect_census` took 6 min
  34 s on main and 17 min 31 s on the branch (debug, local, one run
  each; the main run shared the box with a build): the runs that now
  reach the join pay the whole reading and the chord certificates.

So the cost of a run that reaches the join is the at-rest certificate
of each carried chord, not the whole reading. The chord's carrier is
the whole reading's own certified fit; the plane × NURBS lane
re-derives its certificate from scratch at rest.

## Done when

A carried plane × spline chord certifies at rest in a time comparable
to the whole reading's per-branch cost, or the census returns within
a factor of two of main's.

## On the hosted runner (2026-11-14, GREEN `green/nightly-jobs`)

`spline_subtract_intersect_census::every_op_of_a_spline_operand_refuses_typed_or_builds_right`,
from the nightly legs' junit reports:

| nightly | head | default eps | 1e-12 |
|---|---|---|---|
| 43161026932 (11-12) | `da77d875` | 103 s | 96 s |
| 43371638371 (11-13) | `e36675c1` | 219 s | 1072 s |

So on the runner it doubled at the default eps and grew elevenfold at
1e-12 between those two heads. That made it the second-longest test of
the 1e-12 leg on 11-13.

## Parked (2026-11-17, SECTARMS orchestrator)

The at-rest image this cost is spent on is replaced by Ev's decision on
PR 7032: one image function on the carrier's own knots, with the
uniform 33-to-257-sample climb gone. Its build is briefed to measure
at-rest cost against main. Re-measure this row when
`a-node-arcs-chord-misses-its-at-rest-chart-image` closes.

## Re-measured on `sectarms/one-image-function` (2026-11-23)

Debug, local, one run, default ε: the carry rows' wall against the
level plane `z = 1` (`spline_implicit::rest_rows`' fixtures), whose arc
is straight in the chart: the whole reading 0.19 s, the image 0.9 ms
(one cubic span), the at-rest certificate 0.038 s. The brick across the
loft prism's walls was not timed chord by chord; its row
(`a_brick_across_a_lofted_wall_is_joined_on_its_carried_arcs`, both
bricks, to the containment refusal) runs in 11 s. The census was not
re-run.

## Unparked (2026-12-22)

`a-node-arcs-chord-misses-its-at-rest-chart-image` is closed: PR 7537 is on main. The costs above were not re-measured.
