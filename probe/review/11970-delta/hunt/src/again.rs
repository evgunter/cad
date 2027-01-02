//! Claim 3: the first two reviews' poses, judged by `own::judge` (volume, first moments, the side
//! of every vertex), turned in space, and each part cut again.
use crate::common::*;
use crate::own::*;
use geom_core::Point3;
use topo::splitting::SplitPart;
fn rot(r: &mut Rng) -> [P; 3] { let a = loop { let a = v3(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)); if a.norm() > 0.2 { break a.normalize() } }; let b = loop { let b = a.cross(v3(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0))); if b.norm() > 0.2 { break b.normalize() } }; [a, b, a.cross(b)] }
fn by(m: &[P; 3], p: P) -> P { m[0] * p.x + m[1] * p.y + m[2] * p.z }
/// A pose told of: itself, turned, and each part cut again by a plane through `o` square to the first.
fn tell(id: &str, r: &mut Rng, poly: &[(f64, f64)], h: f64, b: &topo::AtRestBody<f64>, s: &[Vec<P>], o: P, n: P) {
    let first = judge(b, s, o, n);
    let m = rot(r); let shift = v3(0.0, 0.0, 0.0);
    let other = match lifted(poly, (0.0, h), |x, y, z| { let q = by(&m, v3(x, y, z)) + shift; Point3::new(q.x, q.y, q.z) }) { None => "nobody".into(), Some(t) => { let ts = soup(&t); judge(&t, &ts, by(&m, o) + shift, by(&m, n)) } };
    let mut second = String::new();
    if first.starts_with("ok") { if let Out::Ok(res) = split(b, Point3::new(o.x, o.y, o.z), n) {
        let n2 = n.normalize().cross(v3(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)));
        let c = s.iter().flatten().fold(v3(0.0, 0.0, 0.0), |a, &p| a + p) * (1.0 / s.iter().map(|f| f.len()).sum::<usize>() as f64);
        for (k, part) in [("a", &res.above), ("b", &res.below)] { if let SplitPart::Body(p) = part { let sp = soup(p);
            for (at, o2) in [("v", o), ("c", c)] { second += &format!(" ; {k}{at} {}", judge(p, &sp, o2, n2)); } } }
        for (at, o2) in [("v", o), ("c", c)] { second += &format!(" ; whole{at} {}", judge(b, s, o2, n2)); }
    } }
    println!("{id} | {first} | turned {other} | {second}");
}
pub fn flat(from: u64, count: u64) {
    let eps = tol().eps();
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let p = loop { let p = crate::flat::poly(&mut r); if crate::flat::simple(&p) { break p } };
        let Some(body) = crate::flat::slab(&p) else { println!("{seed} nobody"); continue };
        let s = soup(&body); let mut q = Rng::new(seed ^ 0xABCDEF);
        for j in 0..6 {
            let Some((i, dir, k)) = (0..400).map(|_| (r.n(p.len()), r.r(0.0, std::f64::consts::TAU), r.pick(&[0.1, 0.3, 0.6, 1.0, 3.0, 10.0]))).find(|&(i, dir, k)| p.iter().all(|q| { let h = (k * (dir.cos() * (q.0 - p[i].0) + dir.sin() * (q.1 - p[i].1))).abs(); h < 0.95 || h > 10.5 })
                && p.iter().any(|q| (q.0 - p[i].0).hypot(q.1 - p[i].1) * k > 10.5) && p.iter().filter(|q| (k * (dir.cos() * (q.0 - p[i].0) + dir.sin() * (q.1 - p[i].1))).abs() < 0.95).count() > 1) else { continue };
            let (a, b) = (k * eps * dir.cos(), k * eps * dir.sin()); let o = p[i]; let s_ = if r.f() < 0.5 { 1.0 } else { -1.0 };
            tell(&format!("{seed}.{j}"), &mut q, &p, 1.0, &body, &s, v3(o.0, o.1, 1.0), v3(a, b, 1.0) * s_);
        }
    }
}
/// Report B's bodies and planes; every `step`th pose.
pub fn slabs(step: usize) {
    let eps = tol().eps(); let mut at = 0usize; let mut q = Rng::new(7);
    let tilts: Vec<f64> = [0.0, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 300.0, 1e4, 1e6].iter().flat_map(|&t| [t * eps, -t * eps]).collect();
    let mut bodies: Vec<(String, Vec<(f64, f64)>, f64)> = Vec::new();
    for &a in &[1e-3, 0.05, 1.0, 100.0] { for &b in &[1e-3, 1.0, 100.0] { for &c in &[1e-3, 1.0, 100.0] { bodies.push((format!("brick_{a}x{b}x{c}"), vec![(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)], c)); } } }
    for &w in &[30.0 * eps, 1e3 * eps, 1e-3, 0.2] { for &l in &[1.0, 100.0] {
        bodies.push((format!("wedge_{:.1}_{l}", w / eps), vec![(0.0, 0.0), (l, 0.0), (l, l * w)], 1.0));
        bodies.push((format!("notch_{:.1}_{l}", w / eps), vec![(0.0, 0.0), (l, l * w), (l, l * w + 1.0), (-1.0, l * w + 1.0), (-1.0, -1.0), (l, -1.0), (l, 0.0)], 1.0)); } }
    for &s in &[1e-3, 1.0, 100.0] { for &d in &[1e-3, 1.0, 100.0] { bodies.push((format!("L_{s}_{d}"), vec![(0.0, 0.0), (2.0 + s, 0.0), (2.0 + s, 3.0), (s, 3.0), (s, 1.0), (0.0, 1.0)], d)); } }
    for (name, pts, h) in bodies {
        let Some(b) = lifted(&pts, (0.0, h), |x, y, z| Point3::new(x, y, z)) else { println!("{name} nobody"); continue }; let s = soup(&b); let n = pts.len();
        for i in 0..n { for top in [true, false] {
            let p = pts[i]; let v = v3(p.0, p.1, if top { h } else { 0.0 }); let (nx, pv) = (pts[(i + 1) % n], pts[(i + n - 1) % n]);
            let (tn, tp, ts) = (v3(nx.0 - p.0, nx.1 - p.1, 0.0).normalize(), v3(pv.0 - p.0, pv.1 - p.1, 0.0).normalize(), v3(0.0, 0.0, if top { -1.0 } else { 1.0 }));
            for (fi, (e, f)) in [(tn, tp), (tn, ts), (tp, tn), (tp, ts), (ts, tn), (ts, tp)].into_iter().enumerate() {
                let m = e.cross(f).normalize(); let g = m.cross(e);
                for &t in &tilts { for kind in 0..3 { if kind > 0 && t == 0.0 { continue }
                    at += 1; if at % step != 0 { continue }
                    let w = match kind { 0 => m + g * t, 1 => m + e * t, _ => m + g * t + e * (0.7 * t) };
                    tell(&format!("{name}c{i}{}f{fi}k{kind}t{:+.1}", if top { "t" } else { "b" }, t / eps), &mut q, &pts, h, &b, &s, v, w);
                } }
            }
        } }
    }
}
