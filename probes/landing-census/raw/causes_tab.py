import json,re,collections,subprocess
import deep, map as m
R=json.load(open('rows.json')); D=deep.D
def sig(t):
    """cause by the first traced finding's exit, or None"""
    v=D.get(t)
    if not v: return None
    _,k,a,x=v[0]
    curved=lambda k:[w for w in k.split()[:2]]
    if a.startswith('Departure/Vertex'):
        if 'ROOT(ok@0,ok@0)' in x: return 'V-THROUGH'
        if '@16350' in x: return 'REFLEX-CURVES'
        if re.search(r'ROOT\((Structural@10906,Structural@10906|ok@0,Structural@10906)',x): return 'JUNCTION'
    if a.startswith('Departure/Edge') and re.search(r'ROOT\(.*@(10906|8075)',x): return 'JUNCTION'
    if a.startswith('Departure/Edge') and re.search(r'ROOT\(.*@(18391|14901)',x) and 'Torus' in k: return 'TORUS-FITTED'
    if a.startswith('Departure/Edge') and 'Cylinder Cylinder Ellipse' in k: return 'LUNE-ELLIPSE'
    return None
m.ROW['REFLEX-CURVES']=('A reflex corner of two curves at a vertex shared alone (`Structural@16350`)',None)
m.ROW['JUNCTION']=(m.ROW['JUNCTION'][0],m.ROW['JUNCTION'][1])
Q=json.load(open('unreached.json')) if 0 else 0
SAY={
'JUNCTION':'a curved face\'s corner where two curved edges it shares meet: neither edge is read past the vertex, so the pair is refused at the root',
'V-THROUGH':'two plane faces that meet at one vertex and both run straight on through it along a curve: both are read, and nothing separates them there',
'REFLEX-CURVES':'a face\'s corner of over a straight angle between two curves, at a vertex the pair shares alone',
'NODE':'where a rod or bore meets a node of two equal cylinders (untraced or no verdict)',
'BALL-WALL':'a face bounded by one closed fitted section has no run from it, so its pair\'s extent is zero and no cell certifies (read on 4 bodies of 5 tried; the rest by shape)',
'TIE-tangent':'a line and an arc recorded as tangent at a point of one solid',
'V-TANGENT':'two faces tangent at a vertex they share alone: each is read, and no separator parts them down to the floor',
'V-NEAR':'plane faces at a vertex they share alone that stay in the band beside it down to the floor',
'TIE-curve':'two edges of one solid recorded along one circle',
'TORUS-FITTED':'a torus face\'s corner beside its fitted section edge with a plane',
'ARC-RETURN':'a cap and a wall share an arc 64 eps long, shorter than the smallest cell: one cell holds both ends and three edges',
'TORUS-MERIDIAN':'two torus faces across their shared meridian, whose seam has no known place on the period',
'CONE-APEX':'a cone cell beside its apex against a plane',
'SPLINE-CUSP':'two spline walls that meet smooth or at a cusp, at second order',
'LUNES':'two sphere faces that share meridians and a pole','LUNES-SIDECUT':'probably the same as the lunes; not traced to it',
'RUNCUTS':'a plane beside a spline wall over a long thin strip: the run is cut until its budget',
'FILLET-TURN':'the two corners of a short edge held in one cell, cylinder against plane',
'SPINDLE-RIM':'a spindle face at its apex','UNRECORDED':'two faces meeting at a point that no record states',
'COLLAPSED':'a spline wall at its collapsed side','GRAZE-CYL':'a long sliver between a cylinder and a plane that part very slowly',
'LUNE-ELLIPSE':'two cylinder faces along an ellipse they share near a node of the two cylinders: both are read, and nothing parts them down to the floor',
'V-ARC-CORNER':'a plane corner of a line and an arc at a vertex shared alone','PIERCE-WIDE':'a plane face stuck on the shared edge at a pierce',
'KISS-VOID':'two cylinder walls tangent along a recorded line, material on both sides of it, where the op keeps each wall\'s own seam and owes two cusp edges','STRIP2':'a strip whose two long sides are both shared with one face',
'HOLLOW-CONE':'a cone cavity against its cap across a hyperbola','TIE-unread-sides':'the sides of a pinch at a vertex on a seam or arc',
'TIE-in-band':'a pinch whose sides are decided only inside the band','TIE-vertex-face':'a vertex resting on a cylinder face',
'TIE-offplanes':'an edge touching a face where one of them is curved','TIE-edgeface-tied':'an edge on a face where another record already cuts the edge',
'TIE-edgeface-end':'an edge on a face with an end no record states','TIE-facepoint':'two faces recorded as touching at a point',
'V-CORNER3':'a plane corner cell holding a third edge','V-CORNER4':'a plane vertex with more than four edges in one cell',
'REFLEX-THREE':'three line edges at a reflex plane corner','SMALL-FACE':'a plane face small enough to lie in one cell',
'SLIT-CONE':'a slit in a cone against a plane','SLIT-END':'a slit\'s end where the rim runs straight on','FLUSH':'plane faces that meet flush along a cut line',
'TORUS-CUT-SMALL':'not known: a torus cut at a very small tube radius','LEMON':'a thin lemon against its caps','PINCHED-WALL':'a cylinder face that passes one vertex twice',
'IN-BAND-OFF-EDGE':'faces inside each other\'s band away from their shared edge','BAND-CUT':'a blend band across a post\'s cut, at Interval',
'HORN':'a line and an arc that leave a plane vertex tangent','NOTCH-END':'a plane cell at the end of a notch','NARROW':'a turned thin sector',
'SEAM-ON-WALL':'a cylinder and a plane at a vertex of a seam on the wall','PINNED':'a loft\'s pinned joint at its collapsed side','BOX-DOC':'a round hole over a document box',
'TIPS':'editor-core tangency unions; not traced','UNREAD-REFUSAL':'not known: the test does not print its refusal','SINGLE':'not one cause: tests whose exit matches no group'}
LANE={'LEMON':'accepted into the merge as red; row a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts (P1)','V-TANGENT':'carry lane, diagnosis','ARC-RETURN':'embedgate/arc-return lane (files the row)','RUNCUTS':'embedgate/arc-return lane, after ARC-RETURN','TIE-curve':'line-and-arc lane, next','JUNCTION':'PR 9827 (EMBED), aimed at it','V-THROUGH':'implementer lane, embedgate/pinned-two-face-pair','PINNED':'embedgate/pinned-two-face-pair','SPINDLE-RIM':'gate lane','TIE-tangent':'line-and-arc lane','LUNES':'EMBEDWALK','BALL-WALL':'runaway lane','TORUS-FITTED':'runaway lane is filing the row'}
VT={1:('an edge leaving outside the other face\'s corner is asked for a tie','embedgate/a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie'),
2:('no tie is kept across a shared point key','embedgate/a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate'),
3:('two faces of one plane touching at a point',None),4:('the stuck check refuses before the tied-vertex proof is asked',None),
5:('a face stuck at a corner of two shared arcs is refused at the root','embedchart/a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against'),
6:('the tied-vertex proof does not read a rim run on through two arcs',None),7:('a corner with a curved edge is read through a straight-sided stand-in',None),
8:('no fact is kept for an edge leaving inside the other face\'s corner','in flight: embedgate/edge-in-a-corner'),9:('two faces overlapping in one tangent plane',None),
10:('two walls in one tangent plane, each holding half the ruling they touch along',None),11:('two rims crossing in one plane, the walls leaving it on opposite sides',None),
12:('two faces of one cylinder at a corner of 270 and 90 degrees',None),13:('the split floor is a share of the larger face\'s area',None),
14:('a curved face\'s horn beside a shared edge','embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner')}
HUB='embedgate/fourteen-bodies-refused-where-two-faces-meet-at-one-vertex (P1, on embedgate/tangent-at-a-vertex)'
def vt(c):
    n=[int(x) for x in c[3:].split('+')]
    return '; '.join(f'{i}: {VT[i][0]}' for i in n), HUB+''.join(f'; {i}: {VT[i][1]}' for i in n if VT[i][1])
