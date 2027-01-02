---
id: a-foot-on-a-flat-ellipse-is-bounded-wide-at-interval
kind: issue
title: A place on a flat ellipse is bounded at Interval as wide as the least tolerance, so a touch or a crossing there can read undecided
status: open
opened: 2026-12-25
priority: P3
cost: M
---

At ε 1.37e-12 and `Interval`, two walls that plainly cross can read undecided
where one is a flat oval. An ellipse of semi-axes `(3, 0.25)` and a circle of
radius 0.0104 that crosses it 0.02 m past a touch, at the oval's azimuth 2.5,
escalate on `geom::CarrierRead::Gap`, margin `[1.65e-12, 2.09e-12]`. At `f64`
the two crossings are found to 1e-15 m, and at 1e-9 and 1e-6 every scalar
decides them. Nothing is read wrongly: it is a refusal.

## Why, as far as it is traced

- `geom_brep::curve_pair::meet` solves on the circle. The root's angle comes
  back about 4e-11 rad wide, 4e-13 m, which is inside the band.
- The point is then read on the oval by its foot
  (`crates/geom/src/curves/on_carrier.rs`), whose gap is lengthened by the
  foot's certified reach. On a nearby pose that is `[0.82e-12, 1.06e-12]` for a
  point 4.6e-13 wide, so the reach is most of it. That it grows with the ratio
  of the semi-axes is a guess that was not measured.

A touch can meet the same limit. The circle that touches the same oval from
inside at azimuth 4 escalates on `EdgePairPose::TouchSpread` at 1.3732e-12,
0.2 % past the band's zero.

## Where it is held

`an_elliptic_cylinder_wall::a_walls_touch_is_a_ruling_all_round_at_every_scalar`
admits at most three undecided poses of the `(3, 0.25)` section, at `Interval`
at the least tolerance: the inside circle at azimuth 4, and the same 0.02 m past
the touch at 2.5 and at 4. It admits no wrong answer, and nothing undecided
anywhere else.

## Done when

That row admits no undecided pose at any tolerance or scalar.
