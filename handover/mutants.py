import subprocess, sys, os, re, json
os.chdir('/home/user/cad')
W=os.path.expanduser('~/.local/share/cad-work/verdict-read')
INJ='crates/topo/src/injective.rs'; EXT='crates/geom-brep/src/extent.rs'; RF='crates/topo/src/rest_facts.rs'; CL='crates/topo/src/clearance.rs'; VA='crates/topo/src/validate.rs'; WR='crates/topo/src/wedge_reach.rs'
ED='crates/editor-core/src/clearance.rs'
M=[
 ('none',None,None,None),
 ("M1 greater_run: the extent is the farther face's run",INJ,'        Some(of(x)?.min(of(y)?))','        Some(of(x)?.max(of(y)?))'),
 ('M1b const_run: every extent is a metre',INJ,"    runs?.into_iter().reduce(Lever::min)\n}","    runs?.into_iter().reduce(Lever::min).map(|_| Lever::of_consumed_extent(at(1.0)))\n}"),
 ('M2 one_sine: one sine where two are owed',INJ,"parts([ra, rb], &psi, extent, band)","parts([ra], &psi, extent, band)"),
 ('M3 a straddling sine is given a side',INJ,"""        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(Departs::At(s, sine.abs())),
        _ => None,""","""        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(Departs::At(s, sine.abs())),
        _ => Some(Departs::At(Sign::Positive, sine.abs())),"""),
 ('M4 an end is not refused',INJ,"""        .find(|(_, class)| matches!(class, Some(crate::EdgeClass::End(_))))""","""        .find(|(_, class)| matches!(class, Some(crate::EdgeClass::End(_))) && false)"""),
 ('M5 seam_as_crease: the carrier arm runs across a seam',INJ,".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_))));",".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_) | crate::EdgeClass::Seam)));"),
 ('M6 turn_off: the turn is not checked',INJ,"""                if !p.zero.along(*edge) {
                    continue;
                }""","""                if true {
                    continue;
                }"""),
 ('M23 turn_every_cell: the turn is read off a cell not along the edge',INJ,"""                if !p.zero.along(*edge) {
                    continue;
                }""",""""""),
 ('M7 the spanned bound is dropped',INJ,"""                    Some((e.key, spans.map_or(run, |least| run.max(least))))
                })
                .collect(),
            vertex_runs: vertices""","""                    Some((e.key, spans.map_or(run, |_| run)))
                })
                .collect(),
            vertex_runs: vertices"""),
 ('M8 the crossing count is ignored',WR,"""    if !crosses_oddly(edges, &line)? {""","""    if !crosses_oddly(edges, &line)? && false {"""),
 ('M24 an even crossing count spans',WR,"""    if !crosses_oddly(edges, &line)? {""","""    if crosses_oddly(edges, &line)? {"""),
 ("M9 both halves of the plane are counted",WR,"""            if side_of(toward)? == Sign::Positive {""","""            if side_of(toward).is_some() {"""),
 ("M21 a seam's two uses are counted as one",WR,"""        if uses % 2 == 0 {
            continue;
        }""",""""""),
 ('M22 an enclosure holding zero is read as a side',WR,"""        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
        _ => None,""","""        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
        _ => Some(Sign::Positive),"""),
 ('M10 stations are the ends alone',EXT,"""                carrier.mid_point(t0, t1),\n""",""""""),
 ('M11 a pole is read at any vertex',INJ,"""        if !b.facts.as_ref().is_some_and(|f| f.singular.contains(&v)) {""","""        if false {"""),
 ('M12 no_ratio: the graph is banded as a distance',INJ,""".then(|| at(norm.lo()) / at(norm.hi()))""",""".then(|| at(1.0))"""),
 ('M13 a fact-less pair is not refused',INJ,"""        if piece.boundary.facts.is_none() {""","""        if piece.boundary.facts.is_none() && false {"""),
 ('M14 tier 3 keeps a crease as a seam',RF,"""            V::Crease { convexity, .. } => Some(Self::Crease(convexity)),""","""            V::Crease { .. } => Some(Self::Seam),"""),
 ('M15 the clearance reads the far distance',EXT,""".map(|(_, cover)| Some(cover?.range_about(&Around::Line(line)).0))""",""".map(|(_, cover)| Some(cover?.range_about(&Around::Line(line)).1))"""),
 ('M16 a circle is read at twice its radius',EXT,"""                radius: circle.radius(),""","""                radius: circle.radius() * T::from_f64(2.0),"""),
 ("M17 tier 3 keeps the plus face's run for both",VA,"""                wedges.run_from_edge(face, curve.carrier(), (t0, t1)),""","""                wedges.run_from_edge(sides.plus.face, curve.carrier(), (t0, t1)),"""),
 ('M18 the sum counts one sine twice',INJ,"""    let sum = rates.into_iter().fold(at(0.0), |a, b| a + b);""","""    let sum = rates.into_iter().fold(at(0.0), |a, b| a + b + b);"""),
 ('M19 the verdict door attaches no facts',CL,"""        Ok(windows) => lane.reading(windows, of),""","""        Ok(windows) => windows,"""),
 ('M25 facts_not_carried: a moved body carries no facts',VA,"facts: std::sync::Arc::clone(&self.facts),","facts: std::sync::Arc::new(crate::Tier3Facts::default()),"),
 ("M20 the second selection of one body is read bare (editor rows)",ED,"""                Ok(w) if strict_same => match facts(w, body_b.body()) {""","""                Ok(w) if false && strict_same => match facts(w, body_b.body()) {"""),
]
only=sys.argv[1:]
if only==['check']:
    for name,f,old,new in M:
        if f:
            c=open(f).read().count(old)
            if c!=1: print(c,name)
    print(len(M)); sys.exit()
