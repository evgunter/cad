# heads.py: adds to reds.tsv and rest.tsv the head each reading was made on, and the latest reading with its head; run after mk.py and resttab.py
import json,csv,re,os,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S); P='/home/user/cad/probes/landing-census/'
from cls import why
T='0df9d83fea with PRs 9967, 10091, 10055, 10028 and 10076'; M3='5b9a410aa4 (merge-main-3 0627fe6bd2 and probes that are off)'
SRC=[('rr.jsonl','b000da9d4a'),('rrt.jsonl',T),('rrt-t2.jsonl','04b48b49c0'),('rrt-t2b.jsonl','04b48b49c0'),('rrt-t2c.jsonl','04b48b49c0'),('rrt-t2d.jsonl','04b48b49c0'),('rrt-t2e.jsonl','04b48b49c0'),('rrt-five.jsonl',M3),('rrt-brm.jsonl',M3),('rrt-t2f.jsonl',M3),('rrt-t2g.jsonl',M3),('rrt-t2h.jsonl',M3),('rrt-new.jsonl',M3)]
W={'PASS':'passes','GONE':'no test of this name','TIMEOUT':'no verdict at the cap','OOM':'no verdict: over 4.7 GB','NOTRUN':'ignored'}
L={}
for f,h in SRC:
    if os.path.exists(S+f):
        for l in open(S+f):
            x=json.loads(l)
            if x[1]=='NOTRUN': continue
            w=why(x[3]) if x[1]=='FAIL' else ''; L[x[0]]=(W.get(x[1]) or ('refused: '+w if w else 'red, refusal not printed' if x[1]=='FAIL' else x[1]),h)
