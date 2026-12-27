P='/tmp/claude-0/s/921102419590/scratchpad/wt2/crates/topo/src/boolean/mod.rs'; s=open(P).read()
a="    if let Some(run) = pair_stars.1.run(&pairs) {"
assert s.count(a)==1
s=s.replace(a,'    if std::env::var("RUNDUMP").is_ok() { pair_stars.1.dump(&pairs, op); }\n'+a); open(P,'w').write(s)
P='/tmp/claude-0/s/921102419590/scratchpad/wt2/crates/topo/src/boolean/pinch.rs'; s=open(P).read()
s+='''
impl<T: Decide> Pinches<T> {
    pub(super) fn dump(&self, pairs: &[ReadPair<'_, T>], op: super::BooleanOp) {
        for p in pairs {
            let left: Vec<_> = p.records.iter().filter(|r| r.survives()).map(|r| {
                let next = |s: &[BoolSector<T>], k: usize| s.iter().cycle().skip(k).take(s.len()).find(|x| x.he != s[k].he).map(|x| x.he);
                let (a, b) = (&p.sectors[0][r.a], &p.sectors[1][r.b]);
                let d = r.ray.map(|r| { let m = a.tangent().vec().cross(b.tangent().vec()); let m = if r { m } else { -m }; [m.x, m.y, m.z].map(|x| x.middle()) });
                (a.face, [Some(a.he), next(p.sectors[0], r.a)], r.sa, b.face, [Some(b.he), next(p.sectors[1], r.b)], r.sb, d)
            }).collect();
            eprintln!("DUMP {op:?} {:?} odd={} n={} {left:?}", p.vertices, left.len() % 2, p.records.len());
        }
        for ((o, v, f), r) in &self.0 { if let FaceRead::Arcs(p) = &**r { if p.passes[0].vertex == *v { eprintln!("DUMP  arcs {o:?} {f:?} {:?}", p.arcs.iter().map(|a| (p.vertices(a), p.passes[a.out].ends[0].he, p.passes[a.back].ends[1].he)).collect::<Vec<_>>()); } } }
    }
}
'''
open(P,'w').write(s)
