---
id: a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex
kind: issue
title: the join's split mints a point 1.45e-13 from a held pole vertex at ε 1e-9, and the landing rule's open edges
status: open
priority: P3
cost: M
refs: [the-join-splits-a-side-through-a-pole-at-the-pole-vertex, 8331]
opened: 2026-12-07
---


Filed by PR 8331, which closed `the-join-splits-a-side-through-a-pole-at-the-pole-vertex` and leaves these open. No fix in that PR.

## Measured

- **Two vertices 1.45·10⁻¹³ apart at the default ε.** `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes`, the ball less the rod, ε 10⁻⁹, at δ 2·10⁻¹, 10⁻¹, 7·10⁻² and 2·10⁻²: the cap lays a side between two section chord points 2.65·10⁻⁹ either side of the pole axis, whose triangle has the pole vertex as its apex; the split's point lands 1.45·10⁻¹³ from the pole vertex. That is 270 times the winding read's rounding allowance (5.3·10⁻¹⁶), so the pieces wind in `f64` and the split mints it (`join::landing` reads the winding, not the band), on PR 8331's head and on main alike. The mesh then holds two vertices 1.45·10⁻¹³ apart and triangles that high: they wind in `f64`, and are degenerate once written as `f32` (an STL). The landing does not take the band on purpose: identifying the split point with a held vertex at the band is a classifying ε read that flips in the tree (`reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` splits a side 3.4·10⁻¹⁰ from a held apex: one vertex at ε 10⁻⁹, two at 10⁻¹²), and under it that row went red at ε 10⁻⁶.
- **Between "lands" and "far" the split is worse than a sliver** (measured by PR 8331's reviewer at the unit level, not re-taken): an apex 10⁻¹⁰ from the foot along the side makes the minted split refuse `FoldedTriangle`, where 10⁻¹¹ to 10⁻¹³ mesh and 10⁻¹⁴ lands, as it did before that PR's fix.

## Not probed

- A torus or a spline face under the landing: there the split point is the chart midpoint's (`join::point_at`), and "the line through a side's end and its foot meets the surface nowhere else" does not hold.

## What a caller cannot tell

`TessellateError::Triangulation` now also means "the split point is a held vertex no split can join" (`join::landing`), which a caller cannot tell from a triangulation that failed. A variant of its own was not built (PR 8331's fix list 3, not taken).
