---
id: the-join-splits-a-side-through-a-pole-at-the-pole-vertex
kind: issue
title: the join splits a side whose straight midpoint lies on a sphere's pole axis at a foot on the pole vertex itself, and the patch holds a triangle on two copies of the pole
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Found by PR 8331 (TESSLANE, `tesslane/near-pole-circle`) on its ε 1e-12 leg.

## Measured

`mesh`'s `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes` (a ball of radius 0.3 and a rod of radius 0.1 whose wall stops 0.01 short of the ball's pole), the ball less the rod, δ 2·10⁻², at ε 10⁻¹² only. With PR 8331's chord schedule graded along each edge, `tessellate` refuses `UnresolvedWinding` on the ball's cap face, where the patches join (`crates/mesh/src/tessellate.rs`, the `first_unresolved` read after `crate::join::split`). On main alone (`ef8ec2442a`) the same cell meshes, and at ε 10⁻⁹ and 10⁻⁶ it meshes on both trees.

- The cap's boundary holds two chord points of the section, 19 at `(−1.49e-11, 0.29, −0.0768)` and 31 at `(1.49e-11, 0.29, 0.0768)`, opposite each other across the pole axis to 1.5·10⁻¹¹. The cap's triangulation joins them by a side that passes through the axis.
- The join splits that side at the foot of its straight midpoint on the face's surface (PR 7573's split). The midpoint is on the axis, so the foot is the pole: the split point lands at `(−4.8e-16, 0.3, −7.0e-18)`, a new mesh vertex 4.8·10⁻¹⁶ from the pole vertex `(0, 0.3, 0)` that the face already holds.
- The pieces include the triangle (19, split point, pole vertex), whose height is 4.8·10⁻¹⁶ against an allowance of 5.3·10⁻¹⁶. Its winding is inside the rounding, and the face refuses.
- The fold cure is not involved: the face runs no fold round, and the result is the same at fold budgets 6 and 32.

## What a fix supplies

A split whose foot coincides with a vertex the face already holds (within the rounding the winding check reads) should use that vertex, or not split the side. As it stands, the split mints a second copy of a point the patch already has.

## Pinned

`a_thin_rod_by_a_balls_pole_meshes` pins that one cell to the refusal at ε 10⁻¹² and stands it down, saying so (`spline_section_trims::every_op_meshes_but`). The pin goes red once the cell meshes.
