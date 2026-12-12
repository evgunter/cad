---
id: a-chord-point-lands-on-a-body-vertex-at-a-held-pierce
kind: issue
title: the chord pass mints a chord point 4.6e-16 from three body vertices at a held pierce point
status: open
opened: 2026-12-07
priority: P3
cost: E
refs: [8331]
---


Found by PR 8331's sweep for points the mesher constructs on a point it already holds (a probe over the chord pass's minted points, `chords`' pass, against every body vertex, at the run's ε).

## Measured

`sweep`'s `a_pierce_held_in_a_curved_face::a_plane_face_holding_the_pierce_over_a_cylinder_builds_in_every_op_and_order`, at δ 10⁻⁴, at ε 10⁻⁶ and 10⁻¹² alike: the chord pass mints a chord point at `(1.5, 0.9999999999999999, 1.0000000000000004)`, 4.6·10⁻¹⁶ from body vertices 1, 6 and 7 (three vertices at the one pierce point, the body's solids touching along a line there). The rounding allowance the winding read takes at that scale is 3.7·10⁻¹⁵, so the chord point is those vertices to f64. Twelve such mints over the row. The row passes: every op meshes, closed and within δ.

Across `mesh` whole (ε 10⁻⁹, 10⁻⁶ and 10⁻¹², slow set in) and `sweep`'s meshing modules (ε 10⁻⁶ and 10⁻¹²), it is the only chord point within the rounding allowance of a body vertex. The others within ε are `mesh`'s `winding_rows` frustum fixtures, whose rim is chorded finer than ε on purpose and whose points are distinct to f64.

## Not established

Whether one face's patch holds both the chord point and a vertex at the pierce point (then a triangle on both is one f64 cannot wind, and the face would refuse `UnresolvedWinding` where its triangulation joins them), or whether they sit only in different solids' faces, as touching solids do. The edge carrying the chord point is not identified. Nothing at this pose refuses today.
