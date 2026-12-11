---
id: a-joint-between-a-held-line-and-an-image-on-no-line-reads-the-images-end
kind: issue
title: A joint between a held line and an image on no line answers the image's end, so a column the loop meets there reads off its stored value
status: open
opened: 2026-12-07
priority: P3
cost: M
design: true
refs: [a-joint-on-the-singular-set-holds-the-line-it-walks, a-joint-replaces-an-images-end-with-no-bound-on-how-far-the-end-stood-off-it]
---


Found by TESSLANE's unit 6 (PR 8613, `rectangle-faces-move-to-the-chart-lane`) after its chart lane began reading each traversal's ends from the lift (`topo::pcurves::Lift::joint_point`, `Lift::exit_point`) rather than from the images' end parameters. Measured on unit 6's head (`9cc85e7b82` and after), not on main.

**What was measured.** Over `mesh`'s suite, every chart-lane face whose lattice window sat within `10⁻⁹` above a whole number of lattice steps was printed with its window (a temporary print at the lattice's sizing in `trimmed::tessellate_trimmed`, removed). The ones that remain after the corner read are joints the lift answers through an image's map:

- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`, cone face `4v1`: its window reads `u ∈ [0, 1.5707963267949097]`, a step ratio of `2.000000000000017` at `h_u = π/4`. Its row 0 holds no coordinate line (a section curve) and meets row 2, a column holding `u = π/2` exactly (`1.5707963267948966`). `joint_point(0)` answers row 0's entry through its map, `u = 1.5707963267949097`, while row 2's own exit reads `π/2`; the polygon keeps row 0's point. The lattice counts three columns where `π/2` counts two.
- `reach_probes::a_cone_sliver_between_two_plane_faces_meshes_manifold`, cone faces `4v3` and `9v3`: windows `π + 3·10⁻¹³` (`u0 ≈ 2.2·10⁻¹³`), the ends of section curves on no coordinate line.
- Cylinder faces in `quadric_pair_sections::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`, `quadric_pair_sections::two_rods_crossing_build_and_mesh` and `reach_probes::crossing_rods_mesh_manifold` (windows `π` plus `10⁻¹⁶` to `5·10⁻¹²`): harmless, since a cylinder lays no lattice row and its columns place no node.

**Consequence seen.** Only a lattice count on a whole number of capped steps (one extra column), which the angular-cap unit (`tesslane/angular-cap`) removes from the mesh's side. No node off a held column and no sliver was seen.

**The question this leaves (not answered here).** `[one-way.places]` gives a joint's chart point as "where a row meets a column, the meet of the two lines they hold fixed, and elsewhere the image's value there", and `Lift::joint_point`'s doc states that second arm on purpose. Should a joint between a held line and an image on no line take the held coordinate from the line (here `u = π/2` from the column) and the other from the image? EMBED's unmerged `Lift::joints` (branch `embed/joint-lift`) names this joint kind `Unheld` (read by TESSLANE's orchestrator, not run).

**`Lift::window` carries the same end dust** (measured on unit 6's head with one print in the chart lane). On the hemisphere boss (`union(block 4×4×1, ball_poled_z(0.5, (2, 2, 1)))`), sphere face `9v5`, the lift's window is `u ∈ [−2π, 0]`, `v ∈ [−2.220446049250313·10⁻¹⁶, π/2]`, where the polygon read off `joint_point` reads `v ∈ [0, π/2]`; on the donut less a slab, torus face `5v1`, `v ∈ [−π/2, 2.220446049250313·10⁻¹⁶]` against `[−π/2, 0]`. Its box is each row's closed-form span box (`Pcurve::closed_form_span_box`), which reads the meridian images' ends; the rim row holding `v = 0` exactly does not bound it. The chart lane reads no `Lift::window`, so nothing in the mesh moves with it.
