//! Slabs whose top stands within a few bands of the plane, hinged at a vertex.
use crate::common::*;
use geom_core::{Point3, Vec3};
use topo::Body;
use topo::test_support as fx;
pub fn slab(poly: &[(f64, f64)]) -> Option<topo::AtRestBody<f64>> {
    std::panic::catch_unwind(|| {
        let mut body = Body::<f64>::new();
        fx::prism_ops(&mut body, poly, (0.0, 1.0), |x, y, z| Point3::new(x, y, z), fx::FaceGeometry::Certified, tol());
        fx::describe_as_intersections(&mut body, tol());
        fx::finished("slab", body, tol())
    }).ok()
}
/// Integral of max(0, a x + b y + c) over a simple polygon, by clipping.
pub fn over(poly: &[(f64, f64)], a: f64, b: f64, c: f64) -> f64 {
    // signed fan from a point: integral over triangles of the clipped linear form (works for nonconvex)
    let h = |p: (f64, f64)| a * p.0 + b * p.1 + c;
    let tri = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        let s = 0.5 * ((q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0));
        let (v, mut out) = ([p, q, r], Vec::new());
        for i in 0..3 { let (x, y) = (v[i], v[(i + 1) % 3]); let (hx, hy) = (h(x), h(y));
            if hx > 0.0 { out.push((x, hx)) }
            if (hx > 0.0) != (hy > 0.0) { let t = hx / (hx - hy); out.push(((x.0 + t * (y.0 - x.0), x.1 + t * (y.1 - x.1)), 0.0)) } }
        let mut sum = 0.0;
        for i in 1..out.len().max(2) - 1 { let (p, q, r) = (out[0], out[i], out[i + 1]);
            sum += 0.5 * ((q.0.0 - p.0.0) * (r.0.1 - p.0.1) - (q.0.1 - p.0.1) * (r.0.0 - p.0.0)).abs() * (p.1 + q.1 + r.1) / 3.0; }
        sum * s.signum()
    };
    (1..poly.len() - 1).map(|i| tri(poly[0], poly[i], poly[i + 1])).sum()
}
pub fn area(p: &[(f64, f64)]) -> f64 { (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); 0.5 * (a.0 * b.1 - b.0 * a.1) }).sum() }
/// A star-shaped polygon with short edges beside long ones, turned.
pub fn poly(r: &mut Rng) -> Vec<(f64, f64)> {
    let size = r.pick(&[10.0, 100.0, 30.0]);
    let k = 3 + r.n(3);
    let mut angs: Vec<f64> = (0..k).map(|i| (i as f64 + r.r(-0.3, 0.3)) * std::f64::consts::TAU / k as f64).collect();
    angs.sort_by(f64::total_cmp);
    let mut p: Vec<(f64, f64)> = angs.iter().map(|t| { let s = size * r.r(0.4, 1.0); (s * t.cos(), s * t.sin()) }).collect();
    // cut a corner by a short edge, or two
    for _ in 0..1 + r.n(2) {
        let i = r.n(p.len());
        let l = r.pick(&[0.1, 0.3, 1.0]);
        let (a, t) = (p[i], r.r(0.0, std::f64::consts::TAU));
        p.insert(i + 1, (a.0 + l * t.cos(), a.1 + l * t.sin()));
    }
    p
}
pub fn simple(p: &[(f64, f64)]) -> bool {
    let n = p.len();
    let o = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..n { for j in i + 1..n { if j == i || (j + 1) % n == i || (i + 1) % n == j { continue }
        let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
        if o(a, b, c) * o(a, b, d) <= 0.0 && o(c, d, a) * o(c, d, b) <= 0.0 { return false } } }
    area(p) > 0.0
}
pub fn run(from: u64, count: u64) {
    let eps = tol().eps();
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let p = loop { let p = poly(&mut r); if simple(&p) { break p } };
        let Some(body) = slab(&p) else { println!("{seed} nobody"); continue };
        for j in 0..6 {
            // every corner of the top is in the band's zero or past its end
            let Some((i, dir, k)) = (0..400).map(|_| (r.n(p.len()), r.r(0.0, std::f64::consts::TAU), r.pick(&[0.1, 0.3, 0.6, 1.0, 3.0, 10.0]))).find(|&(i, dir, k)| p.iter().all(|q| { let h = (k * (dir.cos() * (q.0 - p[i].0) + dir.sin() * (q.1 - p[i].1))).abs(); h < 0.95 || h > 10.5 })
                && p.iter().any(|q| (q.0 - p[i].0).hypot(q.1 - p[i].1) * k > 10.5) && p.iter().filter(|q| (k * (dir.cos() * (q.0 - p[i].0) + dir.sin() * (q.1 - p[i].1))).abs() < 0.95).count() > 1) else { println!("{seed}.{j} nopose"); continue };
            let tilt = k * eps;
            // the top stands over the plane by h(x, y)
            let (a, b) = (tilt * dir.cos(), tilt * dir.sin());
            let o = p[i];
            // plane: z = 1 - (a (x-ox) + b (y-oy)); above-normal (a, b, 1)
            let s = if r.f() < 0.5 { 1.0 } else { -1.0 };
            let out = split(&body, Point3::new(o.0, o.1, 1.0), Vec3::new(a, b, 1.0) * s);
            let want = over(&p, a, b, -(a * o.0 + b * o.1));
            let line = match out {
                Out::Ok(res) => { let (mut x, mut y) = (vol(&res.above), vol(&res.below)); if s < 0.0 { std::mem::swap(&mut x, &mut y) }
                    // error over what the band allows
                    let slack = 3.0 * eps * area(&p);
                    let bad = !((x - want).abs() <= slack) || !((x + y - area(&p)).abs() <= slack);
                    format!("ok {} got {x:.3e} want {want:.3e} slack {slack:.1e} {}", if bad { "WRONG" } else { "right" }, valid(&res)) }
                Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("panic {e}") };
            println!("{seed}.{j} {p:?} v{i} dir {dir:.3} k {k} s {s} | {line}");
        }
    }
}
