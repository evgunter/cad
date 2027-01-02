//! `classify_neighborhood` against the faces themselves, point by point.
use crate::common::*;
use crate::draws::*;
use geom::Surface;
use geom_core::{Band, Point3, Vec3};
use topo::PlaneSide::{self, *};
use std::collections::BTreeMap;
const RHO: f64 = 1e-4;
/// Points of the face's surface round `v`, counterclockwise about `n0` when `flip` is false.
fn ring(s: &Surface<f64>, v: Point3<f64>, n: usize) -> Option<(Vec<(Point3<f64>, Vec3<f64>)>, bool)> {
    let t = |i: usize| (i as f64 + 0.3137) * std::f64::consts::TAU / n as f64;
    let flat = |m: Vec3<f64>| { let u = m.cross(if m.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() }).normalize(); (u, m.cross(u)) };
    match s {
        Surface::Plane { frame, .. } => { let m = frame.axis(); let (u, w) = flat(m); Some(((0..n).map(|i| (v + (u * t(i).cos() + w * t(i).sin()) * RHO, m)).collect(), true)) }
        Surface::Cylinder { frame, .. } => { let ax = frame.axis(); let o = frame.origin(); let rad = |p: Point3<f64>| { let d = p - o; d - ax * d.dot(ax) };
            let m = rad(v).normalize(); let big = rad(v).norm(); let (u, w) = flat(m);
            Some(((0..n).map(|i| { let p = v + (u * t(i).cos() + w * t(i).sin()) * RHO; let q = rad(p); let m = q.normalize(); (p + m * (big - q.norm()), m) }).collect(), true)) }
        Surface::Cone(c) => { let (a, ax) = (c.apex(), c.apex_frame().axis()); let sl = c.slope().half_angle();
            let m_at = |rad: Vec3<f64>, up: f64| (rad * sl.cos() - ax * (up * sl.sin())).normalize();
            if (v - a).norm() < 1e-7 { // the rulings of both nappes
                let (u, w) = flat(ax);
                return Some(([1.0, -1.0].into_iter().flat_map(|up: f64| (0..n).map(move |i| (up, i))).map(|(up, i)| { let rad = u * t(i).cos() + w * t(i).sin(); (a + (ax * (up * sl.cos()) + rad * sl.sin()) * RHO, m_at(rad, up)) }).collect(), false)) }
            let at = |p: Point3<f64>| { let d = p - a; let h = d.dot(ax); let r = d - ax * h; (h, r) };
            let (h, r) = at(v); let m = m_at(r.normalize(), h.signum()); let (u, w) = flat(m);
            Some(((0..n).map(|i| { let p = v + (u * t(i).cos() + w * t(i).sin()) * RHO; let (h, r) = at(p); let m = m_at(r.normalize(), h.signum()); let off = r.norm() * sl.cos() - h.abs() * sl.sin(); (p - m * off, m) }).collect(), true)) }
        _ => None,
    }
}
fn collapse(v: impl IntoIterator<Item = PlaneSide>) -> Vec<PlaneSide> { let mut o: Vec<PlaneSide> = Vec::new(); for s in v { if o.last() != Some(&s) { o.push(s) } } o }
pub fn run(from: u64, count: u64) {
    let mut tally: BTreeMap<String, u64> = BTreeMap::new();
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let d = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draw(&mut r))) { Ok(d) => d, Err(_) => continue };
        if d.hi == [0.0; 3] { continue }
        let mut r = Rng::new(seed ^ 0x77);
        let b = &d.body;
        for j in 0..8 {
            let pts = points(b); let (v, at) = pts[r.n(pts.len())];
            let n = normal(&mut r, b, v, &d.tang); if pts.iter().filter(|q| (q.1 - at).norm() < 1e-7).count() > 1 { *tally.entry("skipped: two vertices at the point".into()).or_default() += 1; continue }
            let plane = topo::test_support::split_plane(at, n, tol());
            let band = Band::linear(tol()).unwrap();
            let Ok((sides, _)) = topo::vertex_sides(b, &plane, tol()) else { *tally.entry("sides refused".into()).or_default() += 1; continue };
            let got = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::classify_neighborhood(b, &plane, &sides, v, band))) {
                Ok(Ok(g)) => g, Ok(Err(e)) => { *tally.entry(format!("refused {}", short(format!("{e:?}")))).or_default() += 1; continue }
                Err(e) => { println!("{seed}.{j} PANIC {} {}", panic_text(e), d.what); continue } };
            // the entries by corner
            let start = got.iter().position(|e| e.real).unwrap();
            let m = got.len(); let g: Vec<_> = (0..m).map(|i| got[(start + i) % m]).collect();
            let reals: Vec<usize> = (0..m).filter(|&i| g[i].real).collect();
            let face = |he| b.face_of_half_edge(b.mate(he).unwrap()).unwrap();
            for (c, &i) in reals.iter().enumerate() {
                let end = reals.get(c + 1).copied().unwrap_or(m);
                let f = face(g[i].he);
                if reals.iter().filter(|&&i| face(g[i].he) == f).count() > 1 { *tally.entry("skipped: two corners".into()).or_default() += 1; continue }
                let next = g[end % m].class;
                let have = collapse(g[i..end].iter().map(|e| e.class).chain([next]));
                let surf = b.get_surface(b.get_face(f).unwrap().surface).unwrap();
                let Some((q, _)) = ring(surf, at, 4000) else { continue };
                let apex = q.len() > 4000;
                // which are in the face, and which way out is
                let dl = RHO * 1e-5;
                let read: Vec<(bool, bool)> = q.iter().map(|&(p, m)| { let io = |s: f64| (d.inside)([p.x + m.x * dl * s, p.y + m.y * dl * s, p.z + m.z * dl * s]); let (a, z) = (io(1.0), io(-1.0)); (a != z, z) }).collect();
                let ax = match surf { Surface::Cone(c) => c.apex_frame().axis(), _ => Vec3::zero() };
                // each part is one circle of 4000
                let mut seqs = Vec::new();
                for part in 0..q.len() / 4000 {
                    let rg = part * 4000..(part + 1) * 4000; let inn = &read[rg.clone()]; let q = &q[rg];
                    let k = inn.iter().filter(|x| x.0).count(); if k < 3 { continue }
                    let one = inn.iter().filter(|x| x.0 && x.1).count(); if one.min(k - one) > 12 { *tally.entry("skipped: faces back to back".into()).or_default() += 1; seqs.clear(); break }
                    let outward = inn.iter().filter(|x| x.0 && x.1).count() * 2 > k; // material on the minus side: the normal is outward
                    let mut idx: Vec<usize> = if k == 4000 { (0..4000).collect() } else { let s = (0..4000).find(|&i| inn[i].0 && !inn[(i + 3999) % 4000].0).unwrap(); (0..4000).map(|j| (s + j) % 4000).take_while(|&i| inn[i].0).collect() };
                    if idx.len() < k { *tally.entry("skipped: two arcs".into()).or_default() += 1; idx.clear(); seqs.clear(); break }
                    let mut ccw = outward;
                    if apex { let (p, m) = q[idx[0]]; let rul = (p - at).normalize(); let m = if outward { m } else { -m }; let rad = { let d = p - at; (d - ax * d.dot(ax)).normalize() }; ccw = m.cross(rul).dot(ax.cross(rad)) > 0.0; }
                    if !ccw { idx.reverse() }
                    // counterclockwise from the next edge to the corner's own: the orbit's order is the other way
                    idx.reverse();
                    // the probe either side of the surface is short of an edge by this much
                    if k < 4000 { let t = 5.min((idx.len() - 1) / 2); idx = idx[t..idx.len() - t].to_vec(); }
                    seqs.push((k, idx.iter().map(|&i| { let s = (q[i].0 - at).dot(n); if s > 1e-12 { Above } else if s < -1e-12 { Below } else { On } }).filter(|s| *s != On).collect::<Vec<_>>()));
                }
                if seqs.len() != 1 { *tally.entry(format!("skipped: {} parts", seqs.len())).or_default() += 1; continue }
                let (k, walked) = seqs.pop().unwrap();
                if k == 4000 { // a whole turn: starts at the edge; read cyclically against the edge
                    let mut w = walked.clone(); w.dedup(); if w.len() > 1 && w[0] == w[w.len() - 1] { w.pop(); }
                    let mut h = have.clone(); if h.len() > 1 && h[0] == h[h.len() - 1] { h.pop(); }
                    let name = format!("whole {:?} {}", surf.kind(), if w.len().max(1) <= h.len() || w.len() == h.len() { "agrees" } else { "DIFFERS" });
                    if name.ends_with("DIFFERS") { println!("{seed}.{j} {name}: have {h:?} walked {w:?} {} at {at:?} n {n:?}", d.what) }
                    *tally.entry(name).or_default() += 1; continue }
                let want = collapse([g[i].class].into_iter().chain(walked).chain([next]));
                let wide = if apex { "apex" } else if k > 2010 { "reflex" } else if k > 1990 { "straight" } else { "convex" };
                let ok = want == have;
                let name = format!("{:?} {wide} {} sides {}", surf.kind(), have.len(), if ok { "agrees" } else { "DIFFERS" });
                if !ok { println!("{seed}.{j} {name}: have {have:?} want {want:?} width {k} {} at ({}, {}, {}) n ({}, {}, {})", d.what, at.x, at.y, at.z, n.x, n.y, n.z) }
                *tally.entry(name).or_default() += 1;
            }
        }
    }
    for (k, v) in tally { println!("TALLY {k}: {v}") }
}
