import subprocess,re,os
R='/home/user/mut/'; S='crates/profile/src/seg.rs'; V='crates/profile/src/validate.rs'; G='crates/geom-core/src/arc/ellipse.rs'
M=[
('semi_v never checked',S,'    positive(ellipse.semi_v)?;\n',''),
('no landing: difference zero',S,'            ellipse.landing(a).distance(b),','            ellipse.landing(a).distance(b) * T::zero(),'),
('start off carrier ignored',S,'            ellipse.off_carrier(a),','            ellipse.off_carrier(a) * T::zero(),'),
('off_carrier scaled by semi_u',G,'v.radius_gap(T::one()) * v.norm() / steepness','{ let _ = steepness; v.radius_gap(T::one()) * self.semi_u }'),
('straddle rate: greatest only',S,'Bounded::new(least, SupSpeed::new(ellipse.semi_max()))','Bounded::new(InfSpeed::new(ellipse.semi_max()), SupSpeed::new(ellipse.semi_max()))'),
('resolution scale ignores semi axes',S,'let scale = (ellipse.semi_max())\n        .max(reach(ellipse.centre))','let scale = (reach(ellipse.centre))'),
('deviation without the carrier (perp)',S,'let deviation = (ellipse.on_phase(apex) - ellipse.centre).norm()','let deviation = ellipse.semi_min()'),
('lever: chord bound dropped',S,'                    arc_lever(reach, self.len)\n','                    reach\n'),
('full-turn lever is semi_max',S,'                if g.full_turn {\n                    reach','                if g.full_turn {\n                    g.ellipse.semi_max()'),
('heading_basis = semi_max',S,'reach.dot(reach) / g.ellipse.semi_max()','{ let _ = reach; g.ellipse.semi_max() }'),
('phases both the start',S,'phases: [mint_phase(g.ellipse, s.a)?, mint_phase(g.ellipse, s.b)?]','phases: [mint_phase(g.ellipse, s.a)?, mint_phase(g.ellipse, s.a)?]'),
('area sign of ellipse dropped',V,'twice_area = twice_area + e.semi_u * e.semi_v * e.sweep.less_sin();','twice_area = twice_area - e.semi_u * e.semi_v * e.sweep.less_sin();'),
('pair refusal reads no contacts',S,'            return Err(PairRefusal::EllipseUnbuilt);','            return Ok(PairOutcome::Contacts(Vec::new()));'),
('containment names loops swapped',V,'                    return Err(ProfileError::EllipseContainmentUnbuilt {\n                        loop_index,\n                        against_loop,','                    return Err(ProfileError::EllipseContainmentUnbuilt {\n                        loop_index: against_loop,\n                        against_loop: loop_index,'),
('near circle escalates never: zero is ok',S,'        Sign::Zero => Err(SegIssue::EllipseNearCircle {\n            margin: apart.margin,\n        }),','        Sign::Zero => Ok(()),'),
('structure shape: ellipse recorded Ccw',V,'SegmentShape::Ellipse { turn: g.turn }','SegmentShape::Ellipse { turn: ArcSweep::Ccw }'),
('resolution verdict: always inconsistent',S,'            Sign::Positive => SegIssue::InconsistentEllipse { check },\n            Sign::Zero | Sign::Negative => SegIssue::EllipseBelowSceneResolution {','            _ if true => SegIssue::InconsistentEllipse { check },\n            _ => SegIssue::EllipseBelowSceneResolution {'),
('full turn metered at semi_max',S,'full_turn_sense(ellipse.sweep, ellipse.semi_min(), band)','full_turn_sense(ellipse.sweep, ellipse.semi_max(), band)'),
('chord sweep-range check skipped',S,'                    ellipse_sweep_range(ellipse, Range::Chord, band)\n','                    Ok(())\n'),
('value_channel mint wrong end',V,'let Ok(at_end) = seg::mint_phase(ellipse, end);','let Ok(at_end) = seg::mint_phase(ellipse, ellipse.antipode(end));'),
]
out=open('/tmp/claude-0/s/673302274886/scratchpad/mut.log','w')
def run():
    fails=[];ok=True
    p=subprocess.run('cargo test -p geom-core --lib arc 2>&1; cargo test -p profile --lib --test all 2>&1' if False else 'cargo test --no-fail-fast -p profile --lib --test all -- ellipse 2>&1; cargo test -p geom-core --lib arc::ellipse 2>&1',shell=True,cwd=R,capture_output=True,text=True).stdout
    return re.findall(r'^test (\S+) \.\.\. FAILED',p,re.M), re.findall(r'^error.*',p,re.M)[:2], re.findall(r'test result: .*?;',p)
print('base',run(),file=out,flush=True)
for n,f,a,b in M:
    s=open(R+f).read()
    if s.count(a)!=1: print('SKIP',n,s.count(a),file=out,flush=True); continue
    open(R+f,'w').write(s.replace(a,b))
    r=run(); open(R+f,'w').write(s)
    print(('RED  ' if r[0] else 'GREEN')+' | '+n+' | '+', '.join(x.split('::')[-1] for x in r[0][:4])+f' ({len(r[0])}) {[e for e in r[1] if "test failed" not in e and "target" not in e]}',file=out,flush=True)
print('done',file=out,flush=True)
