---
id: an-elliptic-walls-touch-escalates-at-interval-at-the-least-tolerance
kind: issue
title: A round wall's touch with a flat oval one reads undecided at Interval at the least tolerance, and its slow row is red there
status: open
opened: 2026-12-25
priority: P2
cost: S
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