if subprocess.run('git status --porcelain',shell=True,capture_output=True,text=True).stdout.strip():
    print('DIRTY TREE: not starting'); sys.exit(1)
env=dict(os.environ)
for k,v in [('CARGO_TARGET_DIR','/home/user/verdict-read-target'),('CARGO_INCREMENTAL','0'),('CARGO_PROFILE_DEV_DEBUG','0'),('CARGO_PROFILE_TEST_DEBUG','0'),('CARGO_PROFILE_DEV_OPT_LEVEL','1'),('CARGO_PROFILE_TEST_OPT_LEVEL','1')]: env[k]=v
def run(cmd):
    r=subprocess.run(cmd,shell=True,capture_output=True,text=True,env=env)
    out=r.stdout+r.stderr
    fails=sorted(set(re.findall(r'^\s+FAIL \[.*?\] \(.*?\) \S+ (\S+)',out,re.M)))
    summ=re.findall(r'Summary.*',out)
    built='Starting ' in out and 'could not compile' not in out
    return fails,['BUILT' if built else 'NOT BUILT: '+' | '.join(re.findall(r'^error.*',out,re.M)[:3])],summ
for name,f,old,new in M:
    if only and not any(name.startswith(o) for o in only): continue
    if f:
        s=open(f).read()
        if s.count(old)!=1:
            print(name,json.dumps({'error':'pattern count %d'%s.count(old)}),flush=True); continue
        open(f,'w').write(s.replace(old,new))
    try:
        res={'all':run("cargo nextest run -p topo -p sweep -p geom-brep --features sweep/test-support --no-fail-fast -E 'test(/^injective::/) | test(/rest_facts::/) | test(/extent::/) | test(/^self_intersection_proves_injectivity::/) | test(/shell_cavity_embedded/)'")}
        if name.startswith('M20') or name.startswith('none'):
            res['editor']=run("cargo nextest run -p editor-core --no-fail-fast -E 'test(/clearance/) | test(/m10_5/) | test(/vessel_cavity/)'")
    finally:
        if f:
            subprocess.run(['git','checkout','--',f])
    print(name,json.dumps(res),flush=True)
print('DONE',flush=True)
