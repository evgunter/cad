**The cause-`a` check of `reds.tsv`, and my new entries.** I have not edited the table: the census lane rewrote it at 18:10Z today. Please pass this on to it. The gate side is 10524's code at the default ε, except the editor-core and step-import binaries, which are from `e3995c3746`. The main side is the panic text of main's nightlies (`b5f71c32d3`, `206ab86912`, `3cee88e99a`).

**1. Filed as main's, but the gate fails for its own reason**

| row | main | the gate |
|---|---|---|
| `a_plane_through_a_cones_apex`, 30°, 45° and 60° | the cut lands where a refusal is pinned | the half does not finish: `Budget`, `Pairs`, faces 1v3 and 6v3 |
| `an_aimed_ray_from_far…::a_seam_split_a_hair_off_tangency…` | too few poses build | a side does not finish: `Budget`, `Pairs`, 3v1 and 9v3 |
| `bisector_nodes::a_rim_near_a_node…` | `ArcTangent` in two of six, at 30,000 zeros off | earlier, at 0.3 zeros off: one of six is `ResultInvalid` |
| `pinch_faces_tessellate::a_face_through_two_vertices…` | the mesh refuses | the body does not finish: `Departure` at an edge, 7v5 and 12v1 |
| `review_cleave_nurbs_lane`, both rows | the cube finishes where a refusal is pinned | it is refused, but as `Departure` at an edge and not on its pcurves |
| `a_tilted_cut_with_a_pocket…::the_leaves_that_differ…` | counts as pinned, a later assertion fails | one leaf fewer certified: 17, 47, 63 for 18, 46, 63 |
| `germ_tilted_rod::other_spins…` and `verbs_cylsph_opening::a_ball_scraping_the_wall…` | red with a text | no answer in 40 minutes |

- **Same refusal on another pose:** `coincident_line_wedges::asymmetric_keels…`. Both run out of pairs; the gate at the open slit, main at the ring.
- **Not settled:** `a_thin_faces_middle…::the_corners_bodies…`. On the gate its child run panics at line 66, before the comparison that main fails. I have not read why.

**2. Pass on the gate now, 18 rows:**
- `coincidence_door::a_bushing_stacked_on_its_own_axis…`, `fix_loop_polygon_expr::…`, `intent_s2_c_world::…`
- `d9_mesh_goldens`, both; `raw_door_census::…`
- `a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share…`, `a_loft_computes_its_walls_in_t::…`, `a_lofted_lens_blade…`
- `a_thin_slabs_end_face…`, `a_sheath_grafted_on_its_blade::…`, `pi_seam_and_kiss…::a_rim_offset…`
- `review_arm_vs_reach_probes::review_curved_unions…`, `split_edge_loft_charts::…`
- `hand_written_impl_census::…`, `cone_fuzz::…`, `square_search::…`
- `shell_role_reader::a_needle_cavity…`

And the three `torus_ring_rows`. That makes 21 in all.

**3. New entries**

| class | row | reads |
|---|---|---|
| a | `a_closed_spline_wall_cut_across_its_seam`, both | `BoundaryMeetsItself` at the seam; PR 10576 cures it on main |
| b | `a_cut_loft_unites_again`, both | `Departure`: a lofted wall against the cutting plane, on their spline edge, past the depth floor |
| b | `a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim…` | `Departure` at a vertex: lofted wall and plane |
| b | `encl_curved_loft_shell::shelling_the_curved_loft_builds…` | the cavity's `Budget`, `Pairs`, two spline walls. It replaces `…refuses_at_a_walls_fit_or_at_tier_three` |
| t | `a_profile_touching_its_axis_twice…::a_line_refused_without_building…` | no answer in 40 minutes; filed P2 |
| c | `two_curved_rims…::two_bosses_crossing_from_a_common_vertex…` | its fixture wants a finished body from two bosses that cross |

`shell_cavity_embedded::a_cavity_the_engine_cannot_certify…` comes out of the table: it passes as re-pinned.

**Not covered:** step-export's `kernel_sidecars`, viewer's `display_budget` (I have no binary of either), and the two rows filed at 1e-12, which run next. The other cause-`a` rows I compared fail in main's words, or at the same assertion.

`BandGap` is with the tiny-corner lane, with its branch. The crossing joint at 1e-12 comes after these runs.
