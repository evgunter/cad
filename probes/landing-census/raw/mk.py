import json,re,collections,sys
import final2 as f, map as m, table as T
RUN={'p_a':'51164641930','p_b':'51164647401','p_c':'51164651555','p_d':'51164656613','p_g2':'51186290472','p_g3':'51201664287','p_c2':'51201660450','p_b2':'51201656878','p_d2':'51204042215','p_fk':'51201667754','p_e':'51164661009','local':'local'}
def cause(t,find):
    leaf=t.split(' ')[1]
    for k,*c in m.MM:
        if k in leaf: return c[0]
    if find:
        a=f.auto(find[0])
        if a[0]!='?': return a
        k,_,kind,sh,E=find[0]
        if kind=='EdgeFaceOnTiedEdge': return 'TIE-edgeface-tied'
        if kind=='VertexCurvedFace': return 'TIE-vertex-face'
    for k,*c in m.CA:
        if k in leaf: return c[0]
    if find and find[0][2].startswith('BoundaryMeetsItself'): return 'UNRECORDED'
    return ''
def cls(t):
    leaf=t.split(' ')[1]
    for k,v in m.CLS.items():
        if k in leaf: return v
    c,w=T.cls(t)
    if 'the_dimple_lune' in t: return 'b','with the gate logged and passed, the test passes, so the refused lune is one it accepts'
    if 'a_tilted_sketch_plane' in t: return 'c','its slab stands 0.82 ε apart; waits on PR 9770'
    return c,w
rows=[]
for t,legs in f.R and T.d.items():
    r=' ; '.join(dict.fromkeys(T.ref(b) for _,b in legs.values())); ks=set().union(*[T.K.get((t,l),set()) for l in legs])
    c,w=cls(t); rows.append([c,cause(t,None),'kernel job',t,'/'.join(legs),'PR 9757 kernel job',r,'; '.join(sorted(ks)),w])
seen={r[3] for r in rows}
for (t,l),r in f.R.items():
    if r['state']=='PASS' or t in seen: continue
    ms=f.mstate(t); fi=f.F.get(t); c,w=cls(t)
    if set(ms.values())&{'FAIL'} and c!='c' and not(set(ms.values())&{'PASS'}): c,w='a','red on main nightly '+', '.join(k for k,v in ms.items() if v=='FAIL')
    if r['state'] in('TIMEOUT',) : ref=f"no verdict in {r['s']:.0f} s"; w=w or 'refusal not reached; green on main'
    elif r['state'].startswith('SIG'): ref=f"runner lost at {r['s']:.0f} s"; c,w='d','one of four tests running when the runner died; settled by running it alone'
    else: ref=T.ref(r.get('msg','')) 
    if fi and ref=='text only': x=fi[0]; ref=x[2]+(' at '+x[3] if x[3] else '')
    rows.append([c,cause(t,fi),'slow set',t,'default',RUN.get(r['src'],r['src']),ref,'; '.join(dict.fromkeys(x[0] for x in (fi or []))) ,w])
RA=['a_wall_holding_one_balls_ring_is_divided_by_the_others_chord|a_ringed_wall_divided_by_a_carried_chord|135|10320','a_tube_through_a_ball_across_its_wrap_edge_builds_every_op|a_closed_conic_in_the_partners_face|99|10320','a_ball_across_a_cylinder_wall_turned_chart|cylinder_sphere_frame|64|9780','a_ball_across_a_cylinder_wall_wider_than_the_wall|cylinder_sphere_frame|94|9660','a_ball_against_a_cone_face_is_the_section_passs|germ_sphere_no_crossings|32|7500','random_rods_through_the_tube_never_answer_a_wrong_body|germ_torus_rods|495|5880']
RA2=['a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin','a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders','a_ball_and_a_rod_against_a_donut_build_on_periodic_loops','a_loop_with_no_site_takes_one_from_a_cut_in']
S2={RA2[0]:8040,RA2[1]:7980,RA2[2]:7920,RA2[3]:4200}
for x in RA: 
    l,mod,a,b=x.split('|'); rows=[r for r in rows if r[3]!=f'sweep::all {mod}::{l}']; rows.append(['b','BALL-WALL','slow set',f'sweep::all {mod}::{l}','default','51164641930' if int(b)>9000 else '51164647401',f'runaway: still running at {b} s','',f'passes on main in {a} s'])
for l in RA2:
    t='mesh::all quadric_pair_sections::'+l; v=f.main.get(t+'|default') or {}; q=max([z[1] for z in v.values()] or [0]); rows=[r for r in rows if r[3]!=t]
    rows.append(['b','BALL-WALL','slow set',t,'default','51164656613',f'runaway: still running at {S2[l]} s','',f'passes on main in {q:.0f} s' if q else 'main time unknown'])
