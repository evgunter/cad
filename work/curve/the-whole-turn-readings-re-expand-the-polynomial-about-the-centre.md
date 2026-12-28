---
id: the-whole-turn-readings-re-expand-the-polynomial-about-the-centre
kind: issue
title: ConicPoly's whole-turn readings re-expand the polynomial about the centre, and every whole-turn reader in geom_brep decides on them
status: open
opened: 2026-12-13
priority: P2
cost: M
---


`geom::ConicPoly`'s whole-turn readings (`range_over_turn`,
`derivative_bound` / `fourth_bound`, `sup`, and `noise`'s use as their
slack) read the polynomial's harmonics, which `ConicPoly::harmonics`
(`crates/geom/src/curves/conic/polynomial.rs:632`) re-expands from
`(κ, σ)` about the stored point into `cos kθ`, `sin kθ` about the
centre. For an arc-held conic far from its centre that is the centre
form again, one crate down: its constant gathers terms of the
semi-axes' size, and every bound read off it is that size's rounding.

Every whole-turn reader in `geom_brep` decides on it (review 9150 r1/r2):

- the cone's `per` and `floor` (`implicit.rs`, `conic_cone_form`,
  `range_over_turn` at `:723` and `:756`);
- `conic_axis_distance_floor` (`implicit.rs:842`);
- `conic_quadric::apex_spread`'s scale (`per`);
- the ladder's `amplitude` (`half_angle.rs:380`, `ConicPoly::sup`);
- the subdivision's `fourth_bound` (`half_angle.rs`, `Terms::Poly`).

What is owed: whole-turn bounds read about the stored point (a
majorant over windows that keeps `κ² + σ²`'s identity, or the turn
split at the anchor and its antipode), so a far arc-held conic's
whole-turn readings hold at the arc's scale; then this file's charge in
`work/oneround/site-rounding-charges-owed-a-re-posing.md`'s
`far-centre` list goes.
