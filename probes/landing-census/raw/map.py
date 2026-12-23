import re
from causes import ROW
from final import CA
ROW=dict(ROW)
ROW['V-TANGENT']=ROW['V-TANGENT']
ROW.update({
'PINNED':ROW['PINNED'],
'TIE-offplanes':('A curved edge touching a face at a point (`EdgeFaceOffPlanes`)','embedgate/the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid'),
'TIE-vertex-face':('A vertex on a cylinder face (`VertexCurvedFace`)','embedgate/the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid'),
'TIE-in-band':('A pinch whose sides are decided only in band (`PieceInBand`)',None),
'NODE':('A rod or bore meeting faces at a node of two equal cylinders',None),
'LUNE-ELLIPSE':('Two cylinder faces that part slowly across a shared ellipse',None),
'ARC-RETURN':('A cap arc that turns back at the vertex of the rim it shares with a cylinder (`Structural@15055`)',None),
'TORUS-FITTED':('A plane and a torus across a fitted (NURBS) or spiric section edge, the torus side read by no corner',None),
'TORUS-CUT-SMALL':('A torus cut at a thin tube radius, torus against torus',None),
'BALL-WALL':('A ball against a cylinder, cone or torus wall: runs to the decision budget or past the job\'s cap',None),
'RUNCUTS':('A plane against a spline wall that spends the run-cut budget (100 ε strip, open lofts)',None),
'COLLAPSED':('A lofted wall at its collapsed side','embedgate/a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate'),
'CONE-APEX':('A cone and a plane beside the cone\'s apex','embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex'),
'HOLLOW-CONE':('A hollowed cone wedge or frustum, cap against cone across a hyperbola','embedwalk/the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds'),
'SPLINE-CUSP':('Spline walls meeting smooth or at a cusp','embedsmooth/the-second-order-arm-certifies-a-declared-wedge-0-edge'),
'KISS-VOID':('A cylinder inside a hole, tangent to its wall, on a recorded line (pair budget)',None),
'HOLE-RIM':('A plane tangent to a hole\'s rim at a vertex, cylinder and plane both stuck at the root',None),
'GRAZE-CYL':('A cylinder split a hair off tangency, cylinder against plane','embedgate/departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver'),
'BAND-CUT':('A fillet or chamfer band crossing a post\'s cut, at Interval',None),
'V-CORNER4':('A plane corner with more than four edges at one vertex (`Structural@9773`)',None),
'REFLEX-THREE':('Three line edges at a reflex plane corner (`Local@9740` or `Structural@5766` on both sides)',None),
'PIERCE-WIDE':('Two plane faces at a pierce, one stuck on the shared edge (`Structural@5766`, `Local@5768`)',None),
'V-ARC-CORNER':('A plane corner of a line and an arc at a vertex shared alone (`10446`, `16109`)',None),
'SEAM-ON-WALL':('A seam lying on a wall, cylinder against plane at a vertex',None),
'SINGLE':('One test, cause of its own',None),
'BOX-DOC':('A round hole over a document box','embed/a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners'),
'TIPS':('Editor-core tangency unions beside tip-to-tip horns','embedcorner/the-editor-core-tangency-unions-beside-the-tip-to-tip-horns-still-refuse-departure-through-the-gate'),
'UNREAD-REFUSAL':('The refusal is not printed by the test',None),
'NARROW':('A turned thin sector','embedwalk/a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9'),
'SLOTTED':('The slotted pyramid (in flight, PR 9759)','embedgate/the-slotted-pyramid-floors-at-eps-1e-12'),
})
M='''
a_ball_across_a_cylinder BALL-WALL
a_ringed_wall_divided BALL-WALL
a_wall_holding_one_balls BALL-WALL
a_tube_through_a_ball BALL-WALL
a_ball_against_a_cone_face BALL-WALL
random_rods_through BALL-WALL
a_ball_scraping_the_tube BALL-WALL
a_ball_against_a_donut BALL-WALL
a_ball_and_a_rod BALL-WALL
the_spline_section_bodies BALL-WALL
a_lens_between_a_cylinder BALL-WALL
a_rod_a_millionth_short BALL-WALL
near_a_cones_apex_the_count BALL-WALL
the_spline_edge_placement JUNCTION
two_donuts_in_general JUNCTION
a_drum_against_a_moved JUNCTION
a_ball_round_the_donuts JUNCTION
a_turn_a_microradian JUNCTION
every_reachable_crossing_pose JUNCTION
two_cones_through_one_apex CONE-APEX
a_curved_mate_with_a_ring JUNCTION
the_unit_ball_and_the_rod JUNCTION
the_corner_bar_builds TORUS-FITTED
the_donuts_corner_bar TORUS-FITTED
a_general_pose_builds TORUS-FITTED
subtract_and_intersect_reach TORUS-FITTED
every_op_refuses_or_answers_its_closed TORUS-FITTED
a_band_pose_under TORUS-FITTED
the_donuts_spiric_poses TORUS-FITTED
a_poke_into_the_cavitys TORUS-FITTED
a_torus_section_read_square TORUS-FITTED
the_torus_square_lever TORUS-FITTED
two_one_site_loops TORUS-MERIDIAN
every_point_of_the_spiric TORUS-MERIDIAN
the_one_face_and_seamed TORUS-MERIDIAN
a_run_whose_charts_start TORUS-CUT-SMALL
the_cells_that_fold_under TORUS-CUT-SMALL
the_worked_case_half TORUS-CUT-SMALL
the_three_quarter_frustums HOLLOW-CONE
the_wedges_cavity HOLLOW-CONE
r2_a_conical_wedge HOLLOW-CONE
a_three_quarter_turn_cone_frustum HOLLOW-CONE
every_collapsed_side COLLAPSED
the_class_meshes COLLAPSED
a_collapsed_side_walls COLLAPSED
short_arcs_at_a STRIP2
a_boss_inside_a_hole_sharing STRIP2
a_box_cornered_at_the_apex CONE-APEX
a_wedge_cut_along_two CONE-APEX
a_needle_cone CONE-APEX
a_cone_face_met_on_its CONE-APEX
a_cylinder_through_a_hole_tangent KISS-VOID
a_trim_across_a_running ARC-RETURN
a_boolean_tangent_to_a_holes HOLE-RIM
a_plane_tangent_to_a_holes HOLE-RIM
a_split_through_a_hole_walls HOLE-RIM
the_seam_split_census GRAZE-CYL
a_seam_split_a_hair GRAZE-CYL
a_far_stated_planes V-THROUGH
a_turned_sliver GRAZE-CYL
at_1e_12_the_sliver GRAZE-CYL
the_strut_unions FILLET-TURN
band_apart_partners FILLET-TURN
the_turn_recourse FILLET-TURN
a_chamfer_band_crosses BAND-CUT
a_fillet_band_crosses BAND-CUT
a_lune_just_past LUNE-ELLIPSE
a_lune_within_the_band LUNE-ELLIPSE
a_single_cap_just LUNE-ELLIPSE
bisector_nodes::a_rod_in_a_bore TIE-unread-sides
bisector_nodes NODE
rim_star_nodes NODE
the_steinmetz NODE
ellipse_rims_tangent_outside V-TANGENT
the_tangent_site_keeps V-TANGENT
review_4781_kiss V-TANGENT
the_contact_recourse V-TANGENT
every_corner_patch V-TANGENT
a_kept_rim_leaving KISS2
a_curved_notch_at_a_corner V-ARC-CORNER
a_cup_with_a_handle V-NEAR
a_crossing_at_a_shallow V-NEAR
a_boss_beside_a_holes V-NEAR
a_keel_on_a_cylinders_ruling V-ARC-CORNER
unions_through_ring_vertices V-ARC-CORNER
a_short_odd_or_pair V-CORNER3
every_four_hole V-CORNER4
a_cube_less_a_pinched V-CORNER4
a_reflex_corner_whose REFLEX-THREE
an_edge_in_the_partners PIERCE-WIDE
the_sweep_subset PIERCE-WIDE
seams_lying_on_the_walls SEAM-ON-WALL
the_cut_loft SPLINE-CUSP
a_cusp_loft SPLINE-CUSP
a_loft_whose_sections_disagree SPLINE-CUSP
lofted_continuation SPLINE-CUSP
every_corpus_document SINGLE
the_session_blocks RUNCUTS
the_walk_matches RUNCUTS
sign_walk RUNCUTS
the_sign_walk RUNCUTS
near_tangent_pierce TIE-in-band
the_pierce_germs TIE-in-band
a_near_graze GRAZE-CYL
a_flip_on_a_body BOX-DOC
a_tangent_arc_leaving TIPS
a_boss_traced TIPS
a_slab_across_the TIE-tangent
a_bridges_minted TIE-tangent
a_pierce_held UNREAD-REFUSAL
a_narrow_sector NARROW
rounded_outlines SINGLE
every_cut_clear_of_a_partial SINGLE
planes_through_a_seam_cap SINGLE
a_cone_cut_a_millionth SINGLE
a_cut_through_the_circles GRAZE-CYL
a_reflex_corner_whose REFLEX-THREE
a_boolean_through_the_apex SLIT-CONE
every_op_on_a_cone_wall JUNCTION
'''
MM=[l.split() for l in M.strip().split('\n')]
# explicit classes
CLS={
'a_revolves_latitude_identity':('a','main records the count as 570 at its own tip (green/main-red-the-full-washers-numeric-count-reads-570…)'),
'p2_a_bore':('c','the nested kiss: main\'s own body is the void-crescent form on a material crescent (tang/a-nested-internal-kiss…)'),
'p6_the_nested':('c','the nested kiss, the row\'s own pose'),
'p15_a_bore':('c','the nested kiss, on half the height'),
'a_kept_rim_leaving':('d','refused exactly as the nested kiss is (Cylinder/Cylinder across a line, no separator); settled by reading its crescent, void or material'),
'a_crossing_of_a_carried_face':('d','a gate-only test refused MixedDihedral by tier 3 before the gate; settled by main\'s MixedDihedral change'),
'a_point_replay_states':('c','pinned-red row now passes'),
'production_reads_an_edges':('c','source scan naming the gate\'s carry.rs/validate.rs; no body'),
'the_public_surface_door':('c','source scan naming the gate\'s carry.rs/validate.rs; no body'),
'revalue_boss_union':('c','recorded decision streams move because the finish now decides more; not a refusal'),
'revalue_plate_param':('c','recorded decision streams move; not a refusal'),
'sym_9_the_brackets':('c','a decision count the finish adds to'),
'sym_9_the_drive':('c','a decision count the finish adds to'),
'at_the_nominal_interval::cup':('c','a listed first difference between lanes went away; strike it'),
'at_the_nominal_interval::vessel':('c','a listed first difference between lanes went away; strike it'),
'the_consumers_paths':('a','a random-seed fixture defect, no gate in it'),
'hand_written_impl_census':('a','red on main nightly 206ab86912'),
'every_hand_written':('a','red on main nightly 206ab86912'),
'a_loft_turning_past':('c','the row asserts the loft crosses itself; the finish refuses it first'),
'near_a_cones':('b',''),
}
CLS.update({
'p1_a_bore':('c','the nested kiss (disc less a bored plate leaves the crescent)'),
'p8_a_long':('c','the nested kiss, at two heights'),
'p11_the_new':('c','the nested kiss, operands swapped'),
'p10_the_sliver':('d','refused where the row pins a build near the nested kiss; the finding was not read'),
'the_reflex_site_off':('d','the gate reads BoundaryMeetsItself with a witness; settled by locating the witness on the body main ships'),
})
MM[:0]=[['a_rim_through_one_node','TIE-unread-sides'],['a_seam_near_a_node_answers','NODE'],['a_collapsed_side_walls_samples','COLLAPSED'],['the_slotted','SLOTTED'],['a_reflex_corner','REFLEX-THREE']]
MM[:0]=[['a_full_turns_pinned','PINNED'],['a_pinned_sub_arc','PINNED'],['a_joint_pinned','PINNED'],['a_horns_cusp_revolved','SPINDLE-RIM'],['side_cut_ball','LUNES-SIDECUT'],['a_side_cut','LUNES-SIDECUT']]
ROW['LUNES-SIDECUT']=('An imported side-cut ball, sphere against sphere (probably the lune cause; not shown)','embedwalk/two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget')
CLS['the_leaves_that_differ']=('a','red on main nightly 3cee88e99a, green on 206ab86912')
CLS['the_public_surface_door']=('c','source scan: carry.rs and validate.rs call face_surface; no body. Still red at 85793e605a; the merge lane is fixing it')
CLS['production_reads_an_edges']=('c','source scan naming the gate\'s carry.rs/validate.rs; no body. Passes at 85793e605a')