for t,leg,ca,why,src,rf in [('mesh trimmed::collapsed_rows::a_collapsed_side_walls_samples_stay_under_their_certificates','default (budget feature)','COLLAPSED','','mesh budget meter, PR 9757 job 157665448311 and PR 9790 job 158131709802','Budget/Pairs'),
 ('mesh::all a_thin_lemon_meshes_at_its_poles','1e-6','LEMON','','PR 9757 app job','Budget/Pairs'),('tour walk (demo step teapot)','1e-12','V-NEAR','row embedgate/a-teapot-union-refuses-departure-at-rest-at-1e-12-so-the-tour-walk-stops','PR 9757 tour 1e-12 job','Departure')]:
    rows.append(['b',ca,'other job',t,leg,src,rf,'',why])
EXTRA=[
('sweep::all a_near_right_angle_drum_pair::the_filed_turn_builds_at_its_sliced_volume_at_the_default_band','JUNCTION','PR 9689 slow job 156425260544 (0144d487a7)','Departure at Edge','never reached by the tip probes; dropped from this table by mistake until 2026-12-23'),
('sweep::all a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row','JUNCTION','PR 9689 slow job 156425260544; edge-in-a-corner lane, gate plus its branch with the new reading off','Departure at Edge','never reached by the tip probes; dropped from this table by mistake until 2026-12-23'),
('sweep::all a_reflex_corner_on_a_cells_side::the_notched_half_donut_is_embedded_at_f64','SINGLE','PR 9689 slow job 156425260544 (0144d487a7)','','never reached by the tip probes; dropped from this table by mistake until 2026-12-23')]
LANE='edge-in-a-corner lane, gate plus its branch with the new reading off'
EXTRA+=[(t,c,LANE,r,'never reached by the tip probes; reported by that lane 2026-12-23; causes.tsv has its traced cause where the census logged one') for t,c,r in [
('sweep::all verbs_cylsph_opening::a_transversal_pose_builds_in_both_poses','JUNCTION','Departure at Edge'),
('sweep::all a_cone_apex_meets_a_vertex::two_cones_through_one_apex_build_across_the_pose_families','CONE-APEX','Departure at Vertex'),
('sweep::all a_closed_conic_in_the_partners_face::a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair','SINGLE','Uncertified'),
('sweep::all a_closed_conic_in_the_partners_face::ellipse_rims_tangent_inside_build_every_op','V-TANGENT','Uncertified'),
('sweep::all a_cone_cavitys_cap_holds_across_its_hyperbola::the_hollows_refuse_whole_at_the_pair_budget_by_an_outer_plane_and_the_cavitys_cone','HOLLOW-CONE','Budget/Pairs'),
('step-import::all tier_gate::every_corpus_import_passes_the_shared_gate','LUNES-SIDECUT','Budget/Pairs'),
('sweep::all a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_loops_cut_beside_a_first_pass_section_builds','JUNCTION','Departure at Edge'),
('sweep::all a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order','BALL-WALL','no verdict in 3600 s')]]
NEW='local, merged gate 85793e605a; corners on PR 9827 merged onto it'
for t,c,rf,why in [
('the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_against_the_rod','JUNCTION','Departure at Edge','shape A, sphere face unread'),
('the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_unit_ball_against_the_turned_rod','JUNCTION','Departure at Edge','shape A, sphere face unread'),
('verbs_cylsph_opening::a_flipped_curved_face_of_the_transversal_union_is_refused','JUNCTION','Departure at Edge','shape A, sphere face unread'),
('verbs_cylsph_opening::a_torus_operand_passes_the_pair_gate_and_builds','JUNCTION','Departure at Edge','shape B'),
('a_pierce_held_in_a_curved_face::a_wall_the_ruling_pierces_twice_builds_in_every_op_and_order','TIE-unread-sides','BoundaryCrossesItselfUndecided/Curved',''),
('the_walk_cuts_where_its_cells_read::a_bore_just_over_a_band_wide_refuses_on_pairs','THIN-BORE','Budget/Pairs','')]:
    rows.append(['b',c,'slow set','sweep::all '+t,'default',NEW,rf,'','never reached by the tip probes. '+why])
LN={'a_flipped':0}
N2='local, merged gate 85793e605a'
for t,rf in [('mesh::all quadric_pair_sections::two_rods_crossing_build_and_mesh','Departure at Edge'),
('sweep::all the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_tilted_ball_against_the_turned_rod','Uncertified'),
('sweep::all the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_against_the_stub','Uncertified'),
('sweep::all a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_slab_round_the_prism_closes_a_ring_on_each_of_its_big_faces','Uncertified'),
('mesh::all spline_section_trims::a_cone_against_a_tilted_rod_meshes','Departure at Vertex'),
('sweep::all a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form','Departure at Edge'),
('mesh::all spline_section_trims::a_thin_rod_by_a_balls_pole_meshes','Departure at Edge'),
('sweep::all a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest','Uncertified')]:
    rows.append(['b','UNTRACED','slow set',t,'default',N2,rf,'','never reached by the tip probes; green on main nightly 3cee88e99a'])
