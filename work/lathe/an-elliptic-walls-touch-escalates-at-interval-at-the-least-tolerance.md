---
id: an-elliptic-walls-touch-escalates-at-interval-at-the-least-tolerance
kind: issue
title: A round wall's touch with a flat oval one reads undecided at Interval at the least tolerance, and its slow row is red there
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P2
cost: E
---

`an_elliptic_cylinder_wall::a_walls_touch_is_a_ruling_all_round_at_every_scalar`
(`crates/geom-brep/tests/an_elliptic_cylinder_wall.rs`, in the slow set) fails
at ε 1.37e-12: at `Interval`, the section of semi-axes `(3, 0.25)` touched at
azimuth 0 by a circle outside it escalates at `EdgePairPose::TouchSpread`, its
margin enclosed in `[0, 6.9e-12]`. It passes at 1e-6 and 1e-9. Seen the same at
`fa5279003`, the head of PR 10812 that `lathe/split-elliptic-wall` was cut from.

The nightly runs the slow set at every ε, so this is a red nightly once PR
10460 lands.

## Done when

The row passes at the three tolerances, or asks at the least one what the
scalar can answer there and says so.

## Closed: the reading was too loose here, and the row asked too much elsewhere

**The reading.** The touch is well conditioned: the oval's tip bends at a radius
of 0.02, so rounding moves the contact by far less than the least tolerance.
The bound was wide because `curve_pair::pose` took the touch's spread, an angle,
to metres at the ellipse's top speed anywhere (3 m a radian), where the carrier
runs at 0.25 at its tip: twelve times too much. It now takes the top speed over
the stretch the touch can lie on (`Conic::speed_over`), which bounds it as well.
Held by `curve_pair::touch_spread_rows::a_touch_at_a_flat_ellipses_tip_is_held_at_the_speed_there`.

**The row.** With that fixed, three other poses of the 12 : 1 section stay
undecided at `Interval` at the least tolerance, where an enclosure is as wide as
the band. The row now says so and admits those three and no more. They are
`a-foot-on-a-flat-ellipse-is-bounded-wide-at-interval`. At 1e-9 and 1e-6 its
claim is unchanged, and at `f64` and `Dual` it is unchanged at every tolerance.
