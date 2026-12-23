---
id: every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled
kind: issue
title: Every foot read covers its carrier's whole domain again, so a march's feet on a spline section cost most of a 1e-12 boolean since the one foot (PR 9203)
status: closed
opened: 2026-12-22
closed: 2026-12-23
priority: P1
cost: M
branch: scalar/a-foot-reads-its-carriers-scale-once
pr: 9957
---

Found by GREEN lane D on 2026-12-22, sorting the nightlies since 12-19 (`work/green/main-red-twelve-nightly-rows-no-row-holds-at-3787c9bca9.md`).

## Where the time goes

`geom::curves::one_foot::with_reads` (`crates/geom/src/curves/one_foot.rs:251`) takes the carrier's rounding scale, the largest coordinate it reaches, off `carrier.cover_over_at` over the carrier's whole domain, once per call, and `Curve3`'s foot search (`foot_held`, `crates/geom/src/curves/on_carrier.rs:893`) calls it once per foot. On a spline that cover is every piece's nets (`geom::cover::readings::spline_pieces`, `crates/geom/src/cover/readings.rs:418`). A curved pair's fitted section is a spline, finer as ε falls, and its marches and germ reads (`geom_brep::pair_section`'s `witness`, `topo::boolean::join::germ_branch`) read many feet on that one carrier.

Fourteen stack samples of `sweep::all a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order` at ε 1e-12, on main at `48ce8e0285` (before PR 9514's own slowdown): eleven stand inside that cover (`piece_nets` or its hull) under `with_reads` and `FootSearch`.

SECTTORUS's `a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12` read the same stack once, on a rod through a donut's tube.

## Which merge

PR 9203's merge, `7e6ff5b63`, which added `one_foot.rs`. `sweep`'s `all` built at opt-level 1 with the test crate at 0 (the nightly's build), at ε 1e-12, CPU seconds on a machine running other builds:

| `sweep::all` row | `78165e506` (its first parent) | `7e6ff5b63` |
|---|---|---|
| `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row` | 32.0 | 167.5 |
| `cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section` | 56.3 | 113.6 |

Both pass at both. The cone and ball row, 800 s before the step, was not timed at these two builds.

The nightly read the same step between main `df8b29aa7b` (12-14) and `659e1a5898` (12-15), at ε 1e-12, in seconds:

| `sweep::all` row | 12-13 | 12-14 | 12-15 | 12-16 |
|---|---|---|---|---|
| `a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order` | 770 | 807 | 1400 | 1669 |
| `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row` | 15 | 9 | 78 | 69 |
| `germ_torus_doors::a_near_perpendicular_bar_through_the_tube_never_comes_back_disjoint` | 59 | 92 | 314 | 406 |
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_centre_outside` | 275 | 163 | 826 | 701 |
| `cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section` | 44 | 27 | 74 | 71 |

The drum pair's later jump at 1e-12 (94 s on 12-19, 617 s on 12-20) is not this: PR 9591 lets its union build where it stopped on a refusal.

## What it costs main

The cone and ball row runs 1,682 s on a good night and has been killed at the nightly's 30-minute end on every run since 12-20. Such rows are why the 1e-12 legs reach their 105-minute budget and leave rows unread, with EMBEDSMOOTH's `the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower` on top since 12-20.

## Fix

The scale is a property of the carrier, not of the foot: read it once per carrier (kept beside the spline, or in the caller's `Reads` for a run of feet on one carrier), or take it off the control net's own box, which holds the curve with no piecing. No verdict should move: the scale only charges rounding.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(=a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row)'`.

## 2026-12-23: what PR 9957 buys on an everyday pair (SECT orchestrator)

ball ∪ rod (`union` of a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), default ε, opt 2, idle box, three fresh runs of each build alternated (SECT lane `sect/ball-cylinder-reprofile`): main `e2082bc52` 21.1 / 20.5 / 23.3 s, main with PRs 9957 and 9707 merged in 6.8 / 5.2 / 6.0 s. The operation asks for 4,784 feet, 860 of them distinct, on 7 carriers. On main they take about 9 s of it; with PR 9957 the same feet take 0.24 s.

## Closed by PR 9957 (2026-12-23)

The scale is the same number, the largest coordinate of the carrier's cover over its whole domain. A spline now holds it: it is read at the first bracket a foot poses, and once for the curve. An `Interval` foot proves its bracket and reads none. No verdict can move by it.

- **On PR 9203's own merge** the first version of the fix took both timed rows back to their time before that PR (20.9 s against 20.8, and 31.5 against 31.2).
- **On main** the drum pair takes 287 s (700 before the fix) and the cone bite 43 to 44 s (69.4). What is left came later: PR 9591 lets the drum pair's union build, and `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did` has the cone bite's.
- **At a dual** a foot still covers its carrier each time, and bounds its speed again: `a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh` (P2).