for t in ('loft_junctions::tests::the_coils_junctions_are_shared_rows_of_their_class','projectbox::tests::the_coils_volume_gap_converges_at_least_at_second_order','projectbox::tests::the_round_coils_own_quadrature_is_the_pinned_oracle'):
    rows.append(['b','STALL','other job','demo-tour::all '+t,'default (merged gate)','PR 9894 demos job 158300828346','BandGap','',"main's stall stop (PR 9669): the orchestrator confirmed two of the three coils by switching it off; the third is placed by its refusal only"])
SH='census shards, merged gate eb80d42a811, 2026-12-23'
for k,t,c,rf,why in [
('b','mesh::all lift_probes::every_loop_of_a_door_built_curved_face_has_a_lift_that_closes','STALL','BandGap',"never reached by the tip probes. A valid lofted blade 2 wide and 0.01 thick; with main's stall stop (PR 9669) off the gate certifies it and the test passes, in 435 s")]:
    rows.append([k,c,'slow set',t,'default',SH,rf,'',why])
for t,c,src,rf,why in EXTRA: rows.append(['b',c,'slow set',t,'default',src,rf,'',why])
for r in rows:
    if r[0]=='b' and r[1]=='': r[1]='SINGLE'
    if 'a_bridged_rods_unrecorded' in r[3]: r[7]='Line Circle'
    if r[0]!='b': r[1]=''
    if 'a_thin_lemon_meshes_at_its_poles' in r[3]:
        r[1]='STALL'; r[3]='mesh::all a_thin_lemons_poles_are_its_rows::a_thin_lemon_meshes_at_its_poles'; r[4]='1e-6; default too on the merged gate'; r[5]+='; PR 9894 app job 158300828476'; r[6]='1e-6: Budget/Pairs; default: Budget/WitnessCells(4096)'; r[8]="at the default eps, main's stall stop (PR 9669): PR 9959 on the merged gate eb80d42a811 certifies the body and the test passes; at 1e-6 it is red on the older gate too"
    if 'a_thin_lemons_lune_and_half' in r[3]:
        r[1]='STALL'; r[8]='on the merged gate red at the default eps too, Budget/WitnessCells(4096), from PR 9669: embedgate/a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts (P1), accepted into the merge as red'
for l in ('a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair','a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_whose_spine_has_rounding_width_builds_at_every_scalar_at_the_nominal','e6_split_reads_interval::moving_a_variable_moves_no_key_outside_its_readers'):
    rows.append(['d','','slow set','editor-core::all '+l,'default','51186290472, 51201667754','runner lost at about 630 s','','killed with three others when the runner died; settled by running it alone'])
ML='merge lane, 85793e605a, reported 2026-12-23'
for t,k,rf in [('r_0_1_across_the_rim','b','Departure'),('r_0_2_across_the_rim','b','Departure'),('centre_inside','t','no verdict in 1200 s'),('centre_on_the_wall','t','no verdict in 1200 s'),('centre_outside','t','no verdict in 1200 s')]:
    rows.append([k,'BALL-WALL','slow set','sweep::all cylinder_sphere_frame::a_ball_across_a_cylinder_wall_'+t,'default',ML,rf,'','never reached by the tip probes'])
MG={}
have={r[3] for r in rows}
for l in open('su.jsonl'):
    x=json.loads(l)
    if x[1]=='TIMEOUT' and x[0] not in have:
        v=f.main.get(x[0]+'|default') or {}; rows.append(['t','UNTRACED','slow set',x[0],'default',N2,'no verdict in 600 s','','green on main: '+', '.join(f'{a[:10]} {b[1]:.0f} s' for a,b in v.items())])
    elif x[1]=='FAIL' and x[0] not in have: rows.append(['a','','slow set',x[0],'default',N2,'Sliver','','red on main nightly 3cee'])
for p in ('sm.jsonl','su.jsonl'):
    for l in open(p): x=json.loads(l); MG[x[0]]=x[1]
for r in rows:
    if r[0] in 'bd' and MG.get(r[3])=='PASS' and 'default' in r[4]: r[8]=(r[8]+'; ' if r[8] else '')+'passes on the merged gate 85793e605a'
for r in rows:
    if 'a_filleted_box_refuses_over_its_box' in r[3]: r[1]='BOX-DOC'; r[5]='CI 51262430154, merged gate eb80d42a811'; r[8]='a plain box with its four upright edges filleted, over its parameter box: valid. The test expects the volume to refuse later'
    if 'a_cut_through_the_circles_vertex_names' in r[3] and r[5]=='p_ed': r[5]='CI 51262430154, merged gate eb80d42a811'
