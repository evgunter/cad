---
id: a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell
kind: issue
title: A shell that leaves the other solid's boundary tangent to it, or by a spline face, refuses CoincidentShell
status: open
opened: 2026-12-27
priority: P1
cost: M
---


**The document**: a turned plate of radius 1 and height 1, united with the same plate that has a groove in its top, from
radius 0.4 to 0.6, whose two rims are rounded over by a radius of 0.1. Pinned by
`a_round_result_meets_its_own_operand_again::a_plate_that_leaves_a_groove_by_a_rounded_rim_refuses_typed`
(`crates/sweep/tests/`).

**Why.** Where no point of an uncut shell is off the other boundary, the shell is asked beside the lines along which it
can leave that boundary (`boolean::shell_witness`, `beside_edges`). The reading is first order: here the plate's top
leaves the grooved one's along the rounding's own tangent, so it reads as running along the boundary. A spline face gives
no reading either, since no point of its edge gives its normal (`join::held_normal`).

**What a cure may be.** The second order at the line: the face's bend against the other sheet's, square to the line.

**Done when** the union builds, and the row's pin with it.
