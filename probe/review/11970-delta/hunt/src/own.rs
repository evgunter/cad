//! My own generator: corners with one to four edges held in the plane, at any bearing, on faces
//! that reach far; prisms, tapered and sheared ones, and Booleans of them. Judged by volume and by
//! first moments of the operand's own facets clipped at the plane, by the side of every vertex of
//! both parts, and by `validate_pseudomanifold`.
use crate::common::*;
use geom_core::{Point3, Vec3};
use topo::splitting::SplitPart;
use topo::test_support as fx;
use topo::{AtRestBody, Body};
pub type P = Vec3<f64>;
pub fn v3(x: f64, y: f64, z: f64) -> P { Vec3::new(x, y, z) }
pub fn soup(b: &AtRestBody<f64>) -> Vec<Vec<P>> {
    let mut out = Vec::new();
    for (k, l) in b.loops() { let _ = k;
        let topo::LoopBoundary::Cycle { first } = l.boundary else { continue };
        let (mut he, mut poly) = (first, Vec::new());
        loop { let h = b.get_half_edge(he).unwrap(); let p = b.get_point(b.get_vertex(h.start).unwrap().point).unwrap(); poly.push(v3(p.x, p.y, p.z)); he = h.next; if he == first { break } }
        out.push(poly);
    }
    out
}
/// volume and first moments about `o` of the soup's part over the plane (`n`, `o`), or of all of it.
pub fn moments(s: &[Vec<P>], o: P, n: Option<P>) -> [f64; 4] {
    let mut m = [0.0; 4];
    for poly in s {
        let q: Vec<P> = poly.iter().map(|&p| p - o).collect();
        for i in 1..q.len() - 1 {
            let tri = [q[0], q[i], q[i + 1]];
            let c = match n { None => tri.to_vec(), Some(n) => { let mut c = Vec::new();
                for j in 0..3 { let (a, b) = (tri[j], tri[(j + 1) % 3]); let (x, y) = (a.dot(n), b.dot(n));
                    if x > 0.0 { c.push(a) } if (x > 0.0) != (y > 0.0) { c.push(a + (b - a) * (x / (x - y))) } } c } };
            for j in 1..c.len().max(2) - 1 { let (a, b, d) = (c[0], c[j], c[j + 1]); let v = a.dot(b.cross(d)) / 6.0; let g = (a + b + d) * 0.25; m[0] += v; m[1] += v * g.x; m[2] += v * g.y; m[3] += v * g.z; }
        }
    }
    m
}
pub fn surface(s: &[Vec<P>]) -> f64 { s.iter().map(|p| { let mut a = v3(0.0, 0.0, 0.0); for i in 1..p.len() - 1 { a = a + (p[i] - p[0]).cross(p[i + 1] - p[0]) * 0.5 } a.norm() }).sum() }
pub fn newell(p: &[P]) -> P { let mut a = v3(0.0, 0.0, 0.0); for i in 1..p.len() - 1 { a = a + (p[i] - p[0]).cross(p[i + 1] - p[0]) } a }
fn turned(p: &[(f64, f64)], f: f64) -> Vec<(f64, f64)> { let (s, c) = f.sin_cos(); p.iter().map(|&(x, y)| (x * c - y * s, x * s + y * c)).collect() }
pub fn simple(p: &[(f64, f64)]) -> bool {
    let n = p.len(); let o = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..n { let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]); let s = o(a, b, c) / ((b.0 - a.0).hypot(b.1 - a.1) * (c.0 - b.0).hypot(c.1 - b.1)); let d = (b.0 - a.0) * (c.0 - b.0) + (b.1 - a.1) * (c.1 - b.1); if s.abs() < 0.01 || (d < 0.0 && s.abs() < 0.03) { return false }
        for j in i + 1..n { if (j + 1) % n == i || (i + 1) % n == j { continue } let (c, d) = (p[j], p[(j + 1) % n]); if o(a, b, c) * o(a, b, d) <= 0.0 && o(c, d, a) * o(c, d, b) <= 0.0 { return false } } }
    crate::flat::area(p) > 0.0
}
/// A polygon with a chain of one to four short sides put in at one or two of its corners, each at any bearing.
pub fn chained(r: &mut Rng) -> Vec<(f64, f64)> {
    loop {
        let size = r.pick(&[3.0, 10.0, 30.0, 100.0]); let k = 3 + r.n(3);
        let mut a: Vec<f64> = (0..k).map(|i| (i as f64 + r.r(-0.35, 0.35)) * std::f64::consts::TAU / k as f64).collect(); a.sort_by(f64::total_cmp);
        let mut p: Vec<(f64, f64)> = a.iter().map(|t| { let s = size * r.r(0.25, 1.0); (s * t.cos(), s * t.sin()) }).collect();
        let (tiny, eps) = (r.f() < 0.12, tol().eps());
        for _ in 0..1 + r.n(2) { let i = r.n(p.len()); let mut at = p[i]; let m = 1 + r.n(4);
            for j in 0..m { let l = if tiny { eps * r.pick(&[15.0, 40.0, 200.0, 3e3]) } else { r.pick(&[0.02, 0.05, 0.1, 0.2, 0.5, 1.0]) }; let t = r.r(0.0, std::f64::consts::TAU); at = (at.0 + l * t.cos(), at.1 + l * t.sin()); p.insert(i + 1 + j, at); } }
        let f = r.r(0.0, 6.28); let p = turned(&p, f);
        if simple(&p) { return p }
    }
}
pub fn lifted(p: &[(f64, f64)], z: (f64, f64), map: impl Fn(f64, f64, f64) -> Point3<f64>) -> Option<AtRestBody<f64>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let mut body = Body::<f64>::new();
        fx::prism_ops(&mut body, p, z, map, fx::FaceGeometry::Certified, tol()); fx::describe_as_intersections(&mut body, tol()); fx::finished("own", body, tol()) })).ok()
}
fn body(r: &mut Rng) -> Option<(String, AtRestBody<f64>)> {
    let p = chained(r); let h = r.pick(&[1.0, 0.1, 0.02, 10.0, 30.0]);
    let (c, s, sh) = (r.pick(&[1.0, 1.0, 0.5, 1.5, 0.9]), p[r.n(p.len())], r.pick(&[0.0, 0.0, 0.3, 2.0]));
    let map = |x: f64, y: f64, z: f64| { let k = if z > 0.0 { c } else { 1.0 }; Point3::new(s.0 + (x - s.0) * k + sh * z, s.1 + (y - s.1) * k, z) };
    let a = lifted(&p, (0.0, h), map)?; let what = format!("h {h} c {c} s {s:?} sh {sh} {p:?}");
    if r.f() < 0.55 { return Some((what, a)) }
    // a small block over an edge, or at a corner, or a face, taken off or put on; or two on one edge
    let mut acc = a; let mut w = what;
    for _ in 0..1 + r.n(2) {
        let i = r.n(p.len()); let (q, e) = (p[i], p[(i + 1) % p.len()]); let l = (e.0 - q.0).hypot(e.1 - q.1); let d = ((e.0 - q.0) / l, (e.1 - q.1) / l);
        let t = r.pick(&[0.0, 0.05, 0.1, 0.3, l * 0.5]).min(l * 0.7); let wide = r.pick(&[0.05, 0.1, 0.3, 1.0]); let deep = r.pick(&[0.05, 0.2, 1.0]); let f = if r.f() < 0.5 { 0.0 } else { r.r(-0.6, 0.6) };
        let at = (q.0 + d.0 * t, q.1 + d.1 * t); let d = (d.0 * f.cos() - d.1 * f.sin(), d.0 * f.sin() + d.1 * f.cos());
        let c = |x: f64, y: f64| (at.0 + d.0 * x - d.1 * y, at.1 + d.1 * x + d.0 * y);
        let sq = [c(0.0, -deep), c(wide, -deep), c(wide, deep), c(0.0, deep)];
        let z = r.pick(&[(h - 0.07, h + 1.0), (-1.0, h + 1.0), (h - 0.07, h), (h * 0.5, h)]);
        let b = lifted(&sq, z, |x, y, z| Point3::new(x, y, z))?;
        let off = r.f() < 0.6;
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if off { topo::subtract(&acc, &b, tol()) } else { topo::union(&acc, &b, tol()) }));
        if let Ok(Ok(topo::BooleanResult::Body(x))) = res { acc = x.body; w += &format!(" {} {sq:?} z {z:?}", if off { "-" } else { "+" }); }
    }
    Some((w, acc))
}
pub struct Judged { pub line: String }
/// `s` the operand's soup.
pub fn judge(b: &AtRestBody<f64>, s: &[Vec<P>], o: P, n: P) -> String {
    let eps = tol().eps(); let n = n.normalize();
    match split(b, Point3::new(o.x, o.y, o.z), n) {
        Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("PANIC {e}"),
        Out::Ok(res) => {
            let all = moments(s, o, None); let up = moments(s, o, Some(n)); let a = surface(s);
            let far = s.iter().flatten().map(|&p| (p - o).norm()).fold(0.0, f64::max);
            let (slack, round) = (3.0 * eps * a, 1e-13 * a * far); let mut bad = String::new(); let mut worst = 0.0f64;
            for (up_side, part, want) in [(true, &res.above, up), (false, &res.below, [0, 1, 2, 3].map(|i| all[i] - up[i]))] {
                let (got, sp) = match part { SplitPart::Empty => ([0.0; 4], vec![]), SplitPart::Body(x) => { let sp = soup(x); (moments(&sp, o, None), sp) } };
                if (got[0] - want[0]).abs() > slack + round { bad += " VOL" } worst = worst.max((got[0] - want[0]).abs() / slack);
                if (1..4).any(|i| (got[i] - want[i]).abs() > (slack + round) * far) { bad += " MOMENT" }
                let kv = vol(part); if !((kv - got[0]).abs() <= 1e-9 * (1.0 + got[0].abs()) + slack + round) { bad += " KERNELVOL" }
                let sign = if up_side { 1.0 } else { -1.0 };
                let low = sp.iter().flatten().map(|&p| (p - o).dot(n) * sign / eps).fold(0.0, f64::min);
                if low < -1.5 { bad += &format!(" SIDE{low:.1}") }
                let most = sp.iter().flatten().map(|&p| (p - o).dot(n) * sign / eps).fold(0.0, f64::max);
                if !sp.is_empty() && most < 1.0 { bad += " FLATPART" }
            }
            format!("ok {} {} cut {:.2} slacks worst {worst:.2}", if bad.is_empty() { "right".into() } else { format!("WRONG{}", bad.replace(' ', "_")) }, valid(&res), up[0].min(all[0] - up[0]) / slack)
        }
    }
}
/// A plane by a vertex `v` with edges held: the plane through `v` near a face or slanted.
pub fn plane(r: &mut Rng, s: &[Vec<P>]) -> Option<(P, P, String)> {
    let eps = tol().eps();
    for _ in 0..400 {
        let f = &s[r.n(s.len())]; let slits: Vec<&Vec<P>> = s.iter().filter(|f| f.len() == 2).collect(); let f = if !slits.is_empty() && r.f() < 0.6 { slits[r.n(slits.len())] } else { f };
        let (m, i) = (if f.len() < 3 { v3(0.0, 0.0, 1.0) } else { newell(f).normalize() }, r.n(f.len()));
        let (o, w, x) = (f[i], f[(i + 1) % f.len()], f[(i + 2) % f.len()]);
        let (o, w, x) = if r.f() < 0.5 { (o, w, x) } else { (w, o, f[(i + f.len() - 1) % f.len()]) };
        let e = w - o; let l = e.norm(); let u = e * (1.0 / l); let t = r.pick(&[0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9]) * eps;
        let mode = r.n(4);
        let n = match mode {
            // near the face: the edge held at `t`, any tilt across it
            0 | 1 => { let c = m.cross(u); let q = eps * 10f64.powf(r.r(-2.0, 2.0)) * r.pick(&[1.0, -1.0]); m + u * (t / l) + c * q }
            // near the face: two edges in a row held
            2 if f.len() > 2 => { let c = m.cross(u); let (a, b) = ((x - w).dot(u), (x - w).dot(c)); let t2 = r.r(-0.93, 0.93) * eps; if b.abs() < 1e-3 * l { continue } m + u * (t / l) + c * ((t2 - t - t / l * a) / b) }
            // slanted along the held edge at any angle
            _ => { let (a, c) = (r.r(0.0, std::f64::consts::TAU), m.cross(u)); m * a.cos() + c * a.sin() + u * (t / l) }
        }.normalize();
        let o = o + n * if r.f() < 0.25 { r.r(-0.4, 0.4) * eps } else { 0.0 };
        let mut hs: Vec<(P, f64)> = Vec::new(); for &p in s.iter().flatten() { if !hs.iter().any(|q| (q.0 - p).norm() == 0.0) { hs.push((p, (p - o).dot(n) / eps)) } }
        if !hs.iter().all(|h| h.1.abs() < 0.95 || h.1.abs() > 10.3) { continue }
        let on = hs.iter().filter(|h| h.1.abs() < 1.0).count();
        if on < 2 || !hs.iter().any(|h| h.1 > 1.0) && r.f() < 0.9 || !hs.iter().any(|h| h.1 < -1.0) && r.f() < 0.9 { continue }
        let n = if r.f() < 0.5 { n } else { n * -1.0 };
        return Some((o, n, format!("mode {mode} on {on}")));
    }
    None
}
pub fn run(from: u64, count: u64, show: bool) {
    for seed in from..from + count {
        let mut r = Rng::new(seed ^ 0x77_0000_0000);
        let Some((what, b)) = body(&mut r) else { println!("{seed} nobody"); continue };
        let s = soup(&b);
        for j in 0..8 { let Some((o, n, m)) = plane(&mut r, &s) else { println!("{seed}.{j} nopose"); continue };
            println!("{seed}.{j} {m} | {}", judge(&b, &s, o, n));
            if show { println!("  {what}\n  o {o:?} n {n:?}"); for f in &s { println!("   {:?}", f.iter().map(|&p| (p.x, p.y, p.z, ((p - o).dot(n) / tol().eps() * 100.0).round() / 100.0)).collect::<Vec<_>>()) } } }
    }
}
pub fn blame(from: u64, count: u64) {
    for seed in from..from + count {
        let mut r = Rng::new(seed ^ 0x77_0000_0000);
        let Some((_, b)) = body(&mut r) else { continue }; let s = soup(&b);
        for j in 0..8 { if let Some((o, n, _)) = plane(&mut r, &s) { crate::blame::tell(&format!("{seed}.{j}"), &b, &s, o, n, false) } }
    }
}
/// Slabs with one to three short keels taken out from under the top: each leaves a slit in the top, its tips corners of a whole turn.
fn keeled(r: &mut Rng) -> Option<(String, AtRestBody<f64>)> {
    let p = chained(r); let h = r.pick(&[1.0, 10.0]); let mut acc = lifted(&p, (0.0, h), |x, y, z| Point3::new(x, y, z))?; let mut w = format!("h {h} {p:?}"); let mut any = false;
    for _ in 0..1 + r.n(3) {
        let q = p[r.n(p.len())]; let (u, v) = (r.f(), r.r(0.0, 6.28)); let far = r.pick(&[0.5, 2.0, 5.0]); let at = (q.0 + far * v.cos(), q.1 + far * v.sin());
        let t = u * 6.28; let d = v3(t.cos(), t.sin(), 0.0); let e = v3(-t.sin(), t.cos(), 0.0); let l = r.pick(&[0.05, 0.1, 0.3, 1.0]); let (a, k) = (r.pick(&[0.02, 0.1]), r.pick(&[0.05, 0.3]));
        let inn = |x: P| crate::draws::in_loop(&p.iter().map(|&q| (q, 0.0)).collect::<Vec<_>>(), x.x, x.y);
        let o = v3(at.0, at.1, h); if ![o - e * a, o + e * a, o + d * l - e * a, o + d * l + e * a].into_iter().all(inn) { continue }
        let tent = lifted(&[(-a, -k), (a, -k), (0.0, 0.0)], (0.0, l), |x, y, z| { let g = o + e * x + d * z; Point3::new(g.x, g.y, h + y) })?;
        if let Ok(Ok(topo::BooleanResult::Body(x))) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::subtract(&acc, &tent, tol()))) { acc = x.body; any = true; w += &format!(" keel {at:?} t {t} l {l} a {a} k {k}") }
    }
    any.then_some((w, acc))
}
pub fn keels(from: u64, count: u64, show: bool) {
    for seed in from..from + count { let mut r = Rng::new(seed ^ 0x99_0000_0000);
        let Some((what, b)) = keeled(&mut r) else { println!("{seed} nobody"); continue }; let s = soup(&b); let slits = s.iter().filter(|f| f.len() == 2).count();
        for j in 0..8 { let Some((o, n, m)) = plane(&mut r, &s) else { continue }; println!("{seed}.{j} slits {slits} {m} | {}", judge(&b, &s, o, n));
            if show { println!("  {what}\n  o {o:?} n {n:?}"); for f in &s { println!("   {:?}", f.iter().map(|&p| (p.x, p.y, p.z, ((p - o).dot(n) / tol().eps() * 100.0).round() / 100.0)).collect::<Vec<_>>()) } } } }
}
/// Prisms on a slim cap, all of whose corners a plane can hold at once while the cap stands clear of it at its own reach.
fn slim_body(r: &mut Rng) -> Option<(String, AtRestBody<f64>, usize)> {
    let p = loop { let k = 3 + r.n(3); let l = r.pick(&[0.01, 0.1, 1.0, 10.0]); let w = l / r.pick(&[12.0, 20.0, 50.0, 200.0]);
        let mut a: Vec<f64> = (0..k).map(|_| r.f() * std::f64::consts::TAU).collect(); a.sort_by(f64::total_cmp); let p: Vec<(f64, f64)> = a.iter().map(|t| (l * t.cos(), w * t.sin())).collect();
        let n = p.len(); let fine = (0..n).all(|i| { let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]); let (x, y) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1)); let cr = (x.0 * y.1 - x.1 * y.0).abs(); x.0.hypot(x.1) > 30.0 * tol().eps() && cr / (c.0 - a.0).hypot(c.1 - a.1).max(1e-300) > 30.0 * tol().eps() });
        let t = r.r(0.0, 6.28); let (s, c) = t.sin_cos(); if fine { break p.iter().map(|q| (q.0 * c - q.1 * s, q.0 * s + q.1 * c)).collect::<Vec<_>>() } };
    let h = r.pick(&[1.0, 0.1, 10.0, 0.01]); let (k, sx) = (r.pick(&[1.0, 2.0, 0.5, 20.0]), r.pick(&[0.0, 0.0, 0.7]));
    let b = lifted(&p, (-h, 0.0), |x, y, z| { let m = if z < 0.0 { k } else { 1.0 }; Point3::new(x * m + sx * z, y * m, z) })?;
    Some((format!("h {h} k {k} sx {sx} {p:?}"), b, p.len()))
}
pub fn slim(from: u64, count: u64, show: bool) {
    let eps = tol().eps();
    for seed in from..from + count { let mut r = Rng::new(seed ^ 0x55_0000_0000);
        let Some((what, b, n)) = slim_body(&mut r) else { println!("{seed} nobody"); continue };
        // a block apart, on both sides of the plane, so that the body is read at its vertices
        let far = 40.0 + s_max(&b); let Some(block) = lifted(&[(far, -1.0), (far + 2.0, -1.0), (far + 2.0, 1.0), (far, 1.0)], (-1.0, 1.0), |x, y, z| Point3::new(x, y, z)) else { continue };
        let Ok(Ok(topo::BooleanResult::Body(u))) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::union(&b, &block, tol()))) else { println!("{seed} nobody"); continue }; let b = u.body; let s = soup(&b);
        for j in 0..8 {
            let Some((o, nn, m)) = (0..300).find_map(|_| { let i = r.n(n); let cap: Vec<P> = s.iter().flatten().filter(|p| p.z == 0.0).copied().collect(); let _ = i; let o = cap[r.n(cap.len())]; let (x, y) = (cap[r.n(cap.len())] - o, cap[r.n(cap.len())] - o);
                let d = x.x * y.y - x.y * y.x; if d.abs() < 1e-14 { return None } let (t, u) = (r.r(-0.95, 0.95) * eps, r.r(-0.95, 0.95) * eps);
                let g = ((t * y.y - u * x.y) / d, (x.x * u - y.x * t) / d); let nn = v3(g.0, g.1, 1.0).normalize();
                let hs: Vec<f64> = s.iter().flatten().map(|&p| (p - o).dot(nn) / eps).collect(); if !hs.iter().all(|h| h.abs() < 0.95 || h.abs() > 10.3) { return None }
                let on = s.iter().filter(|f| f.iter().all(|&p| ((p - o).dot(nn) / eps).abs() < 1.0)).count(); Some((o, if r.f() < 0.5 { nn } else { nn * -1.0 }, format!("flat {on}"))) }) else { continue };
            println!("{seed}.{j} {m} | {}", judge(&b, &s, o, nn));
            if show { println!("  {what}\n  o {o:?} n {nn:?}"); for f in &s { println!("   {:?}", f.iter().map(|&p| (p.x, p.y, p.z, ((p - o).dot(nn) / eps * 100.0).round() / 100.0)).collect::<Vec<_>>()) } } } }
}
fn s_max(b: &AtRestBody<f64>) -> f64 { soup(b).iter().flatten().map(|p| p.x.abs()).fold(0.0, f64::max) }
