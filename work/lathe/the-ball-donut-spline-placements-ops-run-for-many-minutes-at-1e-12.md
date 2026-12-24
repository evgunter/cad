---
id: the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12
kind: issue
title: The ball-donut spline placement's six ops run for 13 to 20+ minutes each at ε 1e-12, in both member orders
status: open
opened: 2026-11-28
priority: P2
cost: M
refs: [a-section-loop-inside-two-one-band-curved-faces-refuses-at-the-section-certificate]
---


Found by the LATHE strut-ring lane (`lathe/strut-ring-homing`, PR 7840,
2026-11-28) while it wrote
`sweep` `germ_sphere_torus_placements::the_spline_edge_placement_under_every_op`.

## What

The ball turned 1.1 rad about `(0.3, 1, 0.2)` and moved to
`(0.42, −0.15, 0.3)` (`moved_ball`), against the donut at the origin.
Release, one op per process:

| op | 1e-9 | 1e-6 | 1e-12 |
|---|---|---|---|
| donut first, ∪ | builds | builds | builds, 943 s |
| donut first, ∩ | builds | builds | past a 1200 s cap |
| donut first, ∖ | builds | builds | builds, 774 s |
| ball first, ∪ ∩ ∖ | builds | builds | each past a 300 s cap, on main `1460fc7dbc1` too |

At 1e-9 and 1e-6 the whole six-op row takes 136 s and 10 s.

The donut-first ops refused at once on main (the strut ring 6v1), so
their 1e-12 cost is new to measure, not a regression of a build. The
ball-first ops ran past their cap on main with `chord_join.rs` as main
has it, so that cost is not the strut-ring change.

Not bisected. It may be the class of
`inside/main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`;
nobody has checked.

## Pin

- `the_spline_edge_placement_under_every_op` reads all six at 1e-9 and
  1e-6, and none at 1e-12.
- `the_spline_edge_placement_under_every_op_at_the_least_eps` is the same six at
  1e-12, `#[ignore]`d with a reason citing this item, so a run lists it
  as ignored. It asserts ε 1e-12 and is run with
  `CAD_TOLERANCE_EPS=1e-12 … --run-ignored only`.
- `a_ball_against_a_donut_carries_onto_the_torus_and_builds` runs the
  donut-first ∪ at every ε: 1012 s at 1e-12, so it is in `.config/nextest.toml`'s
  start-first list.

## Not the crest's graze (2026-12-24)

`embed/a-parallel-beside-the-crest-is-read-as-running-along-it` made a side
beside a torus's top circle answer in place of trying every path. It does not
move these ops: donut first, ∖, at 1e-12 takes 141 s with the old reading and
139 s with the new, two processes at once, release. That was a body of the same
sizes and pose built by an example of the EMBED hunt and not by the row, its
donut parted at its equators, so the 774 s above and these are not one
measurement.
