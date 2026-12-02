import subprocess,sys,os
p='/home/user/cad/crates/topo/src/boolean/stretch_reading.rs'
orig=open(p).read()
muts={
 'M0_baseline':[],
 'M1_no_end_piece':[("        if cut.ends_own((a, b)) {","        if false && cut.ends_own((a, b)) {")],
 'M2_within_is_reach':[("            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),","            within: stretched.iter().map(|(_, s)| ascending(s.reach)).collect(),"),
                       ("                    (s.within.1, s.reach.1)","                    (s.reach.1, s.reach.1)"),("                    (s.within.0, s.reach.0)","                    (s.reach.0, s.reach.0)")],
 'M3_no_boundary_clear':[("hi.hi() <= 0.5 * esc && cut.clear((a, b)))","hi.hi() <= 0.5 * esc)")],
 'M4_any_carrier_distance':[("(in_reach && hi.hi() <= 0.5 * esc && cut.clear((a, b)))","(in_reach && cut.clear((a, b)))")],
 'M5_no_second_meeting_hold':[("            piece.filter(|_| !held).map(ascending)","            let _ = held;\n            piece.map(ascending)")],
 'M6_no_meeting_owns':[("        if cut.meeting_owns((a, b)) {","        if false && cut.meeting_owns((a, b)) {")],
 'M7_no_K_check':[("    if zero > 0.25 * esc {","    if false && zero > 0.25 * esc {")],
 'M8_no_undecided_hold':[("    if let Some(u) = located.undecided_over(window, speed, band) {\n        return unread(u.why);\n    }","    let _ = (speed, unread::<()> as fn(_) -> _);")],
}
env=dict(os.environ,CARGO_TARGET_DIR=os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/target'))
out=open(os.path.expanduser('~/.local/share/cad-work/rev8039-a7c2/mut.log'),'a')
for name in sys.argv[1:]:
    s=orig
    ok=True
    for a,b in muts[name]:
        if a not in s: ok=False; out.write(f'{name}: PATTERN MISSING {a!r}\n')
        s=s.replace(a,b)
    if not ok: out.flush(); continue
    open(p,'w').write(s)
    r=subprocess.run(['cargo','nextest','run','-p','topo','--lib','--no-fail-fast','-E','test(/carrier_touch|face_reading|end_rule_rows|stretch|coplanar_conic_rows|pierce_tangent/) - test(/review_/)'],env=env,cwd='/home/user/cad',capture_output=True,text=True)
    lines=[l for l in (r.stdout+r.stderr).splitlines() if l.strip().startswith(('FAIL','Summary','error','TIMEOUT','SIGABRT'))]
    out.write(f'=== {name} rc={r.returncode}\n'+'\n'.join(sorted(set(lines)))+'\n'); out.flush()
open(p,'w').write(orig)
out.write('DONE\n'); out.close()
