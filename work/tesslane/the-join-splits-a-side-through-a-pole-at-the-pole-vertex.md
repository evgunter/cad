---
id: the-join-splits-a-side-through-a-pole-at-the-pole-vertex
kind: issue
title: the join splits a side whose straight midpoint lies on a sphere's pole axis at a foot on the pole vertex itself, and the patch holds a triangle on two copies of the pole
status: closed
opened: 2026-12-06
priority: P2
cost: M
closed: 2026-12-06
pr: 8331
---


Found by PR 8331 (TESSLANE, `tesslane/near-pole-circle`) on its ε 1e-12 leg.

## Measured

`mesh`'s `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes` (a ball of radius 0.3 and a rod of radius 0.1 whose wall stops 0.01 short of the ball's pole), the ball less the rod, δ 2·10⁻², at ε 10⁻¹² only. With PR 8331's chord schedule graded along each edge, `tessellate` refuses `UnresolvedWinding` on the ball's cap face, where the patches join (`crates/mesh/src/tessellate.rs`, the `first_unresolved` read after `crate::join::split`). On main alone (`ef8ec2442a`) the same cell meshes, and at ε 10⁻⁹ and 10⁻⁶ it meshes on both trees.

- The cap's boundary holds two chord points of the section, 19 at `(−1.49e-11, 0.29, −0.0768)` and 31 at `(1.49e-11, 0.29, 0.0768)`, opposite each other across the pole axis to 1.5·10⁻¹¹. The cap's triangulation joins them by a side that passes through the axis.
- The join splits that side at the foot of its straight midpoint on the face's surface (PR 7573's split). The midpoint is on the axis, so the foot is the pole: the split point lands at `(−4.8e-16, 0.3, −7.0e-18)`, a new mesh vertex 4.8·10⁻¹⁶ from the pole vertex `(0, 0.3, 0)` that the face already holds.
- The pieces include the triangle (19, split point, pole vertex), whose height is 4.8·10⁻¹⁶ against an allowance of 5.3·10⁻¹⁶. Its winding is inside the rounding, and the face refuses.
- With main's fold read (`validate::folded`), the cap's triangle on those two chord points and the pole vertex reads as a fold: the cap runs one fold round, its cure re-lays the cap, and the join is handed no side there. The cell meshes at every δ.

## What a fix supplies

A split whose foot coincides with a vertex the face already holds (within the rounding the winding check reads) should use that vertex, or not split the side. As it stands, the split mints a second copy of a point the patch already has.

## Measured at every refusing cell

At ε 10⁻¹², the ball less the rod refuses at δ 2·10⁻¹, 10⁻¹ and 7·10⁻² as well as 2·10⁻², and meshes at δ 5·10⁻², 3·10⁻², 10⁻², 5·10⁻³, 2·10⁻³, 10⁻³, 5·10⁻⁴ and 2·10⁻⁴. The three coarse cells are the 2·10⁻² cell's mechanism: the cap holds the same two chord points across the axis (12 and 18 there), the census splits the side between them (overused, the rod wall having it inside too, and paired), its straight midpoint `(−4.8e-16, 0.29, −6.9e-18)` has its foot `(−4.8e-16, 0.3, −7.0e-18)` 4.8·10⁻¹⁶ from the pole vertex, the apex of one of the side's two triangles, and the piece (12, split point, pole) is unresolved. At δ 5·10⁻² and 3·10⁻² the cap's triangulation lays no side across the axis.

At ε 10⁻⁹ the same side is laid at the same three coarse δ and at 2·10⁻², and split the same way: the chord points are 2.65·10⁻⁹ off the axis there, the foot lands 1.45·10⁻¹³ from the pole vertex, and the piece's height clears the winding allowance (5·10⁻¹⁶), so the face meshes holding a second copy of the pole 10⁴ times inside ε of the first. At ε 10⁻⁶ the side is not laid.

## Pinned

Nothing. The pin and its stand-down in `spline_section_trims` are gone: the 2·10⁻² cell meshes at ε 10⁻¹² and is read with the row's other cells, and so are the three coarse δ.

## Closed

PR 8331. The split reads every side's point against the vertices its patch holds before it cuts any (`join::landing`), and refuses `Triangulation` where a point is a held vertex: the apex of one of its side's triangles to `f64` (read by the winding read on the halves the split would make, which takes no ε), or a vertex that is no corner of the side's triangles. The band was the other candidate for "is this point that vertex", and it was measured and not taken: it is a classifying ε read that flips in the tree (`reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` puts a split point 3.4·10⁻¹⁰ from a held apex: one vertex at ε 10⁻⁹, two at 10⁻¹²). The rod by the pole meshes at every δ at ε 10⁻¹², the three coarse δ read there too (`spline_section_trims::a_thin_rod_by_a_balls_pole_meshes`); the unit rows are `join::tests::a_split_at_a_held_vertex_is_refused` and `a_split_reads_every_side_before_it_cuts_any`. What this leaves open is `work/tesslane/a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex.md` and `work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md`.
