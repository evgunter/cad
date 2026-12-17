---
id: the-curve-pair-walks-tangency-floor-assumes-a-quadratic-parting
kind: issue
title: The curve-pair walk's tangency floor assumes the two curves part quadratically, so an osculating or higher-order contact runs its piece budget out
status: open
opened: 2026-11-29
priority: P3
cost: E
---


Found by SPLICE's `splice/seam-on-edge` sweep (the off-face reading's
floor class). Unmeasured here: no witness reaches it yet.

## What

`geom_brep::curve_pair::walk`'s `floor` (`crates/geom-brep/src/curve_pair/walk.rs:623`)
cuts pieces near a tangency down
to `geom_core::bisect::tangency_floor(1/(κa + κb), escalate)`
(`crates/geom-core/src/bisect.rs:163`), an eighth
of `√(ρ·escalate)`. The doc of `tangency_floor` sizes that from two
curves that part quadratically over the radius `ρ`: within `escalate`
over a half-length of about `√(2ρ·escalate)`. `1/(κa + κb)` is a lower
bound on that radius, so the floor is never too coarse. But where the
curves osculate (their curvatures agree at the touch), or meet to a
higher order, they stay within `escalate` over a stretch far longer
than `√(2ρ·escalate)`, and that stretch is cut into stretch/floor pieces.

The same shape in `topo`'s off-face reading (`boolean::carrier_touch`,
`crates/topo/src/boolean/carrier_touch.rs:99`)
ran its `PIECE_BUDGET` out on two witnesses: a tube seam meeting a
cylinder to fourth order (`f = 2.25·t⁴`) and klein's loop seam, whose
contact with the bulb's neck has a parting radius about a hundred times
the reach. There PR 7876 settled a piece by a second certificate (its ball off the
face) at its own scale. That closed the budget half only: both witnesses
still stop where they stopped on main, at the end their seams share with
the face's edge, which waits on `[ev]` PR 7887. For the curve-pair walk the
question is what settles a piece in a long in-band stretch other than
the floor: a stretch along which the two curves run together is a
meeting window, and the walk may already read it so.

## Owed

Measure with a pair that osculates (two circles of one radius tangent
internally, or a circle and a spline matching its curvature at the
touch) whether the walk refuses `Exhausted` where it could answer a
window.