for r in rows:
    if 'section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and' in r[3] or 'the_torus_square_lever_off_its_centre' in r[3]: r[5]='51164651555'; r[8]='refused at 896 s and 703 s: the lever pose, union 2v3 x 5v1 on edge 4v1, intersection 3v1 x 4v1 on edge 3v1; on the merged gate no verdict in 600 s'
LOC='local, merged gate 85793e605a, 2026-12-23'
if __import__('os').path.exists('sl.jsonl'):
    _h={r[3] for r in rows}
    for l in open('sl.jsonl'):
        t,st,q,_m=json.loads(l)
        if st=='PASS' or t in _h: continue
        if 'a_thin_slabs_end_face_is_read_whole::' in t: rows.append(['c','','slow set',t,'default',LOC,'BandGap','','a slab built exactly K eps thick, at the band\'s outer edge: its test pins the question\'s own BandGap there, and the gate refuses at the finish first'])
        elif any(x in t for x in('a_lofted_arc_wall_is_a_function_of_the_sections_bulge','a_split_edges_description_carries_the_parents_image')): rows.append(['a','','slow set',t,'default',LOC,'text only','','red on main nightly 206ab86912'])
        elif st in('TIMEOUT','OOM') or st.startswith('KILLED'): rows.append(['t','UNTRACED','slow set',t,'default',LOC,f'no verdict: {st} at {q:.0f} s','','not among the times read from main nightlies'  if not f.main.get(t+'|default') else 'green on main'])
        else: print('UNPLACED',st,t)
EC='edge-in-a-corner lane, plain gate 300744510a, 2026-12-23'
rows+=[['a','','slow set','topo tongue_rows::at_interval::rows::the_control_tongue_is_never_told_it_crosses','1e-12',EC,'Departure at Edge','','main nightly 3cee88e99a refuses it at 1e-12 in the same words'],
['a','','slow set','sweep::all wedge_end_doors::a_plane_tangent_to_a_holes_union_is_embedded_whichever_side_hole_and_tilt','1e-12',EC,'text only','','main nightlies 3cee88e99a and 206ab86912 fail at 1e-12 on the same pose'],
['d','','slow set','sweep::all wedge_end_doors::a_plane_tangent_to_a_holes_union_is_embedded_whichever_side_hole_and_tilt','1e-6',EC,'text only','','a cutter tilted 1e-9 builds where the row wants Escalated: no refusal by the gate; no main reading at 1e-6'],
['d','','slow set','topo narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_or_a_distance','default',EC,'BandGap','','still refused, by a different stop: the row wants BracketBudget; green on main; the gate lane has it']]
for r in rows:
    if r[0]=='c' and any(x in r[3] for x in ('the_plate_built_far_off_the_origin','sym_9_the_brackets_leaf','sym_9_the_drive_writes')): r[8]+='; passes on the gate 300744510a'
    if r[0]=='c' and 'the_public_surface_door_is_read_only' in r[3]: r[8]+='; no such call left at 300744510a, by its source'
H1='CI 51282336056, merged gate eb80d42a811, 2026-12-23'
for t,c,rf,why in [('a_finished_revolved_body_moved_rigidly_stays_finished::a_finished_revolved_body_moved_rigidly_stays_finished_with_its_home_volume','UNTRACED','BandGap','green on main'),
('operand_gate_support_plates::plates_at_the_exact_support_of_a_frustum_and_a_torus_are_right_at_every_op','UNTRACED','BandGap','green on main; a bracket of 0 to 200, as a stalled reading leaves'),
('a_plane_moved_to_a_cone_apex::a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op','CONE-APEX','Departure at Edge','no main time read'),
('a_plane_moved_to_a_cone_apex::a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op','CONE-APEX','Departure at Edge','no main time read'),
('a_rod_down_the_donuts_tube_answers_its_chord_integral::a_rod_down_the_tubes_inner_side_answers_each_volume_its_chord_integral_does','UNTRACED','Departure at Edge','no main time read')]:
    rows.append(['b',c,'slow set','sweep::all '+t,'default',H1,rf,'','never reached by the tip probes; '+why])
rows.append(['a','','slow set','sweep::all a_sheath_grafted_on_its_blade::a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim','default',H1,'text only','','red on main nightly 206ab86912'])
_h={r[3] for r in rows}
for _z in re.finditer(r'^\s+TIMEOUT \[\s*[\d.]+s\] \([ \d/]+\) (\S+ \S+)$',open('logs/hosted_h1.txt',errors='replace').read(),re.M):
    if _z[1] not in _h: _h.add(_z[1]); rows.append(['t','UNTRACED','slow set',_z[1],'default',H1,'no verdict in 900 s','','green on main' if f.main.get(_z[1]+'|default') else 'not among the times read from main nightlies'])
