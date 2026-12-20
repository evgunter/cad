---
id: the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier
kind: issue
title: The one-shared-vertex arm and notch_apart read a zero at a shared vertex by membership where the vertex may lie a tolerance off a face's carrier
status: dispatched
opened: 2026-12-15
priority: P1
cost: M
---


## Finding

Found by review A of PR 9408 (`embedchart/straight-rounding-review-a` `e5fb8b1320`, `review-a/faces.py`: a 50-digit check outside the kernel), filed by the straight-rounding lane.

- **The defect, as measured on the new rule.** `parted_at_its_vertex` (`crates/topo/src/injective.rs`) builds a plane through a shared vertex `V`'s stored point and lists `V`, so `sign_on` reads a zero at `V` (a corner's point, `Zero::Point`; a side through `V`; a collapsed side) as `ψ = 0` by membership. Where `V` lies a tolerance off a face's carrier, the corner that face's chart presents sits that far off `V`, where `ψ` is not zero.
  - On PR 9408's first head, 3 sweep bodies whose faces really meet 1.0–2.1e-9 off the shared edge were certified `Embedded` this way: `near_tangent_pierce_poses`, Ltop e2 a13 cube∖prism (2v1/9v5 @21v1), Lbot e2 a9 prism∪cube (10v3/13v3 @22v3), and Lmirror e2 a9 cube∖prism (2v1/14v1 @22v1). In each, `V` lies ε off the cube face's plane.
  - No module concession covers it. The vertex-off-carrier concession is for a conic's ends only (the module doc's separator concessions).
- **What PR 9408 does.** `first_order` now tags a piece for the new rule only where `V` is decided on both faces' carriers (`on_both_carriers`: each implicit at `V` does not exclude zero), and otherwise the pair refuses.
- **What it leaves.** The one-shared-vertex arm (now a caller of `parted_at_its_vertex`, every piece tagged) and `notch_apart` (its second piece tagged) read the same membership without that decision, as they did on main before PR 9408. No witness of a false certificate through them is known. They are the same mechanism, so the hazard is the same.
- **The fix, fail-closed.** Apply `on_both_carriers` to both callers, and re-measure what they certify. Faces with no implicit (`Spindle`, `Nurbs`, `Approx`) then decide nothing: a spline chart's collapsed side at `V` (the arm's measured sphere and spline poles) would refuse, unless `V` is decided on the spline's own reading (`vertex_at_singular_point`). Measure that before landing.
