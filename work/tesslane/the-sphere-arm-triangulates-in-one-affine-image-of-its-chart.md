---
id: the-sphere-arm-triangulates-in-one-affine-image-of-its-chart
kind: unit
title: the sphere arm triangulates in one affine image of its chart, and near a pole a triangle well-shaped there stands edge-on on the sphere
status: open
opened: 2026-12-05
priority: P2
cost: H
---


Found by PR 8331's review (TESSLANE, branch `tesslane/near-pole-circle`, MAJOR 3), and left open by that unit, which covers it with a larger fold budget.

**The mechanism, measured where the fold is raised.** The trimmed lane's sphere arm runs its CDT in one affine image of the chart (`crates/mesh/src/trimmed.rs:2036` `CdtPlane::Lattice`): `(u, v)` with `u` scaled by one factor, `1/cos v` at the polygon's middle latitude (`crates/mesh/src/chart_table.rs:526` `trimmed_metric`). Near a pole the chart's `u` stretches by `1/cos v` against that factor, so a triangle that is well-shaped in the plane is a sliver on the sphere. The ones that fold are edge-on: a boundary chord running along a meridian, and a lattice node or the pole vertex further along the same meridian. The winding census reads such a triangle as wound against the face (`trimmed.rs:1547`), and the fold cure splits it at its plane centroid (`trimmed.rs:986` `inside_point`).

**What the fold cure does there** (the budget lifted to 64 and 200; the circle beside the pole of `sweep`'s `spheres_crossing_off_every_edge`: the unit ball against a radius-0.01 ball whose circle passes `d` from the unit ball's pole, `a ∪ b`, `b ∪ a`, `a ∖ b`, δ 2e-1 … 2e-4, 72 cells). Measured first on PR 8033's head, then on PR 8331's head with main merged (PR 7615's sizing at δ in), where the cells that fold moved:
- (a) converging, `d` 1e-3 and 1e-5. Two to four rounds bring the folds to one fold at a distance from the pole the cell sets (on PR 8033's head 1.2e-2 rad at 1e-5 / δ 7e-2, 1.8e-2 at 1e-3 / δ 1e-1, 6e-4 at 1e-5 / δ 1e-3). Each round's centroid then lands either side of one limit point, the swing halving about every two rounds (1e-5 / δ 7e-2: 1.334, 1.186, 1.160, 1.227, 1.240, 1.209, 1.203, 1.217, 1.220, 1.214, 1.212 ·10⁻²), until no triangle stands edge-on. All 48 cells mesh: at most 12 rounds at 1e-3 and 18 at 1e-5 on PR 8033's head; 12 (1e-3, δ 5e-2) and 11 (1e-5, δ 2e-2) with main merged.
- (b) diverging, `d` 1e-7. The fold sits 1.6e-5 to 7e-5 rad from the pole, and the splits multiply the folds (16 at round 1, 28 by round 15, 103 by round 28; at δ 2e-2 with main merged, 307 by round 32) until one triangle's winding is inside the rounding of its corners (`UnresolvedWinding`) or the budget ends, at the same round at any budget past it. With main merged, fifteen cells mesh (δ 2e-1, 1e-1, 7e-2, 1e-3 and 2e-4, two to six rounds) and nine never do (δ 5e-2, 2e-2 and 5e-3 under each op, 28 to 32 rounds); on PR 8033's head it was nine and fifteen (δ 1e-1, 7e-2, 5e-3, 1e-3 and 2e-4 never meshed).
- The rod of `mesh`'s `spline_section_trims` a millionth short of its ball's pole (`A ∪ B`): 17 folds losing two a round as the splits walk them from 0.036 to 0.007 rad from the pole, meshing in 8 at δ 1e-1 on PR 8033's head; with main merged, 5 to 8 rounds from δ 2e-1 to 5e-2.

**What covers it today.** `trimmed::MAX_FOLD_ROUNDS` is 32, the most converging rounds measured (12 with main merged; 18 before) twice over, rounded up to a power of two, and a face that refuses while a fold is being cured refuses as the fold (`FoldedTriangle`), so the cells of (b) refuse `FoldedTriangle` in 0.03 to 0.11 s. `sweep`'s `spheres_crossing_off_every_edge::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` pins all 72 cells, and `…::a_circle_beside_a_pole_builds_and_draws_but_folds_nearest_the_pole` and `…::a_trimmed_face_cut_beside_its_pole_builds` pin the 1e-7 folds at δ 5e-3. The cure is the plane, not the budget.

**Three planes tried, in prototype, against the 72 cells** (PR 8331's MAJOR 3 report; none built):
- A1, the pole's azimuthal-equidistant plane, reusing the cone's development (apex at the pole, `sin α = 1`, radius the colatitude, the angle compressed to at most 7/8 of a turn so a full-turn face's seam rays stay apart). It fails at the join on the faces that fold, which are the whole sphere less a small cap cut along a pole-to-pole seam: such a face holds both poles, and in a plane about one pole the far pole's row is an arc with only its two end copies on it, so the CDT's straight side between them cuts across the disc. It is not one map for a face that reaches both poles.
- A2, the sinusoidal plane `((u − u_mid)·cos v, v)`: both poles points, the seam sides distinct, injective off the poles, meridians straight rays near a pole. 0 of 72 mesh (constraint sides crossing, `FoldedTriangle`, `CertificateExceeded` at about 2δ, `UnresolvedWinding`). The map is not affine: a side straight in the chart is not straight in the plane, adjacent sides near the seam cross, nodes laid in the chart against chart sides fall outside the plane's polygon, and the certificate's triangles change shape. The cone's development works because it has the machinery for exactly this (sides bowed toward the apex, sector boxes, runs along rulings, `SphereTrimCause::DevelopedMerge`).
- A3, affine, the metric read at the polygon's most pole-ward latitude instead of its middle one: 0 of 72, every cell folds; the metric that squares the cells near the pole makes slivers over the rest of the face.

**What the cure is.** A plane for the sphere arm that is right at both poles: the cone's development machinery (bowed sides, sector boxes, runs, the developed merge), generalised to a map with two singular points. Once it holds, the fold budget goes back to what the lane's other faces need (at most three rounds before this unit's cover, `work/tesslane/the-mesh-cures-a-side-two-faces-can-both-make-three-ways.md`).

## The 72-cell map cannot report how a sizing change moves it (2026-12-08)

Found weighing `how-few-pieces-a-turn-the-angular-cap-can-allow`. `spheres_crossing_off_every_edge::a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` asserts its map cell by cell and panics at the first red one, so at 6 pieces a turn it names one cell (1e-7 from the pole, a ∪ b, δ 0.2: `FoldedTriangle`, face 5v1; run 47922534014) and the other 71 are unread. The row collects every cell and reports the map, so a sizing change shows which cells moved.