MM='merge lane, PR 10038 (merge-main-2 with main 7f0c81b154), 2026-12-23'
rows.append(['t','GRAZE-CYL','slow set','sweep::all a_rigid_turn_keeps_a_slivers_volume::the_faces_beside_a_slivers_ellipse_run_its_width','default',MM,'no verdict: 25 CPU min there, 44 on the old gate','Cylinder Plane','new on main and green there; splits the slivers of a_turned_sliver_validates_and_measures_its_own_volume; row embedgate/the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver'])
rows.append(['b','CUBIC-NET','fast set','topo boolean::reduce::planar_lane_rows::a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds','default/1e-12',MM,'Departure at Edge','Plane Plane Nurbs','new on main and green there; the operand does not finish, 1v1/3v1 across Edge(7v1); main\'s own clearance::embedded refuses the same body the same way; no answer in 40 min at 1e-6; row embedgate/two-planes-meeting-at-a-straight-edge-stated-as-a-cubic-net-are-not-parted'])
rows.append(['b','PRISM-1E-6','fast set','topo boolean::reduce::planar_lane_rows::a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds','1e-6',MM+', head f97031abd3','Budget/Pairs','','new on main and green there; the union at sine 1e-4, 3v1/15v1, 255 s; main\'s own engine refuses the same body the same way; row embedgate/a-prism-crossing-a-face-at-a-ten-thousandth-over-its-trim-edge-does-not-finish-at-1e-6'])
for r in rows:
    if r[3].endswith('::the_plate_joins_an_edge_lying_in_a_face_as_one_body'): r[8]=(r[8]+'; ' if r[8] else '')+'passes at the three eps on '+MM+', head f97031abd3'
rows.append(['b','GRAZE-CYL','slow set','sweep::all a_rigid_turn_keeps_a_slivers_volume::a_sliver_built_at_interval_runs_its_width','default','local, trial merge of 2026-12-23 (0df9d83fea and five PRs)','split refused, finding not printed','','new on main; a sliver built at Interval, its split refused in 1.8 s'])
rows.append(['b','CUBIC-NET','fast set','topo boolean::reduce::planar_lane_rows::a_cubic_prism_whose_run_is_not_read_says_why_and_blames_no_operand','default','merge lane, embedgate/merge-main-3 0627fe6bd2, 2026-12-23','Departure at Edge','Plane Plane Nurbs','new on main; Edge(7v1), 40 s; the other cubic prism\'s cause'])
for r in rows:
    if '::a_kill_across_a_closed_meridian' in r[3]: r[8]=(r[8]+'; ' if r[8] else '')+'on 0df9d83fea (801 s) and merge-main-3 0627fe6bd2 (416 s) Budget/Pairs, 2v1/3v1, read by the merge lane; and on merge 3 with PR 10091, 81b220626a (435 s); passes on the trial merge, which holds PRs 10028 and 10076 besides'
    if '::a_turned_sliver_validates' in r[3]: r[8]=(r[8]+'; ' if r[8] else '')+'passes on merge-main-3 0627fe6bd2 in 2073 s (merge lane)'
rows.append(['b','LUNE-ELLIPSE','slow set','sweep::all rim_star_nodes::flat_faces_whose_rims_run_on_through_a_shared_node_are_embedded','default','embedgate/merge-main-3, told by the orchestrator, 2026-12-24','SecondOrder at Vertex','Cylinder Cylinder','new with PR 10100; foot less rod, 1v3/14v1 at Vertex(25v1), as a_rods_foot_on_a_plate_through_the_nodes_builds'])
for r in rows:
    if '::a_prism_crossing_a_face_half_a_band' in r[3]: r[8]+='; the same on the plain gate'
    if '::a_cubic_prism_crossing_a_face' in r[3]: r[8]+='; at 1e-6 no answer on the plain gate either, and at 1e-12 not run on it'
