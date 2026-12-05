---
id: a-rounding-bound-leaves-its-home-as-a-bare-scalar
kind: issue
title: A rounding bound leaves geom_core::running as a bare scalar, and a Rounded's fields are public
status: open
opened: 2026-12-05
priority: P1
cost: H
design: true
---

Found by the review of `oneround/rounded-fields` (PR 8247), which moved
every hand combination of a `Rounded`'s `.error` it found into doors of
`geom_core::running` and stopped there: the doors that read several
bounds at once (`summed_bound`, `widest_bound`, `weighted_bound`,
`box_drift`, `euclidean`, `Tracked::net_drift`) hand the bound back as a
bare `T` or `f64`, and each caller combines it by hand one step later:

- `curve_face::circle_roots::harmonic_roots_as`: `at_root / slope + phase
  + rounding_charge(τ)`, `phase` the `summed_bound` of
  `implicit::circle_sphere_harmonic`, carried as `phase_error` and
  `phase_noise`;
- `pcurve_cache::incidence::anchored`'s slack: `slack +
  rounding_charge(2·reach)`, then over the chart's lever;
- `pcurve_cache::spline_incidence`'s floor: `gap − read − cut`;
- `curve_face::pose::harmonic_constant_as`: `a1 + noise`
  (`work/splice/a-coaxial-harmonics-constant-reading-widens-by-the-extremes-bound-by-hand.md`);
- `topo::boolean::slit`: `residual.abs() − noise`, `noise` being
  `FirstHarmonic::noise()` handed out of `geom_brep` by
  `conic_quadric_noise`.

`summed_bound([x])`, `widest_bound([x])` and `box_drift([[x]])` are each
`x.error`. `scripts/gates/rounded-bound-reads.sh` registers every such
exit with what combines it next, which records the shape without closing it.

The same holds of the per-value doors that return a scalar: 16
`magnitude()`, 7 `room()`, 7 `toward_zero()` and 7 `upper_end()`
production calls outside `geom-core` (counted by that review), most
followed by hand arithmetic in `piece.rs`, `half_angle.rs`,
`pair_section/gap.rs` and `intersect.rs`. And `Rounded`'s fields are
public: 34 `Rounded {` construction lines outside `geom-core` (tests
included) vouch for a bound formed elsewhere.

What closes it is a design: a bound that leaves the home as a type whose
arithmetic the home owns (a margin's door that takes the `Rounded`, as
topo's `Margin::less_floored` takes a cut; a sum or difference of
bounds charged by the home), and `Rounded`'s fields private to the home,
with the vouchers through a named constructor. It binds every caller of
`running` and the `Margin` doors, so it is weighed as a design fork
before it is built.