def st(row):
    if not row: return 'none'
    for ref in (('HEAD','origin/embedgate/merge-main','origin/main') if row.split('/')[1].startswith(('a-plane-horn-of-two','a-hole-cut')) else ('origin/main','HEAD'))+('origin/embedgate/merge-main','origin/embedgate/gate'):
        r=subprocess.run(['git','-C','/home/user/cad','show',f'{ref}:work/{row}.md'],capture_output=True,text=True)
        if r.returncode==0:
            g=lambda k:(re.search(rf'^{k}: *(.*)$',r.stdout,re.M) or [0,'-'])[1]
            where={'origin/main':'main','HEAD':'this branch'}.get(ref,'the gate')
            return f'{row} ({g("priority")}, {g("status")}, on {where})'
    return row+' (not found)'
S={}
for f in ('sm.jsonl','su.jsonl'):
    if not __import__('os').path.exists(f): continue
    for l in open(f):
        t,s,q,_=json.loads(l); S[t]=s
for r in R: # the merge lane's fast sets at the default eps, 2026-12-23
    if r[2]=='kernel job' and 'default' in r[4].split('/') and r[3].split(' ')[0].split('::')[0] in('topo','sweep'): S.setdefault(r[3],'FAIL')
S['sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row']='FAIL'
SHAPE={
'JUNCTION-A':('a_curved_mate_with','a_tilted_rod_through','the_reorder_leg','the_fenced_poses','a_turn_a_microradian','every_reachable_crossing','a_rod_through_a_drum','every_op_on_a_cone_wall','the_unit_ball_and','a_rim_crossing_builds','in_two_loops','a_rod_off_the_axis','a_radial_hole','the_door_names_the_flipped_face','a_flipped_curved_face_of_the_transversal_union','a_transversal_pose_builds','a_loops_cut_beside','the_unions_ask_refuses','the_filed_turn_builds','a_lofted_cylinder_less_a_ball','two_rods_crossing_build_and_mesh','a_cone_against_a_tilted_rod_meshes','a_thin_rod_by_a_balls_pole'),
'V-THROUGH':('a_crescents_bodies_read_right','ellipse_rims_tangent_inside'),
'VT 1':('a_plane_tangent_to_a_two_arc_holes',),'VT 1+2+3':('a_boolean_tangent_to_a_two_arc',),'VT 1+14':('a_tilted_dipping_round',),'VT 8':('a_difference_leaving_a_cusp_beside',),
'VT 7+8':('review_4781_kiss',),'VT 7+8+9+10':('rims_crossing_on_tangent','no_body_at_the_crossing_rims'),'VT 4+7':('ellipse_rims_tangent_outside',),'VT 5+6':('two_slanted_rims_tangent','the_bodies_at_the_slanted'),
'VT 11':('the_tangent_site_keeps',),'VT 12':('a_half_rods_rim',),'VT 13':('the_contact_recourse_is',),'CLEARED':('every_corner_patch_encodes',),'SINGLE':('a_box_along_an_inflection',),
'SECTION-END':('a_section_end_reads_the_same','a_section_end_at_the_band_edge'),
'SPHERE-REFLEX':('a_ball_across_a_lofted_wall_is_joined',),'LOFT-WALL':('a_slab_round_the_prism',),
'_none':(),
'JUNCTION-B':('a_rod_inside_the_tubes','a_plane_nearly_through','a_rod_across_the_tube','a_plane_at_45','a_general_pose_builds','the_spline_edge_placement','two_donuts_in','a_drum_against','a_ball_against_a_donut_carries','a_torus_operand_passes'),
'JUNCTION-C':('a_split_through_a_hole_walls','a_plane_tangent_to_a_holes','a_boolean_tangent_to_a_holes','a_far_stated_planes'),
'CONE-APEX':('two_cones_through_one_apex_cross',),
'CAP-CORNER':('a_trace_between_two_edges_in_one',),
'JUNCTION-FREED':('a_rod_across_the_outer_equator',)}
m.ROW['JUNCTION-A']=('','embedchart/a-shared-section-edge-running-on-along-an-unshared-one-at-a-straight-angle-is-read-by-no-run-on-a-sphere')
m.ROW['JUNCTION-B']=('','embedchart/a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading')
m.ROW['JUNCTION-C']=('','embedchart/a-hole-cut-tangent-to-its-rim-at-a-vertex-pinches-its-cap-and-wall-there-and-neither-is-read')
m.ROW['JUNCTION-FREED']=('',None); m.ROW['CAP-CORNER']=('','embedcorner/a-plane-horn-of-two-arcs-is-read-by-no-corner')
m.ROW['THIN-BORE']=('','embedwalk/a-bore-under-one-and-a-tenth-bands-spends-the-pair-budget')
SAY['THIN-BORE']='a torus bore about one band wide: its cells are halved until the budget'
m.ROW['STALL']=('','embedgate/a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts')
m.ROW['CLEARED']=('',None)
m.ROW['UNTRACED']=('',None)
m.ROW['SECTION-END']=('',None)
SAY['SECTION-END']='a cylinder face\'s corner where a shared ruling meets an unshared ellipse at 90 degrees, unread at depth (after the V-THROUGH refusal the same bodies meet first)'
LANE.update({'SECTION-END':'none; the JUNCTION A lane is asked whether its decided-angle corner covers it','JUNCTION-C':'JUNCTION A lane, after its PR','VT 1':'embedgate/pinned-two-face-pair','VT 1+2+3':'1: embedgate/pinned-two-face-pair; 2, 3: none','VT 1+14':'1: embedgate/pinned-two-face-pair; 14: none','VT 8':'embedgate/edge-in-a-corner (PR 9885), then embedgate/pinned-two-face-pair','VT 7+8':'8: PR 9885, then embedgate/pinned-two-face-pair; 7: none','VT 7+8+9+10':'8: PR 9885, then embedgate/pinned-two-face-pair; rest none','VT 4+7':'none','VT 5+6':'none','VT 11':'none','VT 12':'none','VT 13':'none'})
m.ROW['SPHERE-REFLEX']=('',None); SAY['SPHERE-REFLEX']='a ball\'s corner of about 281 degrees between a spline edge and its own circle'
m.ROW['LOFT-WALL']=('',None); SAY['LOFT-WALL']='a plane\'s corner of about 80 degrees between two spline edges, one shared with a lofted wall, unread at depth'
SAY.update({'UNTRACED':'not known yet: found on the merged gate, not traced','CLEARED':'nothing: passes on the merged gate','STALL':'nothing new: main ends a distance reading after 256 idle cuts, so the search gives up','JUNCTION-A':'a curved face\'s corner where a shared spline edge runs straight on into one the pair does not share (unread face: cylinder 10, sphere 13, torus 2, cone 2)',
'JUNCTION-B':'a torus face\'s corner between its own circle, shared, and an unshared section spline, at a decided angle',
'JUNCTION-C':'a cap and a hole\'s wall that each pass one vertex twice, where the cut touches the rim',
'JUNCTION-FREED':'nothing: passes with PR 9827','CAP-CORNER':'a plane cap\'s corner between two ellipse arcs that leave a vertex in one direction, at a vertex two caps share alone',
'JUNCTION':'the same root refusal, corner not logged'})
LANE.update({'STALL':'accepted into the merge as red; the RUNCUTS prototype may fix it','CAP-CORNER':'arc-return lane, after RUNCUTS','JUNCTION-A':'embedgate/one-shared-run','JUNCTION-B':'embedgate/torus-line-beside-a-row','JUNCTION-C':'carry lane, to compare','JUNCTION':'none','JUNCTION-FREED':'PR 9827, on main','LUNE-ELLIPSE':'merge lane'})
LANE.update({c:'embedgate/plane-vertex-many-edges, diagnosis first' for c in ('SLIT-END','FLUSH','REFLEX-THREE','V-CORNER3','V-CORNER4')})
LANE['LUNES']='PRs 9479 and 9774, on main, free two; three seam siblings wait for pole-joints, not started'
LANE['LUNES-SIDECUT']='none; reread once PRs 9479 and 9774 are in the gate'
LANE.update({'CONE-APEX':'cone lane, diagnosis first','SLIT-CONE':'cone lane, diagnosis first','HOLLOW-CONE':'cone lane, diagnosis first','TORUS-MERIDIAN':'torus-meridian lane, diagnosis first','TORUS-CUT-SMALL':'torus-meridian lane, diagnosis first','JUNCTION-A':'PR 9967; what is left: embedgate/edge-on-its-surfaces (2), cost lane (1)','V-THROUGH':'PR 10025, in the gate since; the rest waits for the ties unit','NODE':'lens-node lane (second order, 4: PR 10175 reads the two crosses embedded on its branch, not confirmed on the gate; an_edge_near_a_node then stops at a cap 0.3 eps off the node); cost lane (decision budget, 3)'})
SAY['CUBIC-NET']='two planes that share a straight edge stored as a cubic net'; m.ROW['CUBIC-NET']=('',None); SAY['PLANE-WALL-INTERVAL']='a plane through a node and its own wall, across the edge they share, at Interval alone'; m.ROW['PLANE-WALL-INTERVAL']=('embedcorner/a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval',None); SAY['CONE-SEAM-1E-12']='a cone and the plane that cuts it, across their ellipse, at the vertex where it meets the cone\'s seam, at 1e-12 alone'; m.ROW['CONE-SEAM-1E-12']=('',None); SAY['NOT-THE-QUESTION']='red on the gate with no embedding question asked'; m.ROW['NOT-THE-QUESTION']=('',None); SAY['NO-RUN-FROM-RIM']='the same as BALL-WALL, a cone and a ball: a face bounded by one closed fitted section has no run from it, so its pair\'s extent is zero'; m.ROW['NO-RUN-FROM-RIM']=('','embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run'); m.ROW['BALL-WALL']=('',m.ROW['NO-RUN-FROM-RIM'][1]); SAY['PRISM-1E-6']='a planar union just past a trim edge runs out of cell pairs at 1e-6 alone'; m.ROW['PRISM-1E-6']=('',None)
LANE['BALL-WALL']='cost lane (decision budget, 3); diagnosis lane with SPLINE-CUSP (departure, 1)'; LANE['SPLINE-CUSP']='diagnosis lane, started 2026-12-23'
LANE['REFLEX-CURVES']='reflex-corner lane, started 2026-12-23'; LANE['KISS-VOID']='rightly refused: the op builds two seams where one edge is owed (TANG)'
LANE.update({'TIE-edgeface-tied':'ties lane, being built','TIE-edgeface-end':'ties lane, being built','TIE-vertex-face':'ties lane, being built','TIE-unread-sides':'pinch-sides lane','TIE-in-band':'pinch-sides lane','TIE-offplanes':'line-and-arc lane','TIE-facepoint':'line-and-arc lane','STRIP2':'plane-vertex lane','V-NEAR':'plane-vertex lane (PR 10100, depth floor)','V-ARC-CORNER':'plane-vertex lane (PR 10100, depth floor)','UNRECORDED':'meetings-no-record-states lane','UNREAD-REFUSAL':'meetings-no-record-states lane','JUNCTION':'diagnosis lane with SPLINE-CUSP'})
LANE.update({'VT 11':'two-walls-at-a-vertex lane','VT 12':'two-walls-at-a-vertex lane','VT 4+7':'two-walls-at-a-vertex lane','VT 13':'corner-ball and pinched-wall lane','PINCHED-WALL':'corner-ball and pinched-wall lane','PIERCE-WIDE':'none: a tie, EdgeFaceAcrossRim'})
for k,w,l in (('SLOW-EXACT','no refusal seen: an exact or interval replay that ends in no 15 minutes on the gate and does on main','none'),('PINCHED-FACE','a cylinder face with two vertices on one point: a cell holding both corners is stuck, beside an edge it shares with a plane; the test is red on main too, by the mesher','pinched-walls lane, diagnosis first'),('SPLINE-WALL-CORNER','a spline wall\'s cell at its corner is unread down to the floor, against a plane; both tests are red on main too, for main\'s own reason; four more in pair-readings.tsv','spline lane, to try')):
    SAY[k]=w; LANE[k]=l; m.ROW[k]=('',None)
