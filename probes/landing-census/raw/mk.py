import json,re,collections,sys
import final2 as f, map as m, table as T
RUN={'p_a':'51164641930','p_b':'51164647401','p_c':'(probe-c)','p_d':'51164656613','p_g2':'51186290472','p_g3':'51201664287','p_c2':'51201660450','p_b2':'51201656878','p_d2':'51204042215','p_fk':'51201667754','p_e':'51164661009','local':'local'}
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
for r in rows:
    if r[0]=='b' and r[1]=='': r[1]='SINGLE'
    if 'a_bridged_rods_unrecorded' in r[3]: r[7]='Line Circle'
    if r[0]!='b': r[1]=''
    if 'a_thin_lemons_lune_and_half' in r[3]:
        r[1]='LEMON'; r[8]='on the merged gate red at the default eps too, Budget/WitnessCells(4096), from PR 9669: embedgate/a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts (P1), accepted into the merge as red'
for l in ('a_cut_through_a_conventional_vertex_reads_its_edge::a_cut_through_the_circles_vertex_names_as_one_a_hair_beside_it','a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair','a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_whose_spine_has_rounding_width_builds_at_every_scalar_at_the_nominal','e6_split_reads_interval::moving_a_variable_moves_no_key_outside_its_readers'):
    rows.append(['d','','slow set','editor-core::all '+l,'default','51186290472, 51201667754','runner lost at about 630 s','','killed with three others when the runner died; settled by running it alone'])
if __name__=='__main__':
    print(collections.Counter((r[2],r[0]) for r in rows),len(rows))
    C=collections.Counter(r[1] for r in rows if r[0]=='b')
    for c,n in C.most_common(): print(n,c,m.ROW.get(c,('?',None))[0][:70],'|',m.ROW.get(c,('?',None))[1])
    print([r[3].split('::')[-1] for r in rows if r[1]=='SINGLE' or r[1] not in m.ROW and r[0]=='b'])
    print('d:',[r[3].split('::')[-1] for r in rows if r[0]=='d'])
    with open('/home/user/cad/probes/landing-census/reds.tsv','w') as o:
        o.write('class\tcause\tset\ttest\tred legs\trun\trefusal\tface (and shared edge) kinds\twhy\n')
        for r in sorted(rows): o.write('\t'.join(map(str,r))+'\n')
    json.dump(rows,open('rows.json','w'))
