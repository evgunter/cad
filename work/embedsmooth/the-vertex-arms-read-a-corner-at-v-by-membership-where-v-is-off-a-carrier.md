---
id: the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier
kind: issue
title: The one-shared-vertex arm and notch_apart read a zero at a shared vertex by membership where the vertex may lie a tolerance off a face's carrier
status: closed
opened: 2026-12-15
priority: P1
cost: M
branch: embedsmooth/vertex-arms
closed: 2026-12-20
pr: 9701
---


## Finding

Found by review A of PR 9408 (`embedchart/straight-rounding-review-a` `e5fb8b1320`, `review-a/faces.py`: a 50-digit check outside the kernel), filed by the straight-rounding lane.

- **The defect, as measured on the new rule.** `parted_at_its_vertex` (`crates/topo/src/injective.rs`) builds a plane through a shared vertex `V`'s stored point and lists `V`, so `sign_on` reads a zero at `V` (a corner's point, `Zero::Point`; a side through `V`; a collapsed side) as `ψ = 0` by membership. Where `V` lies a tolerance off a face's carrier, the corner that face's chart presents sits that far off `V`, where `ψ` is not zero.
  - On PR 9408's first head, 3 sweep bodies whose faces really meet 1.0–2.1e-9 off the shared edge were certified `Embedded` this way: `near_tangent_pierce_poses`, Ltop e2 a13 cube∖prism (2v1/9v5 @21v1), Lbot e2 a9 prism∪cube (10v3/13v3 @22v3), and Lmirror e2 a9 cube∖prism (2v1/14v1 @22v1). In each, `V` lies ε off the cube face's plane.
  - No module concession covers it. The vertex-off-carrier concession is for a conic's ends only (the module doc's separator concessions).
- **What PR 9408 does.** `first_order` now tags a piece for the new rule only where `V` is decided on both faces' carriers (`on_both_carriers`: each implicit at `V` does not exclude zero), and otherwise the pair refuses.
- **What it leaves.** The one-shared-vertex arm (now a caller of `parted_at_its_vertex`, every piece tagged) and `notch_apart` (its second piece tagged) read the same membership without that decision, as they did on main before PR 9408. No witness of a false certificate through them is known. They are the same mechanism, so the hazard is the same.
- **The fix, fail-closed.** Apply `on_both_carriers` to both callers, and re-measure what they certify. Faces with no implicit (`Spindle`, `Nurbs`, `Approx`) then decide nothing: a spline chart's collapsed side at `V` (the arm's measured sphere and spline poles) would refuse, unless `V` is decided on the spline's own reading (`vertex_at_singular_point`). Measure that before landing.

## Closed

The corner's point, the defect this row measures, was closed for both callers by PR 9461 (EMBEDCHART's keel E, after Ev's ruling on PR 9439), not by `on_both_carriers`: that PR retired `on_both_carriers` and made `sign_on` read a corner at a listed vertex (`Zero::Point`) by `ψ`'s value at the corner as presented, over `|∇ψ|`, decided within ε. `first_order`'s vertex rule, the one-shared-vertex arm and `notch_apart` all read it there through `parted_at_its_vertex`. So the fail-closed fix the row asks for is not applied: it would bring back the reading PR 9461 retired, which refused the keel.

This branch pins the two callers this row names and measures them.

- **Pinned, red on the membership reading.**
  - `the_one_shared_vertex_arm_reads_a_corner_by_its_value_and_slide_within_the_band`: the arm's only unit witness, the wedge plane against a cone at its apex. The plane face's corner is moved `k·ε` off the vertex while the cone's apex stays at the vertex.
  - `a_notchs_second_piece_reads_its_corner_by_its_value_and_slide_within_the_band`: the fat bar's notch, read by `notch_apart` alone. `V` is moved `k·ε` off the end square's plane, as review A's bodies hold their vertex off the cube face.
  - Under the membership mutant (a listed vertex read zero by membership, PR 9461's own mutant), both go red, and only on the legs past ε.
- **Measured: what the two callers certify, and what they would under membership.** Both readings were run side by side at every ask through either caller, over `topo` and `sweep`, every test including the slow set.
  - No ask outside the new rows changes verdict.
  - The arm certifies 459 asks. Its pieces are a plane's corner at `V` against a cone's collapsed apex, a side through `V` on a cone, cylinder or torus against a corner at `V`, or two collapsed apexes.
  - `notch_apart` certifies 170 asks, all in `a_torus_wall_corner_against_its_cutting_plane`.
  - No sphere pole and no spline chart's collapsed side is certified through the arm in these suites.
- **What still reads by membership, and why it is not this defect.**
  - A collapsed side at `V` (`Along::at`) is presented only where `V`'s stored point is decided within the band of the chart's singular point (`singular_ends`, by `vertex_at_singular_point`). Under a plane through `V`'s stored point, the collapse's distance off the plane is therefore within ε: the slab PR 9461 concedes for a corner. This is the module docs' last concession. No spline or pole reading changes, so none newly refuses.
  - A side through `V` (`Zero::Through`) is read under a plane or sphere built on its named edge's own line or circle (`planes_through`), not on `V`'s stored point, so `V`'s offset off a carrier does not enter it.