rows.append(['b','PLANE-WALL-INTERVAL','slow set','sweep::all self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil','default','PR 10266, d0241c1564, and the gate tip ac6cd8c0a6, 2026-12-24','Departure at Edge','Cylinder Plane','new on main; at Interval alone, the rod less the foot, 12v3/13v3 at Edge(27v1); main\'s own question refuses the body too and the test pins that, but the gate refuses it in the subtraction; row embedcorner/a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval'])
rows.append(['b','CONE-SEAM-1E-12','slow set','mesh::all reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose','1e-12','gate ce7c62fb66, told by the gate lane; local, embedgate/budget-runs-measure 5b9a410aa4 (merge-main-3)','Departure at Edge','Cone Plane Ellipse','the funnel x100, its split, 1v3/5v1 at Edge(6v3), 3.7 s; no cell parts beside the vertex where the section ellipse meets the seam ruling, 54 up a cone of 100, not at the apex; passes at the default eps; red on main 49b271874d too, at a later case, x300: KernelLimit, row green/main-red-the-funnel-x300-split-refuses-at-limb-2s-kernel-limit-at-1e-12'])
M4='merge 4, PR 10407, 4c1f04f940, told by the orchestrator, 2026-12-24'
for w,why in (('a_tenth_of_a_millimetre','2v3/5v3 at Edge(7v5), after 28 min'),('a_millimetre','2v3/5v3, 65,533 splits'),('three_millimetres','2v3/5v3, 65,533 splits')):
    rows.append(['b','NO-RUN-FROM-RIM','slow set',f'sweep::all a_ball_cut_from_a_cone_beside_its_apex::a_cone_less_a_ball_{w}_from_its_apex','default',M4 if 'tenth' in w else 'merge 4, 4c1f04f940, this lane, 2026-12-24','Departure at Edge' if 'tenth' in w else 'Budget/Pairs','Cone Sphere Nurbs',why+('; the pair\'s extent reads 0; its sibling at 0.01 mm is green but not certified: that test expects an earlier refusal, by the shell probe' if 'tenth' in w else '')+'; passes with the length factor off'])
rows.append(['b','NOT-THE-QUESTION','slow set','topo chart_region::lane_rows::a_shallow_touch_reads_alike_over_a_box_and_at_its_members','default',M4,'no embedding refusal: Escalated 3, TouchingBoundary 9, for 12','','the gate\'s own: passes on main 49b271874d and f53fdb898f, red on merge-main-3 0627fe6bd2'])
rows.append(['a','','slow set','sweep::all self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal','default',M4,'text only','','red on main, by the merge lane'])
rows.append(['a','','slow set','editor-core::all revalue_corpus::revalue_declared_tangency','default',M4,'text only','','red on main, by the merge lane'])
K94='PR 9894 kernel job 158300828382 (merged gate eb80d42a811)'
for r in rows:
    if 'a_thin_lemons_lune_and_half' in r[3]: r[4]='default/1e-6'; r[5]+='; '+K94
    if any(x in r[3] for x in ('review_blend_k_rk_probes::a_tilted_sketch_plane_moves_nothing','the_tilt_along_the_short_chord_leaves_every_rim','a_plane_moved_to_the_apex_band_plans')): r[8]=(r[8]+'; ' if r[8] else '')+'passes on the merged gate at every eps it failed at: '+K94
for r in rows:
    if r[0]=='b' and r[6].startswith(('no verdict','runaway')):
        if MG.get(r[3])=='FAIL': r[6]='refused on the merged gate; '+r[6]
        else: r[0]='t'
for r in rows:
    if 'a_face_through_two_vertices_on_one_point' in r[3]: r[1]='PINCHED-FACE'; r[8]+='; main\'s red is the mesher\'s (Triangulation at 7v5), the gate\'s its own'
    if 'review_cleave_nurbs_lane' in r[3] and 'm7_8_cube' in r[3]: r[1]='SPLINE-WALL-CORNER'; r[8]+='; main\'s red is its own (tier 3 takes the cube before its pcurves are minted), the gate refuses the cube besides'