for k,w,l in (('FLAT-VEE300','near-tangent flat faces, vee300 nt e0 a0: at d 1e-8 plane 13v1/20v3 across line 13v1 and plane 6v1/7v11 across line 4v1, Departure; at d -1e-8 plane 12v1/15v3 and plane 2v1/15v1, pair budget','none'),('SECOND-ORDER-EDGE','two cylinders across an edge, at second order: not traced','none'),('POKED-CROWN','no verdict in 900 s: poked crowns, not traced','none'),('SEAM-TWO-CELLS','one place on a closed wall\'s seam met as two cells','gate lane; a fix under way on main'),('FAMILY-BUDGET','a question over a box of parameters spends its budget','none'),('STALE-PIN','a pin on a refusal the body no longer owes','PR 10363'),('GRAZE-PLANE','a plane sliver','none'),('SPLINE-WALL-CORNER','a spline wall\'s cell at its corner is unread down to the floor, against a plane; the two cube tests are red on main too, for main\'s own reason; more in pair-readings.tsv','spline lane, to try'),('NEAR-COAXIAL','two near-coaxial cylinders','PR 10410'),('ROD-BY-CONE','a rod or a cone tangent to a cone\'s side: union and intersection stop at a vertex shared alone; the difference is SELF-TOUCH-SLOPE','cost lane'),('TANGENT-RIMS','two curved rims tangent at a vertex shared alone','PR 10363'),('THIN-PLATE','a plate a hair off a lofted wall: a plane and a spline wall spend the budget','none')):
    SAY[k]=w; LANE[k]=l; m.ROW[k]=('',None)
