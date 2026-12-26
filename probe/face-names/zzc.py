p='crates/topo/src/boolean/ops.rs';s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)>=1,a[:70]
    s=s.replace(a,b)
r('''    let merged = body.merge_coplanar_faces_glued_unjoined(glued.classes(), tol)?;
''','''    zzc::before(body);
    let merged = body.merge_coplanar_faces_glued_unjoined(glued.classes(), tol)?;
''')
r('''    let lines = divided_body(&parted, &body);
''','''    let lines = divided_body(&parted, &body);
    zzc::parted(&body, &parted, &merged);
''')
r('''    let joined = CameFrom::of(decls, views, &desc, (&parted, remerge.as_ref()));
''','''    if let (true, Some(m)) = (zzc::on(), remerge.as_ref()) { for g in &m.merged.groups { eprintln!("ZZC remerge kept {:?} absorbed {:?}", g.kept, g.absorbed); } }
    let joined = CameFrom::of(decls, views, &desc, (&parted, remerge.as_ref()));
''')
s+='''
pub(crate) mod zzc {
    use super::*;
    type P = [f64; 3];
    std::thread_local! {
        static E: std::cell::RefCell<BTreeMap<EdgeKey, [P; 3]>> = const { std::cell::RefCell::new(BTreeMap::new()) };
        pub(crate) static PAIRS: std::cell::RefCell<Vec<(FaceKey, FaceKey)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub(crate) fn on() -> bool { std::env::var_os("ZZC").is_some() }
    fn n<T: Real>(p: Point3<T>) -> P { [p.x, p.y, p.z].map(|c| format!("{c:?}").parse().unwrap_or(f64::NAN)) }
    fn pts<T: Real>(b: &Body<T>, e: EdgeKey) -> Option<[P; 3]> {
        let d = b.get_edge(e)?;
        let at = |h: Option<crate::entity::HalfEdgeKey>| Some(n(*b.get_point(b.get_vertex(b.get_half_edge(h?)?.start)?.point)?));
        let (s, t) = (at(Some(d.he_plus))?, at(Some(d.he_minus))?);
        let m = b.get_curve_geom(d.curve).and_then(|c| c.certified()).map_or([(s[0] + t[0]) / 2.0, (s[1] + t[1]) / 2.0, (s[2] + t[2]) / 2.0], |c| n(c.mid_point()));
        Some([s, m, t])
    }
    pub(crate) fn before<T: Real>(b: &Body<T>) {
        if !on() { return }
        PAIRS.with(|p| p.borrow_mut().clear());
        E.with(|m| *m.borrow_mut() = b.edges().filter_map(|(k, _)| Some((k, pts(b, k)?))).collect());
    }
    fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
    fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
    pub(crate) fn parted<T: Real>(b: &Body<T>, parted: &[super::super::slit::Parted], merged: &crate::merge_faces::MergeCoplanarOutcome) {
        if !on() { return }
        for p in parted {
            let Some(piece) = p.divided else { eprintln!("ZZC slit-only"); continue };
            // Through earlier partings of the same operation.
            let mut face = p.face;
            PAIRS.with(|v| { while let Some(&(_, f)) = v.borrow().iter().find(|x| x.0 == face) { face = f; } });
            PAIRS.with(|v| v.borrow_mut().push((piece, p.face)));
            let Some(g) = merged.groups.iter().find(|g| g.kept == face) else { eprintln!("ZZC parted unmerged"); continue };
            let Some([a, m, z]) = pts(b, p.kept) else { eprintln!("ZZC no curve"); continue };
            let d = sub(z, a); let len = dot(d, d).sqrt();
            let off = |q: P| { let w = sub(q, a); let t = dot(w, d) / len; ((dot(w, w) - t * t).max(0.0).sqrt(), t) };
            if off(m).0 > 1e-7 || len < 1e-9 { eprintln!("ZZC curved"); continue }
            let gone = E.with(|e| g.killed_edges.iter().filter(|k| !e.borrow().contains_key(k)).count());
            if gone > 0 { eprintln!("ZZC UNSEEN {gone} of {}", g.killed_edges.len()); }
            let mut runs: Vec<(f64, f64)> = E.with(|e| g.killed_edges.iter().filter_map(|k| e.borrow().get(k).copied()).collect::<Vec<_>>()).into_iter()
                .filter(|q| q.iter().all(|&x| off(x).0 < 1e-7)).map(|q| { let (s, t) = (off(q[0]).1, off(q[2]).1); (s.min(t).max(0.0), s.max(t).min(len)) }).filter(|(s, t)| t > s).collect();
            runs.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let (mut cov, mut at) = (0.0, 0.0f64);
            for (s, t) in runs { let s = s.max(at); if t > s { cov += t - s; at = t; } }
            eprintln!("ZZC {} {:.4} of {:.4} group {}", if cov > len - 1e-7 { "wholly" } else if cov > 1e-7 { "partly" } else { "not" }, cov, len, 1 + g.absorbed.len());
        }
    }
}
'''
open(p,'w').write(s)
p='crates/topo/src/boolean/holdings.rs';s=open(p).read()
a='''        // Kept operand face → the dropped operand faces some piece of it
'''
assert s.count(a)==1
s=s.replace(a,'''        if super::ops::zzc::on() {
            for (piece, face) in super::ops::zzc::PAIRS.with(|p| p.borrow().clone()) {
                let mut top = face;
                super::ops::zzc::PAIRS.with(|v| { while let Some(&(_, f)) = v.borrow().iter().find(|x| x.0 == top) { top = f; } });
                if !merged.contains_key(&top) || naming.merge_groups.iter().any(|(_, g)| g.contains(&piece)) { eprintln!("ZZC holds skipped"); continue }
                let roots: BTreeSet<MemberFace> = constituents(top).into_iter().map(|g| { let s = descent.source(g); (s.operand.index(), s.root) }).collect();
                for (what, f) in [("piece", piece), ("rest", face)] {
                    if body.get_face(f).is_none() { eprintln!("ZZC holds {what} dead"); continue }
                    let said = { let s = descent.source(f); (s.operand.index(), s.root) };
                    let read: Vec<String> = roots.iter().map(|&m| {
                        let got = region_meeting(CarrierRegion::face(body, f), CarrierRegion::new(operands[m.0], RegionCell::Face(m.1), turned(m.0)), band).and_then(|x| x.at_least(RegionMeets::Area));
                        format!("{}{}{}", ["A", "B"][m.0], match got { Ok(true) => "+", Ok(false) => "-", Err(_) => "?" }, if m == said { "*" } else { "" })
                    }).collect();
                    eprintln!("ZZC holds {what} {}", read.join(" "));
                }
            }
        }
'''+a)
open(p,'w').write(s)