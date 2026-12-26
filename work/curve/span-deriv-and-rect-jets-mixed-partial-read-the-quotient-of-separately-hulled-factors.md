---
id: span-deriv-and-rect-jets-mixed-partial-read-the-quotient-of-separately-hulled-factors
kind: issue
title: NurbsCurve3::span_deriv and rect_jet's S_uv still enclose a rational derivative as the quotient rule over separately hulled factors, which reads a swept circle's 45-degree cells several times their range
status: open
opened: 2026-12-10
priority: P3
cost: M
---


## Finding

Filed by EMBEDWALK for NURBS (`rect-jet-quotient` lane, 2026-12-10), the
sweep of `rect-jets-rational-quotient-reads-a-swept-circle-walls-partials-two-to-four-times-wide`.
That row's fix reads `rect_jet`'s `S_u` and `S_v` as the hull of the
coefficient ratios of `N_d/W²` over the meet
(`crates/geom/src/surfaces/nurbs.rs`, `quotient_slopes`), met with the
old reading. Two siblings still read only the quotient rule over hulls
taken one factor at a time (`crates/geom/src/net.rs`, `rational_slope`
and `rational_mixed`):

- `NurbsCurve3::span_deriv` (`crates/geom/src/curves/nurbs.rs`,
  `read_span_deriv`): `C′ = (B′·w − B·w′)/w²` over the restricted
  piece's hulls. On the 45° cells of a quarter torus (tube `0.025`
  about a `0.14` circle, the tour spring's wire and coil) the surface
  form of the same reading was `1.4×` to `15×` the sampled range
  (median `4.7×`); the curve's is unmeasured but has the same
  dependency (`B`, `B′`, `w` and `w′` hulled apart).
- `rect_jet`'s third output, `S_uv` (`restricted_jet`,
  `net::rational_mixed`), unmeasured.
- `geom-brep`'s `net_rate` (`crates/geom-brep/src/pcurve_cache/rate.rs`,
  the rate of one Bézier stretch): `C′ = (A′ − C·w′)/w`, with `A′`,
  `w′`, `C` and `w` each in its own control hull. This one is on
  CURVE's ground (`geom-brep`) and goes with this row, unmeasured.

Already filed elsewhere, the same class: the cell-range tangent hull of
`geom-brep`'s `props/quad/trimmed.rs`
(`quad/a-rational-charts-tangent-hull-refuses-monotone-pieces`).

## Owed

Each reading's width against its sampled range on a rational arc, and
where the gap is real, the convex-combination form there too:
`geom_core::spline::derivative`'s module docs carry `C′ = N/W²` for the
curve and `S_uv = M_uv/W³` for the patch. The curve has no
restriction of a span's quotient to a sub-range (the surface's is
`CellFirstQuotients::cut_pieces`), so that is part of the cost. Who
reads `S_uv` off `rect_jet` decides whether it is worth it: the
monotone arm reads `S_u` and `S_v` alone.