TIPR='the slow set on the gate tip be8ea023f5, both lanes, 2026-12-24'
import csv as _c
_T={x['test']:x for x in _c.DictReader(open('/home/user/cad/probes/landing-census/slow-set-tip.tsv'),delimiter='\t',quoting=_c.QUOTE_NONE)}
REC={'a_kept_rim_leaving_along_the_dropped':'SECOND-ORDER-EDGE','p10_the_sliver_family':'SECOND-ORDER-EDGE','every_poked_crowns_crossing_faces':'POKED-CROWN','a_boxed_plates_volume':'NOT-THE-QUESTION','a_boxed_fillets_joints':'FAMILY-BUDGET','a_pin_alone_over_a_box':'FAMILY-BUDGET','a_pin_through_a_cube_over_a_box':'FAMILY-BUDGET','a_thin_plate_off_a_lofted_wall_settles_its_questions::':'THIN-PLATE','a_rod_crossing_a_cones_side_at_a_tangency::':'ROD-BY-CONE','the_cap_between_two_tangent_rims':'TANGENT-RIMS','two_bosses_crossing_from_a_common':'TANGENT-RIMS','a_brick_across_a_lofted_wall_is_joined':'SPLINE-WALL-CORNER','the_output_stage_merge_keeps':'SPLINE-WALL-CORNER','a_torus_crossing_the_rim':'TORUS-FITTED','a_ball_through_the_cones_apex':'BALL-WALL','a_cone_and_a_ball_off_its_axis':'BALL-WALL','a_ball_through_the_moved_cones_apex':'BALL-WALL','a_rod_or_a_cone_through_the_cones_apex':'BALL-WALL','two_cones_in_general_pose':'BALL-WALL','a_rod_across_the_inner_bound':'BALL-WALL','near_misses_answer_by_the_closed':'BALL-WALL','a_flipped_curved_face_of_the_transversal':'BALL-WALL','a_shared_rim_handed_in_clears':'NOT-THE-QUESTION','a_faces_loops_are_walked':'NOT-THE-QUESTION','a_line_crossing_a_drums_rim':'STALE-PIN','the_guard_reads_the_walls_with':'NOT-THE-QUESTION','a_face_across_its_walls_seam_at_rest':'SEAM-TWO-CELLS'}
NEWC={'a_cap_is_described_on_the_cone_only_where':'BALL-WALL','a_parted_edges_crossing_moves':'UNTRACED','a_ball_across_two_close_arcs':'UNTRACED','builds_with_k_second':'ROD-BY-CONE','a_thin_plate_wound_against':'THIN-PLATE','a_bend_decides_at_sym':'FAMILY-BUDGET','a_turned_pins_rim_runs':'FAMILY-BUDGET','a_boxed_slab_less_a_tilted_rod':'FAMILY-BUDGET','a_brick_into_the_chorded_cap':'BALL-WALL','a_rim_through_one_node_touching':'NODE','two_rods_leaning_along':'TANGENT-RIMS','two_new_walls_crossing':'NOT-THE-QUESTION','a_shared_corner_the_section_leaves':'NOT-THE-QUESTION','a_face_across_its_walls_seam':'SEAM-TWO-CELLS','the_measured_documents_contradict_nothing_at_sym_interval':'SLOW-EXACT','the_exact_channel_never_contradicts_past':'SLOW-EXACT','the_lanes_record_alike_at_the_nominal_interval::die_composed_tour':'SLOW-EXACT','a_zero_width_replay_of_the_slowest_witnesses':'SLOW-EXACT'}
NOTE={'two_rods_leaning_along':'a stale pin over a valid body; PR 10363 frees and re-pins it','two_new_walls_crossing':'a pin on a count: the bottom cap against itself is carried now','a_shared_corner_the_section_leaves':'a decision\'s old name, green at main\'s next merge','a_brick_into_the_chorded_cap':'the speed lane\'s','a_rim_through_one_node_touching':'by shape, not run with the fix','a_face_across_its_walls_seam':'main\'s own question says the same of eight such bodies: a spline face\'s window is its whole knot domain; a fix is under way on main'}
have={r[3] for r in rows}
for t,x in _T.items():
    if x['verdict']!='pass' and t not in have:
        k=next((k for k in NEWC if k in t),None); rows.append(['b' if x['verdict']=='red' else 't',next((c for j,c in REC.items() if j in t),NEWC.get(k,'UNTRACED')),'slow set',t,'default',TIPR,x['refusal'] or 'no embedding refusal','',NOTE.get(k,'')])
for r in rows:
    x=_T.get(r[3])
    if x and x['verdict']!='pass' and r[1] in('UNTRACED','','BALL-WALL','SINGLE'): r[1]=next((c for j,c in REC.items() if j in r[3]),r[1])
    if r[0] in 'td' and x and x['verdict']=='red': r[0]='b'; r[8]+=('; ' if r[8] else '')+'red on the tip be8ea023f5'
    for k,c,n in (('lofted_continuation_walls_carry','SPLINE-WALL-CORNER','cause as the wavy loft\'s first, PR 10466; by shape, not run with the fix'),('a_seam_near_a_node_answers_alike','NODE','by shape, not run with the fix'),('the_reflex_site_off_the_pins_poses','GRAZE-PLANE','the plane sliver class; by shape, not run with the fix'),('shelling_the_curved_loft_refuses','NOT-THE-QUESTION','the shell door\'s own clearance budget answers before tier 3')):
        if k in r[3]:
            r[1]=c; r[8]+=('; ' if r[8] else '')+n
            if x and x['verdict']=='red' and r[0] in 'td': r[0]='b'
for r in rows:
    if 'a_kept_rim_leaving_along_the_dropped' in r[3] or 'p10_the_sliver_family' in r[3]: r[0]='c'; r[1]=''; r[8]+=('; ' if r[8] else '')+'rightly refused: a nested kiss whose material crescent the Boolean leaves two seams and a record on, where two cusp edges are owed (TANG); re-pin after PR 10264, its lane; read from the sources, not run'
