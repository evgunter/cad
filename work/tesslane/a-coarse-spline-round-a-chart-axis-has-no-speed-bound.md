---
id: a-coarse-spline-round-a-chart-axis-has-no-speed-bound
kind: issue
title: a spline carrier with a span as wide as its turn round a chart's axis has no projected speed bound, where halving the span would give one
status: closed
closed: 2026-12-04
opened: 2026-12-02
priority: P3
cost: M
---


Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(branch `tesslane/projected-spline-trims`).

## What

A projected net's speed bound reads, on each knot span the edge overlaps,
the lever of that span's own `p + 1` controls' box
(`geom_brep`'s `speed::net_stretches`). A span whose box reaches the
chart's singular set (the axis; a torus's core circle) reads no lever, and
the bound refuses `NoSpeedBound::ThroughSingularSet`, though the curve on
that span may stand clear of it. The mesh then refuses the face:
`SphereTrimShape { ThroughPole }` on a chart with singular rows,
`UnsupportedCurve` on a torus.

Restricting such a span to halves (and again, while a half's box still
reaches the set) would give each half a lever wherever the curve is clear.

## Witnesses

- `pcurve_cache::speed_net_rows::a_span_as_wide_as_its_turn_round_the_axis_refuses`:
  a flat ring of 6 controls 0.29 from the axis, on a cylinder, cone, sphere
  and torus chart.
- A one-span rational quarter of a unit sphere's equator
  (`mesh::chords`' `a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses`
  builds it): its three controls box the axis.

No body the kernel builds today carries one: a fitted section has 160 to
2937 controls on the bodies measured, and the nearest a boolean builds to
a pole (a rod's wall 1e-6 m from it; 1e-7 refuses in the section) still
reads a lever on every span. An adopted or authored coarse spline edge on
a sphere, cone or torus face would.

Measured for what it buys on fitted sections: cutting each span 8 ways
brings the bound from within 5% of the sampled speed to within 0.1%.

## Closed (2026-12-04, the fix pass of PR 8033)

The stage-1 ruling that left this filed is superseded: a coarse net on a sphere face is one a user can have (the textbook one-span rational quarter of a parallel, which `step-import` mints as a `Curve3::Nurbs` edge), and its refusal read `SphereTrimShape { ThroughPole }` for a circle on the equator.

**The cure built**: `speed::net_stretches` reads the lever off the net RESTRICTED to each part of the asked span, the parts cut at the net's knots and at the image's own piece breaks (`projected::piece_controls` at `Interval`), in place of a knot span's control window. The image's pieces are the cuts this row asked for: the mint already halves a carrier until each piece's radial hull stands in an open half-plane.

**Measured**: the quarter parallel at latitude 0°, 45° and 80°, at ε 1e-9, 1e-6 and 1e-12, answers where the window refused: azimuth 2.343 over the quarter where the image moves at 1.657 (√2), 1.810 over its middle fifth. On a search of 24,480 asks over drawn nets the restricted reading answers 22,725 where the window answered 20,614, with no ask under the image's true speed. On the corpus of fitted sections it is never above the window's bound (0.991 to 1.000 of it) and every triangle count is the same.

**What is left**: a part that no piece break and no knot cuts, whose restricted box still reaches the axis, refuses `ThroughSingularSet` as before (`speed_net_rows::a_net_through_the_axis_refuses` holds the true case). On a minted image each piece stands off the axis, so that should be a curve through or within rounding of the axis only; that the restricted box of a part inherits the mint's sector condition at every scalar is not proved, and the refusal stands for where it does not. No halving of a part was built, and none is asked for here unless such an image is found.

Of the two witnesses this row named, the ring on 6 controls is no longer a row (it was not re-measured under the restriction), and the quarter of the equator is `speed_net_rows::a_rational_quarter_of_a_parallel_is_bounded_across_its_piece_break`.
