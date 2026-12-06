---
id: budget-refusals-on-valid-bodies-at-the-merged-gate
kind: issue
title: About 45 valid bodies run out of the gate's depth or pair budget on the merged head
status: open
opened: 2026-12-06
priority: P1
cost: M
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

With the gate on, the walk runs out of its depth or pair budget
(`GATE_BUDGETS`: depth 40, 65,536 pairs) on these valid bodies.

| budget | faces' kinds | tests | cheapest test |
|---|---|---:|---|
| depth | Plane/Plane | 14 | `topo::all` `the_fin_crown_winds_as_a_solid::every_union_of_the_fin_crown_with_its_probes_winds_as_a_solid` |
| depth | Plane/Cylinder | 4 | `step-import` `build::tests::the_folded_lid_imports_whole_where_the_file_tells_its_lids_apart` |
| depth | Cylinder/Cylinder, Plane/Cone, Cone/Cone, Sphere/Plane | 8 | `a_closed_conic_in_the_partners_face::ellipse_rims_tangent_outside_build_every_op` |
| pairs | Plane/Cylinder | 4 | `a_closed_conic_in_the_partners_face::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip` |
| pairs | Plane/Plane | 2 | `a_doubled_line_does_not_revert::bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds` |
| pairs | Cone/Plane, Torus/Torus, Sphere/Sphere | 3 | `band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit` |

That is 35 tests, about 45 workspace-wide. Plus 2 tour asks
(Nurbs/Nurbs, pairs, 33 s each). The planar depth rows are the
cheapest to trace. Faces that share nothing and sit within a fraction of
a millimetre were the shape on 22 Nov
(`embedwalk/share-nothing-face-pairs-are-halved-over-their-carriers-crossing-off-the-faces`);
whether these are the same shape is not traced.
