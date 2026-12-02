---
id: a-coarse-spline-round-a-chart-axis-has-no-speed-bound
kind: issue
title: a spline carrier with a span as wide as its turn round a chart's axis has no projected speed bound, where halving the span would give one
status: open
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
