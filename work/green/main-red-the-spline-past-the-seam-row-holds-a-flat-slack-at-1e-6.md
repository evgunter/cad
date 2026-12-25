---
id: main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6
kind: issue
title: Main red at 1e-6: the row on a spline ending past the seam holds a flat 1e-11 slack, and reads 7.7e-10
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: E
---

## Finding

`a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
(`crates/sweep/tests/germ_sphere_torus_placements.rs`) asserts that an
extent read up to a line moves by under 1e-11 (`now - was < 1e-11`),
whatever the run's ε. At ε 1e-6, on main `0e1abbc94e` alone, one torus
face's u starts at -7.735811669631559e-10 and is read from 0, so the row
is red. It passes at 1e-9. At the least ε it stands down, saying so, since
the donut ∩ the ball that it builds ran past 20 minutes there
(`work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md`),
and so does `the_donut_in_the_moved_ball_is_embedded_whole` beside it.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all
--profile ci --ignore-default-filter -E 'test(/a_spline_ending_past_the_seam/)'`.

## Done when

The slack is stated from what the fit is held to at the run's ε, or the
row says why the overshoot is bounded apart from it.

## Closed (2026-12-25)

The row holds each bound to the run's ε in metres, by the donut's own radii,
which is what a spline's end is held to about its vertex. It is asked at 1e-6 of
the body that the row builds today
(`main-red-two-donut-in-ball-rows-want-the-seams-that-the-merge-drops`).
