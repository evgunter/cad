import subprocess,os,sys,glob,concurrent.futures as cf,time
S='/tmp/claude-0/s/153297662575/scratchpad/'; D='/home/user/budget-target/debug/deps/'
tag=sys.argv[1]; extra=dict(a.split('=',1) for a in sys.argv[2].split(',') if a); cap=int(sys.argv[3]); names=sys.argv[4:]
PROBE=os.environ.get('PROBE')
T={
'knots':('mesh','all','quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale'),
'sphere':('mesh','all','reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes'),
'wavy':('editor-core','lib','names::emit_topo::wavy_loft::a_union_across_a_nurbs_edge_names_its_crossings_and_ties_two_of_one_sense'),
'loft_fine':('mesh','lib','trimmed::collapsed_rows::every_collapsed_side_the_loft_builds_meshes_at_a_fine_chordal'),
'loft_digest':('mesh','lib','trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps'),
'seam':('sweep','all','an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out'),
'cusp':('sweep','all','a_tangent_joint_on_near_concentric_carriers::a_cusp_whose_walls_part_definitely_builds_legal'),
'corner':('sweep','all','a_tangent_joint_on_near_concentric_carriers::a_joint_at_a_crossing_builds_a_corner'),
'rod':('sweep','all','self_intersection_proves_injectivity::a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned'),
'cone':('sweep','all','self_intersection_proves_injectivity::a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_a_hundred_thousandth_is_embedded'),
'dimple':('sweep','all','bool5r1_probes::probe_the_dimple_lune_through_revolve_across_the_slit_window'),
'bore':('sweep','all','the_walk_cuts_where_its_cells_read::a_bore_just_over_a_band_wide_refuses_on_pairs'),
'round':('sweep','all','band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole'),
}
def binof(p,k):
    pre={('mesh','lib'):'mesh-',('sweep','all'):'all-',('mesh','all'):'all-',('editor-core','lib'):'editor_core-',('sweep','budget_probe'):'budget_probe-'}[(p,k)]
    c=[f for f in glob.glob(D+pre+'*') if '.' not in os.path.basename(f) and os.access(f,os.X_OK)]
    for f in sorted(c,key=os.path.getmtime,reverse=True):
        l=subprocess.run([f,'--list'],capture_output=True,text=True,cwd='/home/user/cad/crates/'+p).stdout
        if T_need[(p,k)] in l: return f
if PROBE:
    T={n:(p,'budget_probe' if (p,k)==('sweep','all') else k,t) for n,(p,k,t) in T.items()}
T_need={(p,k):n for p,k,n in T.values()}
B={}
for p,k in {(T[n][0],T[n][1]) for n in names}: B[(p,k)]=binof(p,k)
def one(n):
    p,k,t=T[n]; e=dict(os.environ,RUST_MIN_STACK='8388608',NEXTEST_TEST_NAME=t,NEXTEST_BINARY_ID=p,**extra)
    for v,s in [('CAD_GATE_LOG','gate'),('CAD_PEND_LOG','pend'),('CAD_COUNT_LOG','count'),('CAD_PART_LOG','part'),('CAD_NOSEP_LOG','nosep')]:
        f=f'{S}{tag}-{n}.{s}'; open(f,'w').close(); e[v]=f
    if 'PAIRS' in extra: e['CAD_PAIR_LOG']=f'{S}{tag}-{n}.pairs'
    t0=time.time()
    with open(f'{S}{tag}-{n}.out','w') as o:
        try: r=subprocess.run([B[(p,k)],'--exact',t,'--nocapture'],cwd='/home/user/cad/crates/'+p,env=e,stdout=o,stderr=o,timeout=cap).returncode
        except subprocess.TimeoutExpired: r='cap'
    print(n,r,f'{time.time()-t0:.1f}s',flush=True)
with cf.ThreadPoolExecutor(int(os.environ.get('J','4'))) as x: list(x.map(one,names))
