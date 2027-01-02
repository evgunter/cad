import subprocess,os
R='/home/user/lever-rev-b'; P=R+'/crates/profile/src/path/'
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/lever-rev-b-target')
M=[('main pen','pose.rs',"    pub(super) fn moved_by(self, by: Vec2<T>) -> Self {\n","    pub(super) fn moved_by(self, by: Vec2<T>) -> Self {\n        let this = Self::from(self.point());\n        return Self { moved: [Some(by.x), Some(by.y)], ..this };\n        #[allow(unreachable_code)]\n"),
('gap from stored','pose.rs',"        let from_written = at -","        if true { let p = self.point(); return at - axis.of([p.x, p.y]); }\n        let from_written = at -"),
('arc from stored pen','family.rs',"at.moved_by(leg.span)","Place::from(at.point()).moved_by(leg.span)"),
('until: other coordinate from stored pen','../path.rs',"at.moved_by(stride.displacement()).written_at(axis, to)","Place::from(at.point()).moved_by(stride.displacement()).written_at(axis, to)"),
('line from stored pen','../path.rs',"let end = at.moved_by(stride.displacement());","let end = Place::from(at.point()).moved_by(stride.displacement());"),
('chord arm wrong','verbs.rs',"        end_dir,\n        chord,","        end_dir,\n        chord: chord + chord,"),
('side dropped','verbs.rs',"super::turned(dp.dir, signed / two)","super::turned(dp.dir, angle / two)")]
for name,f,a,b in M:
    f=P+f; s=open(f).read(); assert s.count(a)==1,(name,s.count(a))
    t=s.replace(a,b)
    if 'family' in f: t=t.replace("super::pose::Place","super::pose::Place"); t=t.replace("Place::from(at","super::pose::Place::from(at")
    open(f,'w').write(t)
    try:
        b_=subprocess.run(['cargo','test','-p','profile','--test','all','--no-fail-fast'],cwd=R,env=env,capture_output=True,text=True)
        o=b_.stdout; red=[l.split()[1] for l in o.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
        if 'test result' not in o: print(name,'BUILD',b_.stderr[-1500:],flush=True)
        else: print(name,len(red),red[:8],flush=True)
    finally: open(f,'w').write(s)
