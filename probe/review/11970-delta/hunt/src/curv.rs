//! Claim 1 for held curved edges: prisms with arcs, long and short, under planes near a cap, and
//! under planes near a wall along a ruling that is held, by its shortness too.
use crate::common::*;
use crate::own::*;
use geom_core::{Point2, Point3};
use sweep::test_support as st;
fn arc(a: (f64, f64), b: (f64, f64), bu: f64, n: usize) -> Vec<(f64, f64)> {
    if bu == 0.0 { return vec![a] }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let c = dx.hypot(dy); let off = c * (1.0 - bu * bu) / (4.0 * bu);
    let m = ((a.0 + b.0) / 2.0 - dy / c * off, (a.1 + b.1) / 2.0 + dx / c * off); let th = 4.0 * bu.atan();
    (0..n).map(|i| { let t = th * i as f64 / n as f64; let (u, v) = (a.0 - m.0, a.1 - m.1); (m.0 + u * t.cos() - v * t.sin(), m.1 + u * t.sin() + v * t.cos()) }).collect()
}
fn tess(l: &[((f64, f64), f64)], n: usize) -> Vec<(f64, f64)> { (0..l.len()).flat_map(|i| arc(l[i].0, l[(i + 1) % l.len()].0, l[i].1, n)).collect() }
fn solid(p: &[(f64, f64)], h: f64) -> Vec<Vec<P>> {
    let mut s = vec![p.iter().map(|q| v3(q.0, q.1, h)).collect::<Vec<_>>(), p.iter().rev().map(|q| v3(q.0, q.1, 0.0)).collect()];
    for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); s.push(vec![v3(a.0, a.1, 0.0), v3(b.0, b.1, 0.0), v3(b.0, b.1, h), v3(a.0, a.1, h)]) } s
}
fn clean(p: &[(f64, f64)]) -> bool { let n = p.len(); let o = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..n { for j in i + 1..n { if (j + 1) % n == i || (i + 1) % n == j { continue } let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]); if o(a, b, c) * o(a, b, d) <= 0.0 && o(c, d, a) * o(c, d, b) <= 0.0 { return false } } } crate::flat::area(p) > 0.0 }
pub fn run(from: u64, count: u64, show: bool) {
    let eps = tol().eps();
    for seed in from..from + count {
        let mut r = Rng::new(seed ^ 0xC0_0000_0001);
        let l: Vec<((f64, f64), f64)> = loop { let p = chained(&mut r); let n = p.len(); let all = r.f() < 0.5;
            let l: Vec<_> = (0..n).map(|i| { let q = p[(i + 1) % n]; let short = (q.0 - p[i].0).hypot(q.1 - p[i].1) < 1.5; (p[i], if r.f() < if short || all { 0.6 } else { 0.15 } { r.pick(&[0.05, 0.2, 0.4, 1.0, -0.05, -0.2, -0.4, 0.01, -0.01]) } else { 0.0 }) }).collect();
            if l.iter().any(|q| q.1 != 0.0) && clean(&tess(&l, 24)) { break l } };
        let h = r.pick(&[1.0, 0.1, 0.02, 10.0, 30.0]);
        let verts: Vec<(Point2<f64>, f64)> = l.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
        let Ok(b) = std::panic::catch_unwind(|| st::at_rest(&st::prism_at(verts, 0.0, h, tol()), tol())) else { println!("{seed} nobody"); continue };
        let fine = solid(&tess(&l, 1500), h); let pts: Vec<P> = solid(&tess(&l, 40), h)[..2].concat(); let n = l.len();
        let total = moments(&fine, v3(l[0].0.0, l[0].0.1, h), None)[0];
        for j in 0..8 {
            let mut found = None;
            for _ in 0..300 {
                let i = r.n(n); let k = if r.f() < 0.5 { (i + 1) % n } else { (i + n - 1) % n }; let z = if r.f() < 0.5 { h } else { 0.0 };
                let (o, w) = (v3(l[i].0.0, l[i].0.1, z), v3(l[k].0.0, l[k].0.1, z)); let t = r.pick(&[0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9]) * eps;
                let mode = r.n(5); let up = v3(0.0, 0.0, 1.0);
                let (e, m) = if mode < 3 { (w - o, up) } else { (up * if z > 0.0 { -h } else { h }, v3(0.0, 0.0, 0.0)) };
                let u = e.normalize();
                let m = if mode < 3 { m } else { // a plane through the ruling: along a chord or tangent of a side there, or near it, or any
                    let (b, j2) = if k == (i + 1) % n { (l[i].1, 1.0) } else { (l[k].1, -1.0) }; let d = (w - o).normalize(); let a = 2.0 * b.atan() * j2 + if mode == 3 { 0.0 } else { r.r(0.0, 6.28) };
                    let d = v3(d.x * a.cos() + d.y * a.sin(), d.y * a.cos() - d.x * a.sin(), 0.0); d.cross(u).normalize() };
                let c = m.cross(u); let q = eps * 10f64.powf(r.r(-2.0, 2.0)) * r.pick(&[1.0, -1.0]);
                let nn = match mode { 0 | 1 => m + u * (t / e.norm()) + c * q, 2 => { let a = r.r(0.0, 6.28); m * a.cos() + c * a.sin() + u * (t / e.norm()) } _ => m + u * (t / e.norm()) + c * q }.normalize();
                let hs: Vec<f64> = pts.iter().map(|&p| (p - o).dot(nn) / eps).collect();
                let vs: Vec<f64> = l.iter().flat_map(|q| [0.0, h].map(|z| (v3(q.0.0, q.0.1, z) - o).dot(nn) / eps)).collect();
                if !vs.iter().all(|h| h.abs() < 0.95 || h.abs() > 10.3) || vs.iter().filter(|h| h.abs() < 1.0).count() < 2 { continue }
                if !hs.iter().any(|&h| h > 1.0) && r.f() < 0.9 || !hs.iter().any(|&h| h < -1.0) && r.f() < 0.9 { continue }
                found = Some((o, if r.f() < 0.5 { nn } else { nn * -1.0 }, format!("mode {mode}"))); break;
            }
            let Some((o, nn, m)) = found else { println!("{seed}.{j} nopose"); continue };
            let up = moments(&fine, o, Some(nn))[0]; let dn = moments(&fine, o, Some(nn * -1.0))[0]; let a = 2.0 * total / h + h * 2.0 * pts.iter().map(|p| (*p - o).norm()).fold(0.0, f64::max) * 3.0;
            let line = match split(&b, Point3::new(o.x, o.y, o.z), nn) { Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("PANIC {e}"), Out::Ok(res) => {
                let (x, y) = (vol2(&res.above), vol2(&res.below)); let (small, want) = if up < dn { (x, up) } else { (y, dn) }; let slack = 3.0 * eps * a + 3e-6 * want.abs() + 1e-15 * total; let mut bad = String::new();
                if (small - want).abs() > slack { bad += "_VOL" } if !((x + y - total).abs() <= 1e-6 * total) { bad += "_SUM" }
                for (sg, part) in [(1.0, &res.above), (-1.0, &res.below)] { if let topo::splitting::SplitPart::Body(p) = part { let low = soup(p).iter().flatten().map(|&p| (p - o).dot(nn) * sg / eps).fold(0.0, f64::min); if low < -1.5 { bad += &format!("_SIDE{low:.1}") } } }
                format!("ok {} {} cut {:.2} slacks got {small:.4e} want {want:.4e} of {total:.4e}", if bad.is_empty() { "right".into() } else { format!("WRONG{bad}") }, valid(&res), want / slack) } };
            println!("{seed}.{j} {m} | {line}");
            if show { println!("  h {h} {l:?}\n  o {o:?} n {nn:?}\n  heights {:?}", l.iter().flat_map(|q| [0.0, h].map(|z| ((v3(q.0.0, q.0.1, z) - o).dot(nn) / eps * 100.0).round() / 100.0)).collect::<Vec<_>>()) }
        }
    }
}
fn vol2(p: &topo::splitting::SplitPart<f64>) -> f64 { let v = vol(p); if !v.is_nan() { return v } match p { topo::splitting::SplitPart::Empty => 0.0, topo::splitting::SplitPart::Body(b) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("p", b, tol()).volume)).unwrap_or(f64::NAN) } }
