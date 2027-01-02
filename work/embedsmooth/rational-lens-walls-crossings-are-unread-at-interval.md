---
id: rational-lens-walls-crossings-are-unread-at-interval
kind: issue
title: A rational lens wall's crossings are unread at Interval, so the lens body held at Interval stands with its edges unmarked
status: closed
opened: 2026-12-20
priority: P1
cost: M
closed: 2027-01-02
---


**What happens.**
`lens_walls_hold_against_themselves_moved_off_the_origin_at_both_scalars`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`)
holds the `f64` lens body's carriers at `Interval` and asks tier 3 first;
with an unread edge refused at rest, the body's six edges refuse
(`SliverDihedral { check: Span }`, `contact_crossing`, margin `Invalid`):
the rational lens walls against their caps (circle carriers), and the
walls against each other at the lens corners (spline carriers).

**Probe.** Hosted probe run 50681253063 (branch
`embedsmooth/unread-refusal-dbg2`): the pieces away from the edge's end
are decided (least sine 0.92–0.997 at depth 9), but the end piece at
depth 8 reads its sine's lower bound over the norms as low as −17553 and a norm bound
reaching `inf`, so neither its crossing nor its order-down read
(`end_read`, which concedes the lower orders only at a touch decided at
the reach, the product with an unbounded norm bound `NaN`) decides. At
`f64` the same body reads every edge. What widens the end piece at
`Interval` was not found: the arc rim's sub-arc map
(`ParamMap::SubArc`, `crates/geom-brep/src/contact.rs`) and the
rational row's weight at the rim's end are the first places to look.

**Done when** the lens body at `Interval` reads its edges as at `f64`.

## Read 2026-12-26 (nothing run)

Do the places named to look still stand? One does not: `ParamMap` (`crates/geom-brep/src/contact.rs`) has
only `Affine` and `HalfAngle` now, and no `SubArc` is left in `geom-brep`. So the probe's numbers are of an
older reader and need taking again.
Where the `inf` comes from: `norm_bounds` clamps each `down` form's lower bound at zero and takes
`most = sqrt(uhi / dlo)`, so `most` is unbounded as soon as one `down` form's hull reaches zero or below.
`Norms::magnitude` answers zero only for a bound that `select_le_zero` takes as zero; any other times an
unbounded `most` is unbounded. `end_read_factor` asks exactly that of the coefficients below the order.
Likely, then: at `Interval` a coefficient that is zero at `f64` is a narrow bracket about zero, and is not
taken as zero, so the lower orders are never conceded. The next step is to print, on the end piece, the
hulls of `down` and the first coefficient of `sine` at both scalars.

## 2026-12-29: its test passes with the refusal on

`lens_walls_hold_against_themselves_moved_off_the_origin_at_both_scalars`
passes at 1e-9, 1e-6 and 1.37e-12 with an unread edge refused at rest (the
count on `an-unread-edge-is-left-unmarked-not-refused-at-rest`), so all of the
lens's edges are read at `Interval`. That looks like this row's **Done when**. What mended it
was not looked for. It no longer blocks the refusal.

## Closed

2027-01-02, by the run above: every edge of the lens body at `Interval` is
read, at three eps. What mended it was not looked for.
