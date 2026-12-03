import subprocess,sys,os
T='/home/user/cad/crates/topo/src/boolean/stretch_reading.rs'
F='/home/user/cad/crates/topo/src/boolean/face_reading.rs'
muts={
 'P_probes':None,
 'M0_baseline':[],
 'M3a_meeting_class_is_free':[(T,"            .chain(self.within.iter().map(|&r| (r, Class::Meeting)))","            .chain(self.within.iter().map(|&r| (r, Class::Free)))")],
 'M3b_within_halved':[(T,"            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),","            within: stretched.iter().map(|(_, s)| { let (a, b) = ascending(s.within); let m = (a + b) * T::from_f64(0.5); ((a + m) * T::from_f64(0.5), (m + b) * T::from_f64(0.5)) }).collect(),")],
 'M5_no_second_meeting_hold':[(T,"            piece.filter(|_| !second).map(ascending)","            let _ = second;\n            piece.map(ascending)")],
 'M5b_reach_end_exclusive':[(T,"        not_after(at, t) || before(t, reach)","        not_after(at, t) || not_after(t, reach)"),(T,"        not_after(t, at) || before(reach, t)","        not_after(t, at) || not_after(reach, t)")],
 'M10_in_reach_dropped':[(T,"        if on && in_reach {","        if on || (on && in_reach) {")],
 'M11_unproved_is_vertex':[(F,"        At::Past | At::On(Side::End | Side::Out | Side::Clear) => JoinedRead::Vertex,","        At::Past | At::Unproved | At::On(Side::End | Side::Out | Side::Clear) => JoinedRead::Vertex,"),(F,"        At::Unproved | At::On(Side::Unplaced) => refused(RUN_ACROSS_THE_TRIM),","        At::On(Side::Unplaced) => refused(RUN_ACROSS_THE_TRIM),")],
}
env=dict(os.environ,CARGO_TARGET_DIR=os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/target'))
out=open(os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/mut3.log'),'a')
orig={p:open(p).read() for p in (T,F)}
for name in sys.argv[1:]:
    if muts[name] is None:
        r=subprocess.run(['cargo','nextest','run','-p','topo','--lib','--no-capture','-E','test(/carrier_touch_rows::review_/)'],env=env,cwd='/home/user/cad',capture_output=True,text=True)
        lines=[l[:330] for l in (r.stdout+r.stderr).splitlines() if l.startswith(('arc','line','cubic','error')) or 'Summary' in l]
        out.write(f'=== {name} rc={r.returncode}\n'+'\n'.join(lines)+'\n'); out.flush(); continue
    s=dict(orig); ok=True
    for p,a,b in muts[name]:
        if a not in s[p]: ok=False; out.write(f'{name}: PATTERN MISSING {a!r}\n')
        s[p]=s[p].replace(a,b)
    if not ok: out.flush(); continue
    for p in s: open(p,'w').write(s[p])
    r=subprocess.run(['cargo','nextest','run','-p','topo','-p','geom-brep','--lib','--no-fail-fast','-E','(package(topo) & test(/carrier_touch|face_reading|end_rule_rows|stretch|coplanar_conic_rows|pierce_tangent/) - test(/review_/)) | (package(geom-brep) & test(/curve_face::stretch/))'],env=env,cwd='/home/user/cad',capture_output=True,text=True)
    lines=[l.strip()[:200] for l in (r.stdout+r.stderr).splitlines() if l.strip().startswith(('FAIL','Summary','error','TIMEOUT','SIGABRT'))]
    out.write(f'=== {name} rc={r.returncode}\n'+'\n'.join(sorted(set(lines)))+'\n'); out.flush()
for p in orig: open(p,'w').write(orig[p])
out.write('DONE\n'); out.close()
