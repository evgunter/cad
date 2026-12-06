---
id: cylinder-cylinder-cylinder-arm-convex-side-has-no-body-row
kind: issue
title: The CylinderCylinderCylinder arm's convex side has no body row: only an arm-level equation row covers it
status: closed
opened: 2026-11-29
priority: P1
cost: E
closed: 2026-11-29
branch: strut/ccc-convex-row
pr: 7879
---


`BlendArm::CylinderCylinderCylinder` (`crates/sweep/src/blend/arms.rs`,
chosen in `blend/battery.rs` `ruling_arm`, built in
`blend/open/ruled.rs`) has an end-to-end row only on its CONCAVE side:
two rods fused along a common ruling, built either by extrude or by
union (`crates/sweep/tests/a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`,
ΔV = +2·A·L). The convex side (the ball rests inside both cylinders,
with material inside each) is covered only by the arm-level equation
row in `crates/sweep/tests/verbs_arms2_arms.rs`. No body carries that
side's sheet crossing, its trimlines or its cut-off through
`fillet_edges`.

A natural consumer is the lens: the intersection of two parallel
extruded rods (`rod ∩ rod`). It can also be authored through the
extrude door as a profile of the two minor arcs. Its two creases are
convex cylinder–cylinder rulings ending in the two caps. The ball
centre sits at distance `R − r` from both axes, and the removed
section is a dart minus three sectors, in the same shape as the
concave row's closed form. A taker should check first that the
boolean builds the intersection, and that the cut-off arcs fit inside
the lens's thin caps at the chosen `r`.

## Closed

`crates/sweep/tests/a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`
carries the convex side on the lens of the two rods, built two ways:
the extruded minor arcs and `rod ∩ rod`. The battery reads
`CylinderCylinderCylinder`, convex, on both creases, and `fillet_edges`
builds tier-3 valid. `ΔV = −2·A·L` holds at `1e-12` against the
closed form `A = R²·ψ − (D/2)·(h − k) − r²·(π/2 − α)`. The concave
rows share the file's checker.