C=collections.defaultdict(list)
for r in R:
    if r[0] not in 'bt' and r[1] not in('PINCHED-FACE','SPLINE-WALL-CORNER'): continue
    s=sig(r[3]); c=s or r[1]
    if s is None and r[1]=='PINNED': c='PINNED'
    if r[1]=='SINGLE' and 'a_boss_poking' in r[3]: c='V-NEAR'
    if 'a_box_along_an_inflection' in r[3]: c='V-TANGENT'
    if r[1]=='HOLE-RIM' and not s: c='JUNCTION'
    if 'the_notched_half_donut_is_embedded_at_f64' in r[3]: c='SINGLE'
    c=next((k for k,v in SHAPE.items() if any(x in r[3] for x in v)),c)
    if r[1] in('SLOW-EXACT','PINCHED-FACE','SPLINE-WALL-CORNER','FAMILY-BUDGET','STALE-PIN','SECOND-ORDER-EDGE','POKED-CROWN','SEAM-TWO-CELLS','ROD-BY-CONE','TANGENT-RIMS','THIN-PLATE','GRAZE-PLANE','NOT-THE-QUESTION'): c=r[1]
    if c=='JUNCTION' and (D.get(r[3]) or [[0,0,'']])[0][2].endswith('/Vertex'): c='CAP-CORNER'
    C[c].append((r,'exit' if D.get(r[3]) else 'kinds or subject'))
