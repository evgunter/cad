---
id: a-foots-steep-lever-leaves-out-the-tangents-own-rounding
kind: issue
title: A foot's steep lever leaves out the tangent's own rounding: a small feature far from the origin rounds its residual hundreds of times past the few units charged
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found on 2026-12-23 by the review of PR 9957, and true of the lever before that PR and after it.

`geom::one_foot`'s `steep` (`crates/geom/src/curves/one_foot.rs`) charges the residual `C'·(q − C)`, per unit of `|C'|`, a few units in the last place of `L = ‖hull‖∞ + |q − C|`, and the root's place `L ÷ s`. That covers the rounding of `C`, of `q − C` and of the product. It leaves out the rounding of `C'` itself. `C'` is a difference of control points over a knot span, so it rounds at the points' magnitude, and `q − C` multiplies that error: about `u·‖C‖∞·|q − C| ÷ (h·|C'|)` per unit of `|C'|`, `h` the knot span. The part left out is larger than `L` by `|q − C| ÷ (h·|C'|)`: how many times farther off the point stands than the spline's own feature is long.

## Measured

The scatter of the `f64` residual about its line over 400 adjacent floats, as a length along the carrier, in units of `u·L ÷ s` (clamped cubics of twelve control points, `geom` at the debug profile). Only places where the distance has a minimum, so the pose can be steep:

| carrier | `q` off the carrier | units | metres |
|---|---|---|---|
| a 1 m wiggle at the origin, or 900 m out | 1 mm or 1 m | 0.7 to 4.0 | up to 6.4e-13 |
| a 1 mm wiggle 900 m out | 1 mm | 2.7 to 4.0 | up to 6.6e-13 |
| a 1 mm wiggle 900 m out | 1 m | 1279 to 1675 | up to 9.4e-13 |
| the same at uneven weights | 1 m | 2420 to 2487 | up to 1.9e-11 |

The slope `s` is large at those places, so the lengths stay small: 1.9e-11 m is the worst seen, at a lever (70 m) well inside the session box, so the foot is posed steep and nothing charges it. No verdict is known to be wrong.

The scale the lever reads does not matter here: the hull's and the control net's give the same figures. The probe is `probe_residual_rounding_against_the_lever`, on the branch `scalar/review-foot-scale` (`23b072b78`), in `one_foot/rows.rs`.

## Fix

Charge `C'`'s rounding in the lever: a bound on it from the carrier (a spline's from its net and knot spans, a conic's from its radius) times the gap, beside `L`. Or say in `steep`'s doc which feet the claim covers, and pose the others shallow.

**Row:** the residual's measured scatter stays within the units the doc states, on the small wiggle far out.
