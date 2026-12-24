import subprocess,re,sys
R='PATH_TO_A_THROWAWAY_CHECKOUT/'; S='crates/profile/src/seg.rs'; V='crates/profile/src/validate.rs'; G='crates/geom-core/src/arc/ellipse.rs'
M=[
('end off carrier unread',S,'ellipse.off_carrier(a).max(ellipse.off_carrier(b)),','ellipse.off_carrier(a),'),
('start off carrier unread',S,'ellipse.off_carrier(a).max(ellipse.off_carrier(b)),','ellipse.off_carrier(b),'),
('landing: there only',S,'            there.max(back),','            { let _ = back; there },'),
('landing: back only',S,'            there.max(back),','            { let _ = there; back },'),
('landing scale without speeds',S,'scale * (at_a.max(at_b) / at_a.min(at_b)),','{ let _ = (at_a, at_b); scale },'),
('scale ignores semi axes',S,'let scale = (ellipse.semi_max())\n        .max(reach(ellipse.centre))','let scale = (reach(ellipse.centre))'),
('facts after the shape',S,'            ellipse_check(ellipse)?;\n            let kind = classify_ellipse(a, ellipse, band)?;\n','            let kind = classify_ellipse(a, ellipse, band)?;\n            if !matches!(kind, SegKind::Line) { ellipse_check(ellipse)?; }\n'),
('full turn facts unread',S,'                check_ellipse(ellipse, a, a, Range::FullTurn, band)?;\n','                check_ellipse_ends(ellipse, a, a, band)?;\n'),
('off_carrier drops what the step leaves',G,'(back + Vec2::new(left.x * self.semi_u, left.y * self.semi_v)).norm()','{ let _ = left; back.norm() }'),
('step not held to half',G,'let half = T::from_f64(0.5);','let half = T::from_f64(1e300);'),
('no step: phase by the level',G,'        self.step(p).1\n','        self.unstretched(p)\n'),
('straddle rate: greatest only',S,'Bounded::new(least, SupSpeed::new(ellipse.semi_max()))','Bounded::new(InfSpeed::new(ellipse.semi_max()), SupSpeed::new(ellipse.semi_max()))'),
('straightness at the lesser semi-axis',S,'let deviation = (ellipse.on_phase(apex) - ellipse.centre).norm()','let _ = apex; let deviation = ellipse.semi_min()'),
('full turn metered at the greater',S,'full_turn_sense(ellipse.sweep, ellipse.semi_min(), band)','full_turn_sense(ellipse.sweep, ellipse.semi_max(), band)'),
('full-turn lever the greater semi-axis',S,'                if g.full_turn {\n                    reach','                if g.full_turn {\n                    g.ellipse.semi_max()'),
('lever chord bound dropped',S,'                    arc_lever(reach, self.len)\n','                    reach\n'),
('heading_basis = semi_max',S,'(speed / e.semi_u) * (speed / e.semi_v) * speed','{ let _ = speed; e.semi_max() }'),
('containment names loops swapped',V,'                    return Err(ProfileError::EllipseContainmentUnbuilt {\n                        loop_index,\n                        against_loop,','                    return Err(ProfileError::EllipseContainmentUnbuilt {\n                        loop_index: against_loop,\n                        against_loop: loop_index,'),
('value_channel mint wrong end',V,'let Ok(at_end) = seg::mint_phase(ellipse, end);','let Ok(at_end) = seg::mint_phase(ellipse, ellipse.antipode(end));'),
('phases both the start (equivalent today)',S,'phases: [mint_phase(g.ellipse, s.a)?, mint_phase(g.ellipse, s.b)?]','phases: [mint_phase(g.ellipse, s.a)?, mint_phase(g.ellipse, s.a)?]'),
('structure ellipse always Ccw (equivalent today)',V,'SegmentShape::Ellipse { turn: g.turn }','SegmentShape::Ellipse { turn: ArcSweep::Ccw }'),
]
def run():
    p=subprocess.run('cargo test --no-fail-fast -p profile --lib --test all -- ellipse followed 2>&1; cargo test -p geom-core --lib arc::ellipse 2>&1',shell=True,cwd=R,capture_output=True,text=True).stdout
    return re.findall(r'^test (\S+) \.\.\. FAILED',p,re.M), [e for e in re.findall(r'^error.*',p,re.M) if 'test failed' not in e and 'target' not in e][:2], re.findall(r'test result: (.*?) passed',p)
print('base',run(),flush=True)
for n,f,a,b in M:
    s=open(R+f).read()
    if s.count(a)!=1: print('SKIP',n,s.count(a),flush=True); continue
    try:
        open(R+f,'w').write(s.replace(a,b)); r=run()
    finally: open(R+f,'w').write(s)
    print(('RED  ' if r[0] else 'BUILD' if r[1] else 'GREEN')+' | '+n+' | '+', '.join(x.split('::')[-1] for x in r[0][:4])+f' ({len(r[0])}) {r[1]}',flush=True)
print('done',flush=True)
