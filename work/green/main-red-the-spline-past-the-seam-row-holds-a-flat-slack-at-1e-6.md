---
id: main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6
kind: issue
title: Main red at 1e-6: the row on a spline ending past the seam holds a flat 1e-11 slack, and reads 7.7e-10
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-25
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

## 2026-12-25: red at 1e-9 too, and its subject is mostly gone

Read on `sect/fitted-spans` and on the main it merged (`da1eed6f35`), both
at ε 1e-9:

- Main fails `lines.contains`: one face's v is read from
  -1.5707963267952705, which is 3.7e-13 off -π/2. The row that ended past the
  line is read up to it, and another spline of the face stands a little past
  it, so the face's bound is that one's and not the line's.
- On `sect/fitted-spans` the same check fails by 4.8e-11 on v. No bound on u
  is read at a line there any more, and at ε 1e-6 none on either axis is, so
  the count `past == [2, 2]` has nothing to hold. Every pair of torus faces
  is still `Embedded`, in 353 splits.

So stating the slack in ε is not enough. The row needs a pose where a spline
certainly ends past the seam, whatever the fit does (a planted carrier, as
the unit row beside `past_line` has).

## 2026-12-25 (GREEN, lane B, PR 11093)

Born red: run locally at PR 10207's merge `99f141d9926`, which landed the row, it
fails at 1e-6 the same way. Pinned red at 1e-6 at main's reading on EMBEDGATE's
`the-spline-past-the-seam-rows-flat-slack-is-red-at-1e-6` (P2). This row closes.
