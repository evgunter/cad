---
id: a-cones-hyperbola-or-parabola-section-is-minted-as-a-projected-row-over-a-spline
kind: issue
title: A cone's hyperbola or parabola section is minted as a Projected row over a Nurbs carrier while it is an exact conic; FocalSection takes ellipses only
status: open
opened: 2026-12-03
priority: P2
cost: M
---


## Finding

From `embedchart/chart-image`'s review (PR 8050). A plane section of a
cone is an exact conic, and the cone's chart has an exact closed form
for its image, the `FocalSection` image (a Kepler azimuth about the
axis, which is the section's focus line, and a harmonic slant). The
mint takes ellipses only: `geom_brep`'s tilted-section class
(`pcurve_cache.rs`, `derive_class_zero`'s `Curve3::Ellipse` arm) reads
`1 − e > 0` "because this arm takes only a `Curve3::Ellipse`
(`|e| < 1`)". A hyperbola or parabola section has no `Curve3` conic
variant, so it is stored as a `Nurbs` carrier (a rational quadratic)
and its image on the cone is a `Projected` row: an enclosure read per
piece, its pieces' branches decided over the span only, not defined
past its span (`Pcurve::extends_past_span`).

Where it bites: the two cone cavities
(`sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`,
`shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`). Their
cone face's corner at the hyperbola is read by a run past the row's
end, which a `Projected` row cannot give, so the pair refuses
`Structural` (PR 8050's design question, answered on a separate unit).
An exact `FocalSection` row for the hyperbola would be a closed form,
defined past its span.

## What a fix needs

A conic carrier for a hyperbolic or parabolic section, or a mint that
recognises a rational quadratic lying on a plane through a cone as its
section, and a `FocalSection` image for `|e| ≥ 1` (the azimuth's form
changes at `e = 1`: the true anomaly is bounded by the asymptotes).
Rows for the image's box and rate at both scalars, as `rate_rows` has
for the ellipse.

## Read 2026-12-26 (nothing run)

Still so on current main. `derive_class_zero`'s cone arm in
`crates/geom-brep/src/pcurve_cache.rs` still says "this arm takes only a
`Curve3::Ellipse` (`|e| < 1`)", and `crates/geom/src/curves.rs` names no
hyperbola or parabola.

One cost the list above leaves out: the arm's own numbers assume an ellipse. It
reads the axis ratio as `√(1 − ecc²)`, forms `beta = ecc / (1 + ratio)`, and
weighs its two readings of `ecc` by `(1 − rise²)³`. At `|e| ≥ 1` the root is not
real and the weight is zero or negative, so a hyperbola needs its own
derivation there, not only a wider match on the carrier.
