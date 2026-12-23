import subprocess,sys,os,re
S='/tmp/claude-0/s/082970563444/scratchpad'
F=S+'/head/crates/geom-brep/src/curve_pair/on_surface.rs'
P=open(S+'/probes/on_surface.pristine.rs').read()
M={
 'A1_reach_is_stand_without_angle':[('reach: leg.radius() * off / rate,','reach: off + rate * T::zero(),')],
 'A2_reach_dropped':[('stand = Some(self.stand(curve, band)?);','let _ = self.stand(curve, band)?;')],
 'A3_ellipse_whole_section':[('        let Some((centre, normal, radius, _)) = self.round() else {\n            return Section::Whole;','        if matches!(self.carrier, Curve3::Ellipse(_)) {\n            return Section::Whole;\n        }\n        let Some((centre, normal, radius, _)) = self.round() else {\n            return Section::Whole;')],
 'A5_extreme_decision_dropped':[('decide_positive(LEG_CLEAR, Margin::of(past), band).map_err(MeetRefusal::Grazes)?;','let _ = (LEG_CLEAR, band);')],
 'A6_ends_not_cleared':[('match self.place(point, from_edge, band)?','match self.place(point, None, band)?')],
 'A7_mirror_without_reach':[('decide_reaching_signed(row, nearer, reach.map(|r| r + r), band)','decide_reaching_signed(row, nearer, reach.and(None), band)')],
 'M1_stand_halved':[('        let height = geom::Conic::height_along(&leg, plane.origin(), plane.axis());','        let off = off * T::from_f64(0.5);\n        let height = geom::Conic::height_along(&leg, plane.origin(), plane.axis());')],
 'M3_depth_not_lessened':[('let rate = (past * (hi - lo - past)).max(T::zero()).sqrt();','let deep = past + off;\n        let rate = (deep * (hi - lo - deep)).max(T::zero()).sqrt();')],
 'M6_turn_without_pi':[('T::pi() * reach / arm.get()','reach / arm.get()')],
}
env=dict(os.environ,CARGO_TARGET_DIR=S+'/target',CARGO_BUILD_JOBS='3')
out=open(S+'/probes/mutants.txt','a')
for name in sys.argv[1:] or M:
    s=P
    for a,b in M[name]:
        assert s.count(a)==1,(name,a,s.count(a))
        s=s.replace(a,b)
    open(F,'w').write(s)
    r1=subprocess.run(['cargo','nextest','run','-p','geom-brep','--no-fail-fast','-E','test(stand_rows)'],cwd=S+'/head',env=env,capture_output=True,text=True)
    r2=subprocess.run(['cargo','nextest','run','-p','topo','--no-capture','--no-fail-fast','-j1','-E','test(leg_over_edge_rows) | test(review_probe::probe_spiric_patch_at_the_trims_band) | test(review_probe::probe_villarceau_strip_at_the_trims_band)'],cwd=S+'/head',env=env,capture_output=True,text=True)
    txt=r1.stdout+r1.stderr+r2.stdout+r2.stderr
    open(S+'/probes/mut_'+name+'.log','w').write(txt)
    res=sorted(set(re.findall(r'^\s+(PASS|FAIL) \[[^\]]*\]\s+(?:\(\d+/\d+\) )?(\S+ \S+)',txt,re.M)))
    wrong=len(re.findall(r'^WRONG',txt,re.M))
    totals=re.findall(r'TOTAL.*',txt)
    err='COMPILE ERROR' if 'error[' in txt or 'could not compile' in txt else ''
    out.write(f'## {name} {err}\n')
    for st,t in res: out.write(f'   {st} {t}\n')
    out.write(f'   my sweeps: WRONG lines {wrong}; {totals}\n'); out.flush()
open(F,'w').write(P)