import json as _j; _j.dump({r[3]:[c,r[0],r[8]] for c,v in C.items() for r,_ in v},open('/tmp/claude-0/s/804891962778/scratchpad/cause-of.json','w'))
def xsig(e): # (kinds, arm, exit) without counts
    return e[1]+' '+e[2]+' '+re.sub(r'x\d+','',e[3])[:110]
def second(t):
    v=D.get(t) or []
    f=lambda e:(tuple(sorted(e[1].split()[:2])),tuple(e[1].split()[2:]),e[2],tuple(sorted(re.findall(r'@(\d+)',e[3]))[-1:]))
    return next((xsig(e) for e in v[1:] if f(e)!=f(v[0])),'')
nov=lambda r:r[0]=='t'
if __name__=='__main__':
    o=open('/home/user/cad/probes/landing-census/causes.tsv','w')
    o.write('cause\ttests\told gate: refused\told gate: no verdict\tmerged gate 85793e605a: rerun so far\trefused\tpass\tno verdict\ttraced to an exit\twhat the kernel cannot read\towning row\tin flight\ttests seen refusing a second way\ttheir second refusals\n')
    for c,v in sorted(C.items(),key=lambda z:-len(z[1])):
        if c.startswith('VT '): SAY[c],vr=vt(c); m.ROW[c]=('',None); LANE.setdefault(c,'embedgate/tangent-at-a-vertex lane')
        a=[S.get(r[3]) for r,_ in v]; n=sum(nov(r) for r,_ in v)
        L=[c,len(v),len(v)-n,n,sum(x is not None for x in a),a.count('FAIL'),a.count('PASS'),a.count('TIMEOUT'),sum(b=='exit' for _,b in v),SAY.get(c,'?'),(vr if c.startswith('VT ') else st(m.ROW[c][1])),LANE.get(c,'none')]
        z=[(r[3].split('::')[-1],second(r[3])) for r,_ in v]; z=[x for x in z if x[1]]; L+=[len(z),'; '.join(f'{a}: {b}' for a,b in z)]
        o.write('\t'.join(map(str,L))+'\n'); print(*L[:9],'|',L[10][:90],'|',L[11],'| second',L[12])
    o.close(); print(len(C),sum(map(len,C.values())))

