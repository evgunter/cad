import subprocess,sys,os
T='/home/user/cad/crates/topo/src/boolean/stretch_reading.rs'
G='/home/user/cad/crates/geom-brep/src/curve_face/stretch.rs'
muts={
 'M0_baseline':[],
 'M1_no_end_piece':[(T,"            ends: [end(SpanEnd::Start), end(SpanEnd::Stop)],","            ends: { let _ = &end; [None, None] },")],
 'M2_within_is_reach':[(T,"            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),","            within: stretched.iter().map(|(_, s)| ascending(s.reach)).collect(),"),
                       (T,"                    (s.within.1, s.reach.1)","                    (s.reach.1, s.reach.1)"),(T,"                    (s.within.0, s.reach.0)","                    (s.reach.0, s.reach.0)")],
 'M3a_meeting_class_is_free':[(T,"            .chain(self.within.iter().map(|&r| (r, Class::Meeting)))","            .chain(self.within.iter().map(|&r| (r, Class::Free)))")],
 'M4_any_carrier_distance':[(T,"        if on && in_reach {","        if in_reach || on {")],
 'M5_no_second_meeting_hold':[(T,"            piece.filter(|_| !second).map(ascending)","            let _ = second;\n            piece.map(ascending)")],
 'M5b_other_end_not_second':[(T,"                !matches!(m.on_span, Hit::End(e) if e == which)\n","                matches!(m.on_span, Hit::On { .. })\n")],
 'M7_no_K_check':[(T,"        if band.zero() > 0.25 * band.escalate() {","        if false && band.zero() > 0.25 * band.escalate() {")],
 'M8_no_undecided_hold':[(T,"        if let Some(u) = located.undecided_over(window, speed, band) {","        if let Some(u) = located.undecided_over(window, speed, band).filter(|_| false) {")],
 'M9_no_end_probe':[(G,"    if off_at(T::one()) {","    if false && off_at(T::one()) {")],
 'M10_in_reach_dropped':[(T,"        if on && in_reach {","        if on || (on && in_reach) {")],
}
env=dict(os.environ,CARGO_TARGET_DIR=os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/target'))
out=open(os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/mut2.log'),'a')
orig={p:open(p).read() for p in (T,G)}
for name in sys.argv[1:]:
    s=dict(orig); ok=True
    for p,a,b in muts[name]:
        if a not in s[p]: ok=False; out.write(f'{name}: PATTERN MISSING {a!r}\n')
        s[p]=s[p].replace(a,b)
    if not ok: out.flush(); continue
    for p in s: open(p,'w').write(s[p])
    r=subprocess.run(['cargo','nextest','run','-p','topo','-p','geom-brep','--lib','--no-fail-fast','-E','(package(topo) & test(/carrier_touch|face_reading|end_rule_rows|stretch|coplanar_conic_rows|pierce_tangent/) - test(/review_/)) | (package(geom-brep) & test(/curve_face::stretch/))'],env=env,cwd='/home/user/cad',capture_output=True,text=True)
    lines=[l.strip() for l in (r.stdout+r.stderr).splitlines() if l.strip().startswith(('FAIL','Summary','error','TIMEOUT','SIGABRT'))]
    out.write(f'=== {name} rc={r.returncode}\n'+'\n'.join(sorted(set(lines)))+'\n'); out.flush()
for p in orig: open(p,'w').write(orig[p])
out.write('DONE\n'); out.close()
