---
id: the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound
kind: unit
title: BOUNDARY_CLEARANCE becomes half a step, the value nobody chooses, once a boundary run has its bound
status: open
opened: 2026-11-16
priority: P2
cost: M
---



Ev's answers on PR 6966 (2026-11-16): "1/4 or something now with a plan for 1/2 later could work", and, shown that 1/4 refuses faces main meshes, "ah sure the specific temporary value doesn't matter". This row is the plan.

## What it is

`trimmed::BOUNDARY_CLEARANCE` is 1/16 of a lattice step, a temporary quality constant (`crates/mesh/README.md`, the constants of `[mesh.sizing]`). At 1/2 the rule needs no number: a lattice node is not laid where the boundary crosses the node's own cell. The unit sets it to 1/2 and removes the constant's "debt" wording from the page.

## Why it waits

A triangle beside the boundary reaches `1 + BOUNDARY_CLEARANCE` steps, and nothing bounds a triangle on a boundary run but the headroom. Measured by the unit that builds the rule, over 550 analytic trimmed faces on main as of 2026-11-16, the worst certificate in cell bounds, where `UNPROVED_HEADROOM` allows 2: 1.81 with no clearance and at 1/16, 1.93 at 1/8, 1.98 at 1/4, where plain cylinders cut by a steep plane refuse `CertificateExceeded`. (The three designers' table, on their own 486 faces, read 1.06 with none and 2.21 at 1/2: their corpus missed the faces main meshes closest to the limit.) `one-containment-lemma-for-an-oblique-boundary` writes the bound as a function of the reach, and then the lattice is sized for a reach of 1.5 steps beside the boundary by the theorem and not by a factor.

The constant is not raised toward 1/2 in steps: each step buys refusals of faces that mesh today and proves nothing.

## Done when

The constant is 1/2 and stated on the page as the rule's own value; the table is re-measured over every trimmed face the suite builds with no face refusing; the goldens that move are named with why each new mesh is right.

## Unblocked (2026-11-23)

`one-containment-lemma-for-an-oblique-boundary` closed as not owed: every chart-lane face sizes at δ and a triangle read over δ adds a point (`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta`, `correction::MAX_CORRECTION_ROUNDS`). So the clearance no longer waits on a bound. It becomes a measurement: at 1/2, over every trimmed face the suites build, how many faces refuse, how many correction rounds the larger triangles beside the boundary ask, and what that costs against 1/16. The measurement above was taken at the old headroom of a half; it is to be taken again at δ.

- 2026-11-23 — (TESSLANE, `tesslane/certificate-decides`) **Owner and order.** The measurement is TESSLANE's. It is taken on main after `a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta` has landed and been integrated with `tesslane/join-split` (PR 7573), since both change which triangles stand beside the boundary; it is not dispatched before that, and it has no date of its own until then.

## The clearance and the angular cap (2026-12-08)

A boundary triangle on a lattice face reaches `1 + BOUNDARY_CLEARANCE` steps, and on an angular axis a step can be as wide as the cap (`sizing::MAX_ANGULAR_TURNS`), so the two multiply: a quarter turn is passed at N = 5 pieces a turn with the clearance at 1/16 (86.4° × 17/16 = 91.8°), and at 8 it is 53.8° today and 75.9° at a half. `how-few-pieces-a-turn-the-angular-cap-can-allow` weighed whether that reach holds N up and found it does not: those faces are triangulated by `TrimmedFace::attempt`, which cures a fold by adding a point. Whoever moves the clearance reads that row first, and counts the fold rounds a face takes before and after.