# a second finding, met behind another refusal: no test has it as its first cause
with open('/home/user/cad/probes/landing-census/causes.tsv','a') as o:
    o.write('\t'.join(['SELF-TOUCH-SLOPE','0','0','0','0','0','0','0','0',"tier 3 prime calls a valid body's touch at a tangency a crossing, since a fitted edge's end slope is off its true direction; main's does too, the gate asks it earlier",'a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing (P0), PR 10472','meetings lane','2','a_rod_near_the_generator_builds_in_every_order: cone less rod; a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order: cone less rod'])+'\n')

# the tests that pass over a refused body, by cause, in a last column: tests, refusals inside, valid / not / unknown
import csv as _csv
P='/home/user/cad/probes/landing-census/'; Q=collections.OrderedDict()
for x in _csv.DictReader(open(P+'passes-over-a-refusal.tsv'),delimiter='\t',quoting=_csv.QUOTE_NONE): Q.setdefault(x['cause'],[]).append(x)
def cell(v):
    k=collections.Counter(x['valid'].split(' ')[0].rstrip(':') for x in v)
    return f"{len(v)} tests, {sum(int(x['refusals inside']) for x in v)} refusals; valid {k['valid']}, not {k['not']}, unknown {k['unknown']}"
T=[l.rstrip('\n').split('\t') for l in open(P+'causes.tsv')]; n=len(T[0]); out=[T[0]+['passes-over-a-refusal']]
for r in T[1:]: out.append((r+['']*n)[:n]+[cell(Q.pop(r[0])) if r[0] in Q else ''])
for k,v in Q.items(): out.append([k]+['0']*8+[SAY.get(k,'met in passing tests alone'),'none',LANE.get(k,'none'),'0','']+[cell(v)])
open(P+'causes.tsv','w').write(''.join('\t'.join(r)+'\n' for r in out))
