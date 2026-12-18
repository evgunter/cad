---
id: limb-2s-rounds-run-past-the-decision-at-box-family-scalars
kind: issue
title: At box-family scalars, limb 2's rounds run past where they stop improving the decision: certified Sym<Interval> edges 10 to 40 times slower
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [9029]
---


Filed by PR 9029 (`oneround/hull-stop`) at its review's MINOR 3.

Limb 2's rounds (`geom_brep::pcurve_cache::projected::offset_rounds` over
`geom_brep::ssi::certify::subdivide`) now stop only on the crate's stop rule
(`crate::descent`): two idle rounds, nothing left to halve, or the work budget.
The deleted rounding floor had ended most rounds at a box-family scalar
(`Sym<Interval>`, a parameter box) after two hulls, because the composite's
spread over the box held the bound up. Those rounds now run on to the stall.
At such a scalar limb 2 decides on the composite's enclosure `[floor, upper]`
with its free-parameter identity (`edge_nurbs::limb2_enclosure_as`), so the
extra rounds rarely change the decision. No outcome moved.

The review's measurement, a release build of base `f4e31c25f8` against head
`546c6dd8a7`, the same probe on both:
- summed over 1,034 bodies (rims, sphere and torus circles, ellipses,
  Villarceau arcs and lines, at the origin and at the 300, 600 and 900 m
  corners, at ε 2e-13, 1e-12, 1e-9 and 1e-6, at `f64` and at `Sym<Interval>`
  with radius or position boxes): 3.53 s → 12.24 s;
- 164 bodies over 10× slower, nearly all plane × cylinder rims at a box
  scalar;
- a rim of radius 50 at the (300, −300, 300) corner, position box ±1e-2,
  ε 2e-13: 3 ms → 95 ms;
- a rim of radius 450 with a radius box ±1e-7, ε 2e-13: 3 ms → 119 ms.
In the suite, the PR's hosted probe saw the same at box-scalar rows (for
example `edge_nurbs::tests::a_parameter_derived_circle_on_its_cylinder_certifies_the_box_in_one_leaf`,
0.011 s → 0.13–0.21 s). A body with many such edges pays this per edge.

## Done when

At a box-family scalar, limb 2's rounds end where the decision they feed
can no longer change, read off the rounds' own iterates and the decision's
inputs (no number standing for rounding, per geom-core's "Float rounding",
"Where an iteration stops"), and the review's battery is re-timed: no
outcome moves, and the box-scalar rims return to within a small factor of
their old cost.


