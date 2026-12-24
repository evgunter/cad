# trialtab.py: the refused tests of b000da9d4a on the trial merge
import json,csv,re,collections,sys,os,io,contextlib
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S)
from cls import why
P='/home/user/cad/probes/landing-census/'
rd=lambda f:list(csv.DictReader((l for l in open(P+f) if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE))
with contextlib.redirect_stdout(io.StringIO()): import causes_tab as c
cz={r[3]:k for k,v in c.C.items() for r,_ in v}; lane={x['cause']:x['in flight'] for x in rd('causes.tsv')}
N={json.loads(l)[0]:json.loads(l) for l in open(S+'rrt.jsonl')}; O={json.loads(l)[0]:json.loads(l) for l in open(S+'rr.jsonl')}
T=[t for t in open(S+'trial.txt').read().split('\n') if t]; pv=set(json.load(open(S+'planevertex.json')))
asks=collections.defaultdict(lambda:[0,0]); asked=set()
if os.path.exists(S+'rrt.jsonl.asks.tsv'):
    for l in open(S+'rrt.jsonl.asks.tsv',errors='replace'):
        p=l.rstrip('\n').split('\t')
        asked.add(p[0])
        if len(p)>=17 and p[10]=='false': asks[p[0]][0]+=1; asks[p[0]][1]+=float(p[9])
def site(m):
    m=re.sub(r'\s+',' ',m); a=re.search(r'a: FaceKey\((\w+)\), b: FaceKey\((\w+)\)',m); s=re.search(r'shared: (\w+)\(\w+\((\w+)\)\)',m) or re.search(r'shared: (Edge|Vertex)\(\w+Key\((\w+)\)',m)
    return (f'{a[1]}/{a[2]}' if a else ''),(f'{s[1]} {s[2]}' if s else '')
rows=[]
for t in T:
    if t not in N: continue
    _,st,q,m=N[t]; pair,cell=site(m) if st=='FAIL' else ('',''); w=why(m) if st=='FAIL' else ''; o=O.get(t); ow=why(o[3]) if o and o[1]=='FAIL' else ''; op,oc=site(o[3]) if o and o[1]=='FAIL' else ('','')
    state={'PASS':'passes'}.get(st) or ('still refused' if st=='FAIL' else 'no verdict: '+st)
    if st=='PASS' and asks[t.split(' ',1)[1]][0]: state=f"passes, {asks[t.split(' ',1)[1]][0]} bodies refused in it"
    if st=='FAIL' and re.search(r'got Embedded',m): state='red on a pin: reads Embedded now'
    if state=='still refused' and cz.get(t)=='KISS-VOID': state='still refused, rightly'
    if '::the_sweep_subset_ships_no_bad_body' in t and st=='FAIL': w='SelfContactUnread/EdgeFaceAcrossRim'
    moved='' if st!='FAIL' else 'same stop' if (w,pair,cell)==(ow,op,oc) else 'another stop'
    v=(w or '').endswith('at Vertex'); wait='waits for 10100' if st=='FAIL' and v and t in pv else 'vertex alone, kinds not read' if st=='FAIL' and v else ''
    rows.append((t,cz.get(t,'?'),state,pair,cell,w or ('not printed' if st=='FAIL' else ''),moved,wait,q))
ALREADY=('a_horn_reached_at_its_cusp','a_sheet_faces_boundary_encodes','a_thin_lemons_lune_and_half','the_wide_apples_and','a_seam_split_at_a_grazing_tilt','the_outer_lane_prefers','along_the_miss_the_vertex','the_plate_joins_an_edge_lying')
BY={'JUNCTION-A':'PR 9967','ARC-RETURN':'PR 10028','JUNCTION-B':'PR 10091','LUNES':'PR 10055'}
BUDGET=('collapsed_rows::','the_seam_split_census_reads','a_tangent_joint_on_near_concentric_carriers::','a_narrow_sector_of_a_thin_rod','a_cone_cut_a_millionth_past','probe_the_dimple_lune_through','a_bore_just_over_a_band_wide','rounded_outlines_at_their_limits','a_loops_edges_read_simple_knots','a_sphere_face_bounded_by_a_spline_section','a_union_across_a_nurbs_edge_names')
EDGE=('section_end_poses::a_section_end_','band_apart_partners_on_a_steep_ellipse','a_ball_across_a_lofted_wall','a_slab_round_the_prism_closes','a_trimmed_ball_crossing_the_cut_face','a_rod_down_the_tubes_inner_side','a_partner_tipped_off_the_face_builds','every_corpus_document_reads_alike','a_pierce_reads_a_dipping_edge','a_vertex_pair_reads_a_dipping_chord','a_boss_traced_on_a_hole_drilled','every_cut_clear_of_a_partial_turn','seams_lying_on_the_walls_read','a_box_along_an_inflection_ruling','a_finished_revolved_body_moved_rigidly','plates_at_the_exact_support')
CARRY=('sheets_part_on_slanted_rims::',)
SE={'a_finished_revolved_body_moved_rigidly':'PR 10102: passes with its formula standing in','plates_at_the_exact_support':'PR 10102: passes with its formula standing in','a_trimmed_ball_crossing_the_cut_face':'freed with embedgate/edge-on-its-surfaces','a_ball_across_a_lofted_wall':'freed with embedgate/edge-on-its-surfaces','a_rod_down_the_tubes_inner_side':'passes with embedgate/edge-on-its-surfaces and PRs 10151 and 10165','every_corpus_document_reads_alike':'passes with PRs 10151 and 10165','a_pierce_reads_a_dipping_edge':'a fix approved','a_vertex_pair_reads_a_dipping_chord':'a fix approved','a_partner_tipped_off_the_face_builds':'a fix approved','section_end_poses::a_section_end_':'a fix proposed'}
def holder(r):
    t=r[0]; k=r[1]
    for a,b in SE.items():
        if a in t: return 'shared-edge lane; '+b
    if '::unions_through_ring_vertices' in t: return 'shared-edge lane'
    if '::a_near_tangent_two_run_pierce' in t: return 'budget lane'
    if '::a_curved_notch_at_a_corner_pinch' in t: return 'corner-ball and pinched-wall lane'
    if '::a_wall_the_ruling_pierces_twice' in t: return 'meetings-no-record-states lane'
    if any(a in t for a in BUDGET): return 'budget lane'
    if any(a in t for a in EDGE): return 'shared-edge lane'
    if any(a in t for a in CARRY) or k=='VT 7+8+9+10': return 'carry lane'
    if k=='VT 1+14': return '1: embedgate/pinned-two-face-pair; 14: carry lane, after its cause 6'
    if 'a_round_tilted_to_bend' in t: return 'carry lane, after its cause 6'
    h=lane.get(k) or 'none'
    return h
M2=json.load(open(S+'t2marks.json'))
def freed(r):
    if not r[2].startswith('passes'): return ''
    if '::a_kill_across_a_closed_meridian' in r[0]: return 'PR 10076 most likely, else 10028: still refused with 9967, 10055 and 10091 in (81b220626a)'
    if any('::'+a in r[0] for a in ALREADY): return 'merge-main-2 alone'
    return BY[r[1]]+', by its subject' if r[1] in BY else 'not attributed'
if __name__=='__main__':
    print(len(rows),'of',len(T),collections.Counter(re.sub(r'\d+ bodies','n bodies',r[2]) for r in rows))
    K=collections.defaultdict(collections.Counter)
    for r in rows: K[r[1]][r[2].split(',')[0].split(':')[0]]+=1; K[r[1]]['w']+=0
    print('cause | refused | passes | no verdict | holder')
    for k,v in sorted(K.items(),key=lambda x:-x[1]['still refused']): print(f"{k} | {v['still refused']} | {v['passes']} | {v['no verdict']} | {lane.get(k,'')}")
    with open(P+'trial.tsv','w') as o:
        o.write('test\tcause\theld by\ton the trial merge, default eps\tpair\tshared cell\tstop\tagainst b000da9d4a\twith PR 10100 on the gate (04b48b49c0)\tCPU s\tfreed by\n'); [o.write('\t'.join(map(str,(*r[:2],holder(r),*r[2:7],M2.get(r[0].split(' ',1)[1],''),r[8],freed(r))))+'\n') for r in rows]
