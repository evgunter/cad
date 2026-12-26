---
id: a-circle-on-a-torus-that-is-no-line-of-curvature-has-a-loose-drift-bound
kind: issue
title: Along a circle that lies on a torus as neither a parallel nor a meridian, the bound on κ_rel's drift is 44 times the drift or more
status: open
opened: 2026-12-26
priority: P4
cost: M
---

Filed with the bound itself (`crates/geom-brep/README.md`, "How far `κ_rel`
drifts along a circle"; `crates/geom-brep/src/tangent/drift.rs`).

## Finding

`curvature_rate` bounds the speeds `Θ` round the axis and `Φ` along the
profile, and their rates, each apart. Along a parallel or a meridian one of
them is zero and the bound is close. Along a Villarceau circle both are of the
circle's size and move together, so what cancels in the true rate does not
cancel in the bound. The circle of radius `R` centred `(0, r, 0)` on the axis
`(−r/R, 0, √(1 − r²/R²))`, on the torus `(R, r)` about `z`, over its whole turn
at ε 1e-9, by an independent script (the true rate from finite differences of
the normal field):

| `R`, `r` | largest curvature across it | true rate a radian | bound | ratio |
|---|---|---|---|---|
| 1, 0.8 | 2.75 | 3.60 | 159 | 44 |
| 1, 0.5 | 1.67 | 0.424 | 41.6 | 98 |
| 1, 0.25 | 3.80 | 0.0709 | 14.7 | 208 |
| 1, 0.1 | 9.91 | 0.0102 | 16.5 | 1,600 |
| 1, 0.05 | 20.0 | 0.00251 | 29.9 | 11,900 |
| 5, 0.1 | 10.0 | 0.0000809 | 14.4 | 178,000 |

## Why it is low

Nobody is known to need it. The tube refuses typed (`TubeNotSeparated`), and no
two different planes, cylinders, cones, spheres or ring tori touch along such a
circle: every circle on the first four kinds is a line of curvature, surfaces
that meet at a constant angle share their lines of curvature (Joachimsthal),
and two tori touching along a Villarceau circle of each would need a second
planar curve at a constant distance from it along the normal, which a scan of
distances to six tube radii on each side, over four tori, does not find. A
short arc within ε of two surfaces is reached by its step.

A spline face is no operand of this bound. The row is re-ranked if a carrier
that is a circle of this kind is ever a certified touch.

## Done when

The bound on the exact circle above is within a few times the true rate, or
the class is shown to have no reader and the row closes on that.
