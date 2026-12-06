---
id: the-departure-arm-refuses-valid-bodies-at-the-merged-gate
kind: issue
title: The departure arm refuses about 320 valid bodies at the at-rest gate on the merged head (edge and vertex)
status: dispatched
branch: embedchart/departure-planar-edge
opened: 2026-12-06
priority: P0
cost: H
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

With the gate on, the departure arm refuses these valid bodies'
embedding (`EmbeddingUncertified`, `Uncertified { arm: Departure }`):
140 tests observed. Of those, 70 are outside `sweep::all` and 24 in its
1-in-10 sample, so about 320 workspace-wide once extrapolated. Plus 5
asks in the tour walk (4 at an edge, 2 Torus/Torus, 1 Sphere/Nurbs;
names in the gate row).

| shared cell | faces' kinds (first refusal of each test) | tests | cheapest test |
|---|---|---:|---|
| edge | Cylinder/Plane | 18 | `editor-core::all` `intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis` |
| edge | Plane/Plane | 18 | `topo::all` `contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex` |
| edge | Plane/Cylinder | 11 | `intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven` |
| edge | Cone/Plane | 10 | `a_cone_apex_on_a_plane_through_it::a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices` |
| edge | Cylinder/Sphere | 9 | `mesh::all` `spline_section_trims::a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis` |
| vertex | Plane/Plane | 9 | `topo::all` `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge` |
| edge | Cylinder/Cylinder | 8 | `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves` |
| edge | Torus/Torus | 7 | `germ_plane_torus_spiric::the_one_face_and_seamed_tori_s_spiric_poses_answer_as_the_donuts` |
| edge | Sphere/Cylinder | 7 | `a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_rod_crossing_the_cut_face_is_no_section_a_meridian_turns_off` |
| edge | Plane/Torus | 6 | `lamina_annulus::a_second_ring_beside_a_ring_hosted_rim_is_metered_at_its_deepest_edge` |
| vertex | Sphere/Sphere | 5 | `step-import::all` `poles_inside_a_seam_region::the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole` |
| — | 20 more buckets of 1–3 tests | 22 | — |

None is traced to its cell. These are the 18 Nov census's class-2
buckets, still open after the first and second engine waves, and the
planar edge bucket (18) is the cheapest place to start. The second-order
arm refuses one more test
(`m10_2_measure::a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged_by_kind`).