_M={x['test']:x for x in _c.DictReader(open('/home/user/cad/probes/landing-census/main-18fccdcb6b.tsv'),delimiter='\t',quoting=_c.QUOTE_NONE)}
for r in rows:
    x=_M.get(r[3])
    if x: r[8]+=('; ' if r[8] else '')+'on main 18fccdcb6b: '+x['on main 18fccdcb6b, default eps']
    if x and x['on main 18fccdcb6b, default eps']=='red' and r[0]=='b': r[0]='a'; r[1]=''
    if 'shelling_the_curved_loft_refuses' in r[3]: r[8]+=' (main\'s ebdd98e5eb8 builds this shell and renamed the test; comes with merge 5)'
# main's nightly b5f71c32d3 of 2026-12-24, two hours after main's commit in the tip: whose red is it
_N='main b5f71c32d3 (nightly 51517239357), default eps'; FIXED={'every_hand_written_walk_is_held':'main\'s 7e205909f93 fixes it','the_polygon_close_is_written_once':'main\'s 7e205909f93 fixes it','every_site_that_reads_rust_source':'main\'s 7e205909f93 fixes it','torus_ring_rows::':'re-pinned on main since'}
for r in rows:
    x=_T.get(r[3])
    if not x or x['verdict']=='pass': continue
    n=x[_N]; add=lambda w:r.__setitem__(8,r[8]+('; ' if r[8] else '')+w); f=next((w for k,w in FIXED.items() if k in r[3]),None)
    add('main b5f71c32d3: '+n)
    if f: r[0]='a'; r[1]=''; add(f)
    elif n.startswith('red') and not x['refusal']: r[0]='a'; r[1]=''
    elif n.startswith('no-verdict'): r[0]='a'; r[1]=''; add('main gives none at 1,800 s either')
    elif n.startswith('red') and r[0]=='b': add('main\'s red is another failure; the gate refuses a body besides')
    elif n.startswith('pass') and 'a_thin_slabs_end_faces_are_read_whole_in_every_pose' in r[3] and r[0]=='a': r[0]='c'; add('as its sibling at Interval, by name')
    elif n.startswith('pass') and 'a_seam_split_a_hair_off' in r[3]: r[0]='b'; r[1]='GRAZE-CYL'; add('main passes it now; cause as its sibling the_seam_split_census, by shape')
    elif n.startswith('pass') and r[0]=='d': r[0]='t'; r[1]='SLOW-EXACT'
    if r[1]=='UNTRACED' and r[3].startswith('mesh::all') and ('Sphere' in x['refusal'] or 'ball' in r[3]): r[1]='BALL-WALL'; add('cause by its pair\'s kinds')
    if r[1]=='SLOW-EXACT' and 'e6_split_reads' not in r[3]: r[0]='a'; r[1]=''; add('main was as slow, or killed, until PR 10178 (nightly d35fffba5b); comes with merge 5'+(': a checker\'s cost in the test, the build takes 5 s' if 'the_measured_documents' in r[3] else ''))
    if r[1]=='BOX-DOC' and 'a_filleted_box_refuses' in r[3]: r[1]='FAMILY-BUDGET'; add('main builds the body now and its red is a stale pin on its own old refusal')
    if 'a_thin_far_ellipses_level' in r[3]: r[0]='c'; r[1]=''; add('a pinned count: 936 of 1,024 reads answered, not 928')
if __name__=='__main__':
    print(collections.Counter((r[2],r[0]) for r in rows),len(rows))
    C=collections.Counter(r[1] for r in rows if r[0] in 'bt')
    for c,n in C.most_common(): print(n,c,m.ROW.get(c,('?',None))[0][:70],'|',m.ROW.get(c,('?',None))[1])
    print([r[3].split('::')[-1] for r in rows if r[1]=='SINGLE' or r[1] not in m.ROW and r[0] in 'bt'])
    print('d:',[r[3].split('::')[-1] for r in rows if r[0]=='d'])
    with open('/home/user/cad/probes/landing-census/reds.tsv','w') as o:
        import os as _os
        NM={}
        if _os.path.exists('rr.jsonl'):
            from cls import why as _why
            W={'PASS':'passes','GONE':'no test of this name','TIMEOUT':'no verdict in 900 CPU s','OOM':'no verdict: over 4.7 GB'}
            for l in open('rr.jsonl'):
                x=json.loads(l); NM[x[0]]=W.get(x[1]) or ('refused: '+_why(x[3]) if x[1]=='FAIL' and _why(x[3]) else 'red, refusal not printed' if x[1]=='FAIL' else x[1])
        o.write('class\tcause\tset\ttest\tred legs\trun\trefusal\tface (and shared edge) kinds\twhy\tat b000da9d4a, default eps\n')
        for r in sorted(rows): o.write('\t'.join(map(str,r))+'\t'+NM.get(r[3],'not run there: read at the head in "run"')+'\n')
    json.dump(rows,open('rows.json','w'))
