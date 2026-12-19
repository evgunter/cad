---
id: a-sphere-against-a-spline-wall-a-kilometre-across-settles-no-foot
kind: issue
title: A sphere against a spline wall a kilometre across reads no whole section: a certified foot point does not converge at 5e-13 m
status: open
opened: 2026-11-12
priority: P2
cost: M
---



Filed by the `sectarms/join-reads-spline-implicit` lane.

## What

`pair_section::spline_implicit::carry_rows`'s lofted wall scaled by
`s = 1000` against the sphere about `s·(0, 1.1, 0)` of radius `0.4·s`
classifies, and its whole reading refuses before any carry:

`Unaccounted { cause: "ssi: the certified foot point at t = 0.375 would
not converge (last distance 4.687428401686771e-13 m), so the on-locus
residual against the NURBS operand cannot be stated" }`

The same pair at `s = 0.01, 1, 100` reads and carries, and the plane
`z = s` against the wall reads at `s = 1000`. A foot that stands
`5e-13` m off at a kilometre is at the format's resolution there, so a
convergence test read in absolute metres would refuse it. Not checked
which test it is.

The carry row skips the sphere at `s = 1000` and cites this file.

At `ε = 1e-12` the plane `z = s` against the same wall reads no whole
section at `s = 100` either: limb 2 of the fitted carrier is undecided
after the 20000-step budget (margin `1.26e-12` m inside the ambiguity
band `(1e-12, 1e-11)`), so the carry row reads `s ≤ 10`.

## 2026-12-15 — the projector's own stop (ONEROUND `oneround/loop-stops`)

The test was `PROJECT_EPS_POINT`'s absolute 1e-13 m, now deleted: `geom`'s
projectors settle on the cosine or where an iterate repeats, and
otherwise stop short with their best iterate, which limb 1 reads at
the band (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`).
Measured with `carry_rows::listed_at` at ε 1e-9, release builds, base
`e31ee4e302` against the unit's head:

| `s` | base | head |
|---|---|---|
| 100 | reads whole | reads whole |
| 1000 | `Unaccounted { foot at t = 0.375 would not converge (4.7e-13 m) }` | reads whole, 4.4 s |
| 2000 | `Unaccounted { foot at t = 0.25, 5.1e-13 m }` | reads whole, 5.1 s |

The carry row (`a_rim_arc_is_carried_as_its_reading_fitted_it_with_its_pad_in_metres`)
no longer cites this file; it still reads `s ≤ 10`, and whether the
sphere at `s = 1000` carries as well as reads was not measured. Left
open for SECTARMS.

## 2026-12-18 — the review's design round (ONEROUND `oneround/loop-stops`, PR 9446)

The state the 2026-12-15 section described changed after the review: a
repeat no longer settles and the cosine test is gone. The projectors now
form the residual locally (on the control net translated by `−P`), hold
no tolerance, stop on their own progress (a zero step, a repeat, the
budget, a degenerate step) and hand back their best iterate with its
distance and the residual along the curve or surface; one reading door,
`geom_brep::stopped_foot`, reads that at the caller's band. Local forming
is what carries the kilometre poses now: on the head the guard row
(`implicit_chart_section::a_sphere_cuts_the_strip_a_kilometre_out_in_the_same_two_arcs`)
and the frontier row
(`plane_nurbs_readings::the_plane_reads_the_kilometre_poses_through_its_foots_own_stop`,
1000 to 4000 m) pass, and the sphere-and-strip seed a micron off the
strip reads a branch at 300 and 1000 m. Left open for its program.