# read by the reflex-corner lane on the gate tip, 2026-12-24, in CI's build settings
TIP='be8ea023f5, told by the reflex-corner lane'
for r in list(csv.reader((l for l in open(P+'reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE)):
    k=r[3].split('::')[-1]; w={'a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own':'passes, at 1e-6 and 1e-12 too','a_brick_across_the_fillet_cylinder_by_its_ruling_crosses_at_interval_and_one_past_its_trim_is_clear':'passes, at 1e-6 and 1e-12 too','the_turn_recourse_builds_at_each_end_it_names':'passes, at 1e-6 and 1e-12 too','the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor':'gone: now the_strut_unions_are_embedded_through_their_seam_vertex, which passes, at 1e-6 and 1e-12 too','a_rod_in_a_bore_as_extruded_builds_and_its_unions_self_touches_are_unread':'refused: BoundaryCrossesItselfUndecided; main holds the same finding, asserted after the build','band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form':'refused, at 1e-12 too; green at 1e-6 only by an older pin on the union'}.get(k)
    if w: L[r[3]]=(w,TIP)
for f in ('slow-set-tip.tsv',):
    if os.path.exists(P+f):
        for x in csv.DictReader(open(P+f),delimiter='\t',quoting=csv.QUOTE_NONE):
            v=x['verdict']; L[x['test']]=('passes' if v=='pass' else 'no verdict at the cap' if v=='no-verdict' else 'refused: '+x['refusal'] if x['refusal'] else 'red, not by the question',x['head'])
for x in csv.DictReader(open(P+'gate-a644385f3ea.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE): L[x['test']]=({'pass':'passes','no-verdict':'no verdict in 1,500 CPU s'}.get(x['verdict'],'refused: '+x['first refusal']),x['head'])
# merge 5 in the gate: half 1 of the slow set, and the by-name run (default eps)
for f in ('slow-set-m5-1of2.tsv','by-name-139efb1dead.tsv'):
    for x in csv.DictReader((l for l in open(P+f) if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE):
        v=x['verdict']; L[x['test']]=('passes' if v=='pass' else 'no verdict at the cap' if v=='no-verdict' else 'refused: '+x['refusal'] if x['refusal'] else 'red, not by the question',x['head'])
for x in csv.DictReader((l for l in open(P+'told-by-lanes.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE): L[x['test']]=(x['reading'],x['head'])
def head(run):
    if 'on PR 9827' in run: return '85793e605a with PR 9827'
    if 'be8ea023f5' in run: return 'be8ea023f5'
    c=[x[:10] for x in re.findall(r'\b(?=[0-9a-f]*[a-f])[0-9a-f]{10,11}\b',run) if not x.startswith('7f0c81b154')]; m=c[-1:] 
    if 'merge-main-2' in run and 'head' not in run: return '0df9d83fea'
    if 'trial merge' in run: return T
    if m: return m[0]
    if run.startswith('embedgate/merge-main-3'): return 'merge-main-3, commit not told'
    if 'PR 9757' in run: return '0a196eef52'
    if 'PR 9894' in run: return 'eb80d42a81'
    if '51262430154' in run: return '4429e6991d'
    if 'edge-in-a-corner' in run: return 'not told: the lane\'s own tree'
    if run in('local',) or run.startswith(('p_','5116','5118','5120')): return '9053a00a6d'
    return 'not known'
# held by the row embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run: the stuck pair's extent read at zero, or the test passes with the length factor off
RUN={'a_ball_scraping_the_wall_refuses_at_the_section_pass':'extent read at 5.6e-17','a_ball_scraping_the_tube_builds_through_a_cut_in':'extent read at 1.1e-19; passes with the factor off','a_rod_across_the_inner_bound_builds_at_its_volume':'extent read at 0','a_sphere_face_bounded_by_a_spline_section_meshes':'extent read at 0; passes with the factor off','a_cone_less_a_ball_a_tenth_of_a_millimetre_from_its_apex':'extent read at 0; passes with the factor off','a_cone_less_a_ball_a_millimetre_from_its_apex':'passes with the factor off','a_cone_less_a_ball_three_millimetres_from_its_apex':'passes with the factor off','the_spline_section_bodies_read_lifts_that_close':'passes with the factor off','a_loops_edges_read_simple_knots_at_every_scale':'passes with the factor off','every_reachable_crossing_pose_refuses_typed_or_answers_correctly':'passes with the factor off','a_ball_centred_inside_a_cylinder_wall_meshes':'passes with the factor off','a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip':'passes with the factor off','review3_a_meeting_off_the_carrier_says_so':'passes with the factor off'}
OPEN={'a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order':'FITTED-CORNER by shape: ∪ and ∩ refused by the question, Departure at a vertex shared alone; ∖ by tier 3 prime, which calls it a crossing: main does too (row a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing, PR 10472, meetings lane)','a_rod_near_the_generator_builds_in_every_order':'FITTED-CORNER by shape: ∪ and ∩ refused by the question, Departure at a vertex shared alone; ∖ by tier 3 prime, which calls it a crossing: main does too (row a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing, PR 10472, meetings lane)','near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed':'red for the two unions of Lbot nt e0 a12 d-1e-9, a vertex read just past the band (1.0000000005662486e-9): embedgate/newell-centroid-first may restore it, else the re-pin in PR 10451, held; also hides two valid bodies refused, class h by itself, see hidden.tsv','every_offered_tolerance_passes_just_below_it':'shared-edge lane: to run on PR 10399','every_brick_booleans_face_holds_only_member_faces_on_its_plane':'plane-vertex lane: checked first against PR 10310','a_ball_across_a_cylinder_wall_centre_inside':'open: passes with the factor off, but the extents seen in its first 70 s were 0.4 to 1.0'}
def held(t): k=t.split('::')[-1]; return 'no-spanned-run: '+RUN[k] if k in RUN else OPEN.get(k,'')
# the merge lane's check of the class-a rows on merge 5's code (probes/landing-notes/reds-table-check.md, branch embedgate/review-briefs, 2026-12-24): class ab is red on main and refused, or unanswered, by the gate for its own reason too
CK='merge 5 code (PR 10524), read by the merge lane 2026-12-24'
AB={'a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms':('CONE-APEX','Budget/Pairs','Budget, Pairs, 1v3 and 6v3: the half does not finish'),'a_plane_through_a_45_degree_cones_apex_cuts_its_closed_forms':('CONE-APEX','Budget/Pairs','Budget, Pairs, 1v3 and 6v3: the half does not finish'),'a_plane_through_a_60_degree_cones_apex_cuts_its_closed_forms':('CONE-APEX','Budget/Pairs','Budget, Pairs, 1v3 and 6v3: the half does not finish'),
'a_seam_split_a_hair_off_tangency_reads_no_side_inside_out':('GRAZE-CYL','Budget/Pairs','a side does not finish: Budget, Pairs, 3v1 and 9v3; main: too few poses build'),'a_rim_near_a_node_answers_alike_in_either_operand_order':('','ResultInvalid','at 0.3 zeros off one of six is ResultInvalid; main fails later, at 30,000 zeros off'),
'a_face_through_two_vertices_on_one_point_tessellates':('PINCHED-FACE','Departure at Edge','the body does not finish, 7v5 and 12v1; main: the mesh refuses'),'a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers':('SPLINE-WALL-CORNER','Departure at Edge','the cube is refused; main: it finishes where a refusal is pinned'),'subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door':('SPLINE-WALL-CORNER','Departure at Edge','the cube is refused; main: it finishes where a refusal is pinned'),
'the_leaves_that_differ_are_parted_and_none_is_a_flip':('','one leaf fewer','17, 47, 63 certified for the pinned 18, 46, 63; main: a later assertion fails'),'the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer':('V-CORNER3','Departure at Vertex','two plane pairs refused, read by this lane on 139efb1dead; main: a later comparison fails'),'a_ball_scraping_the_wall_refuses_at_the_section_pass':('','no verdict in 40 minutes','main is red with a text')}
LEFT={'a_bushing_stacked_on_its_own_axis_glues_its_walls','the_polygon_close_is_written_once_in_shipped_src','the_migrated_world_is_the_pre_c_product','every_corpus_body_meshes_to_its_committed_digest','the_corpus_digests_the_same_bytes_at_one_and_four_threads','no_production_source_writes_a_vertex_table','the_body_two_tipped_cones_share_is_refused_within_a_few_splits','a_lofted_arc_wall_is_a_function_of_the_sections_bulge','a_lofted_lens_blade_certifies_its_sign_and_its_number','a_thin_slabs_end_faces_are_read_whole_in_every_pose','the_guard_reads_the_walls_with_their_shared_rims_handed_in','a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders','review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor','a_split_edges_description_carries_the_parents_image','every_hand_written_walk_is_held_to_its_declaration','the_consumers_paths_never_contradict_the_exact_oracle','the_square_wall_arm_agrees_with_the_traced_section','a_needle_cavity_builds_at_every_definite_width_and_holds_it_as_a_void','a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does','a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does','a_torus_ring_run_winds_its_island_as_the_oracle_does','a_cavity_the_engine_cannot_certify_refuses_uncertified','shelling_the_curved_loft_refuses_at_a_walls_fit_or_at_tier_three'}
M5='139efb1dead, this lane, 2026-12-24'
NEWR=[('a','','sweep::all a_closed_spline_wall_cut_across_its_seam::a_half_space_beside_the_seam_leaves_its_closed_form',M5,'BoundaryMeetsItself','red on main too; PR 10576 cures it there'),
('a','','sweep::all a_closed_spline_wall_cut_across_its_seam::a_notch_across_the_seam_leaves_its_volume',CK,'BoundaryMeetsItself','red on main too; PR 10576 cures it there'),
('b','SPLINE-WALL-CORNER','sweep::all a_cut_loft_unites_again::a_cut_half_against_a_brick_flush_with_its_cut',M5,'Departure at Edge','a lofted wall against the cutting plane on their spline edge; see known-losses.tsv'),
('b','SPLINE-WALL-CORNER','sweep::all a_cut_loft_unites_again::a_cut_barrels_halves_hold_its_volume_and_their_union_refuses',CK,'Departure at Edge','a lofted wall against the cutting plane on their spline edge, past the depth floor'),
('b','SPLINE-WALL-CORNER','sweep::all a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again',CK,'Departure at Vertex','lofted wall and plane'),
('b','SPLINE-WALL-CORNER','sweep::all encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit',CK,'Budget/Pairs','the cavity, two spline walls; takes the place of shelling_the_curved_loft_refuses_at_a_walls_fit_or_at_tier_three'),
('t','UNTRACED','sweep::all a_profile_touching_its_axis_twice_revolves::a_line_refused_without_building_is_refused_by_the_build',CK,'no verdict in 40 minutes','filed P2 by the merge lane')]
# tests that pass while a valid body in them is refused
T0='trial merge'
HID={'sweep::all torus_region_probe::random_queries_read_the_truth':'TORUS-MERIDIAN','sweep::all review_5956_r1_probes::r1_other_half_angles':'CONE-APEX','sweep::all spline_spiric_operands::a_slab_through_the_lofted_cylinders_wall::b_meet_o_and_b_less_o':'SPLINE-WALL-CORNER','sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume':'GRAZE-CYL','sweep::all split_tangent_edge_curved::a_near_graze_of_a_cylinder_never_answers_wrongly':'GRAZE-CYL','topo boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane':'TIE-CORNER','topo boolean::refusal_routes::offer_rows::every_offered_tolerance_passes_just_below_it':'THIN-WEDGE'}
def fix(name,key,first):
    rows=[r for r in csv.reader(open(P+name),delimiter='\t',quoting=csv.QUOTE_NONE) if not r[0].startswith('#')]; h=rows[0]
    n=h.index('head') if 'head' in h else len(h); h=h[:n]; i=h.index('test'); o=open(P+name,'w')
    if name=='reds.tsv': o.write('# NOT A WHOLE COUNT: the slow set has been read at the default eps alone, on any gate head. A slow test red only at 1e-6 or 1e-12 is not here unless a lane met it. The fast sets were read at the three. To close with merge 4.\n')
    o.write('\t'.join(h+['head','latest reading, default eps','head of the latest','to be asked again']+(['held by'] if name=='reds.tsv' else []))+'\n'); U=[]
    if name=='reds.tsv':
        for r in rows[1:]:
            if r[i] in HID: r[h.index('class')]='h'; r[h.index('cause')]=HID.pop(r[i])
        rows=[rows[0]]+[r for r in rows[1:] if r[i].split('::')[-1] not in LEFT]; C,D,Y=h.index('class'),h.index('cause'),h.index('why')
        for r in rows[1:]:
            k=r[i].split('::')[-1]
            if k in AB: c,rf,why=AB[k]; r[C]='ab'; r[D]=c or r[D]; r[Y]='red on main and the gate stops it as well: '+rf+'; '+why+' ('+CK+')'
            if k=='two_bosses_crossing_from_a_common_vertex_are_not_embedded': r[C]='c'; r[D]=''; r[Y]='its fixture wants a finished body from two bosses that cross ('+CK+')'
        for c,ca,t,run,rf,why in NEWR: rows.append([{'class':c,'cause':ca,'set':'slow set','test':t,'red legs':'default','run':run,'refusal':rf,'why':why}.get(k,'') for k in h[:n]])
        for t,c in HID.items(): rows.append([{'class':'h','cause':c,'set':'slow set','test':t,'red legs':'none: the test passes','run':T0,'why':'a valid body in it is refused; see hidden.tsv and pair-readings.tsv'}.get(k,'') for k in h[:n]])
    for r in rows[1:]:
        r=r[:n]; hd=first(dict(zip(h,r))); a,b=L.get(r[i],('',''))
        old=(a=='passes' and b not in(M3,TIP,'be8ea023f5','a644385f3ea')); a=a and (a+', a valid body refused inside' if a=='passes' and r[0]=='h' else a); r+=[hd,a or 'as first read',b or hd,'yes: green, older than merge 3' if old else '']+([held(r[i])] if name=='reds.tsv' else []); U.append(hd); o.write('\t'.join(r)+'\n')
    import collections; print(name,collections.Counter(U).most_common(14)); print(sum(1 for l in open(P+name) if 'green, older than merge 3' in l))
fix('reds.tsv','run',lambda r:head(r['run'])); fix('rest.tsv','',lambda r:T)
