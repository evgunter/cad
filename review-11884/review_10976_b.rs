//! Review probe for PR 10976, its second half: tools with curved faces, chains of
//! Booleans, and the enclosure scalar. Its oracle shares nothing with the shear twin:
//! each body is a predicate (a prism over arcs, half-spaces), a result's
//! volume is an integral of exact slice areas, its membership is the winding
//! number of its mesh, and its area holds the addition law.
//!
//! `review_10976_b <curved|round|chain|interval> <seed> <seconds> [filter]`
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::shear::{HalfSpace, Shear, body_of_planes, twins};
use topo::{AtRestBody, BooleanError, BooleanResult};

struct Rng(u64);
impl Rng {
    fn new(s: u64) -> Self { let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) | 1); for _ in 0..8 { r.u(); } r }
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, k: usize) -> usize { (self.u() * k as f64) as usize % k }
    fn dir(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let n = v.norm(); if n > 0.1 && n < 1.0 { return v * (1.0 / n); } } }
}
type L = Vec<(f64, f64, f64)>;
#[derive(Clone, Copy, Debug)]
enum Seg { Line([f64; 2], [f64; 2]), Arc { c: [f64; 2], r: f64, a: f64, turn: f64 } }
impl Seg {
    fn at(&self, s: f64) -> [f64; 2] { match *self { Seg::Line(p, q) => [p[0] + s * (q[0] - p[0]), p[1] + s * (q[1] - p[1])], Seg::Arc { c, r, a, turn } => { let t = a + s * turn; [c[0] + r * t.cos(), c[1] + r * t.sin()] } } }
    /// ½∮(x dy − y dx) over [s0, s1].
    fn green(&self, s0: f64, s1: f64) -> f64 { match *self {
        Seg::Line(..) => { let (p, q) = (self.at(s0), self.at(s1)); 0.5 * (p[0] * q[1] - p[1] * q[0]) }
        Seg::Arc { c, r, a, turn } => { let (t0, t1) = (a + s0 * turn, a + s1 * turn); 0.5 * (r * r * (t1 - t0) + c[0] * r * (t1.sin() - t0.sin()) - c[1] * r * (t1.cos() - t0.cos())) } } }
    /// Params where n·p = d.
    fn cross(&self, n: [f64; 2], d: f64, out: &mut Vec<f64>) { match *self {
        Seg::Line(p, q) => { let (f, g) = (n[0] * p[0] + n[1] * p[1] - d, n[0] * q[0] + n[1] * q[1] - d); if (f < 0.0) != (g < 0.0) { out.push(f / (f - g)); } }
        Seg::Arc { c, r, a, turn } => { let l = n[0].hypot(n[1]); let h = (d - n[0] * c[0] - n[1] * c[1]) / (l * r); if h.abs() < 1.0 { let (b, w) = (n[1].atan2(n[0]), h.acos()); for t in [b - w, b + w] { for k in -2..=2 { let s = (t + k as f64 * std::f64::consts::TAU - a) / turn; if s > 0.0 && s < 1.0 { out.push(s); } } } } } } }
    fn dist(&self, p: [f64; 2]) -> f64 { let n = 64; let mut best = f64::MAX; let mut q = self.at(0.0); for i in 1..=n { let r = self.at(i as f64 / n as f64); let d = [r[0] - q[0], r[1] - q[1]]; let l = d[0] * d[0] + d[1] * d[1]; let t = (((p[0] - q[0]) * d[0] + (p[1] - q[1]) * d[1]) / l).clamp(0.0, 1.0); best = best.min((p[0] - q[0] - t * d[0]).hypot(p[1] - q[1] - t * d[1])); q = r; } best }
}
/// The loops' segments, the first counter-clockwise and the holes clockwise.
fn segs(loops: &[L]) -> Vec<Seg> {
    let turned = |s: Seg| match s { Seg::Line(p, q) => Seg::Line(q, p), Seg::Arc { c, r, a, turn } => Seg::Arc { c, r, a: a + turn, turn: -turn } };
    loops.iter().enumerate().flat_map(|(k, lp)| { let one = loop_segs(lp); let ccw = one.iter().map(|s| s.green(0.0, 1.0)).sum::<f64>() > 0.0; if ccw == (k == 0) { one } else { one.into_iter().map(turned).collect() } }).collect()
}
fn loop_segs(lp: &L) -> Vec<Seg> {
    std::iter::once(lp).flat_map(|lp| { let n = lp.len(); (0..n).map(move |i| { let ((x0, y0, b), (x1, y1, _)) = (lp[i], lp[(i + 1) % n]);
        if b == 0.0 { return Seg::Line([x0, y0], [x1, y1]); }
        let turn = 4.0 * b.atan(); let h = 0.5 / (turn / 2.0).tan();
        let c = [(x0 + x1) / 2.0 - h * (y1 - y0), (y0 + y1) / 2.0 + h * (x1 - x0)];
        Seg::Arc { c, r: (x0 - c[0]).hypot(y0 - c[1]), a: (y0 - c[1]).atan2(x0 - c[0]), turn } }) }).collect()
}
/// Parity of the loops about a sketch point, along a ray in no special direction.
fn inside2(segs: &[Seg], p: [f64; 2]) -> bool {
    let (n, t) = ([-0.7819314824680298, 0.6233680018545134], [0.6233680018545134, 0.7819314824680298]); let d = n[0] * p[0] + n[1] * p[1];
    let mut odd = false; let mut c = vec![];
    for s in segs { c.clear(); s.cross(n, d, &mut c); for &u in &c { let q = s.at(u); if (q[0] - p[0]) * t[0] + (q[1] - p[1]) * t[1] > 0.0 { odd = !odd; } } }
    odd
}
#[derive(Clone, Debug)]
struct Prism { segs: Vec<Seg>, v: [f64; 3] }
impl Prism {
    fn pull(&self, p: Point3<f64>) -> [f64; 2] { let k = p.z / self.v[2]; [p.x - k * self.v[0], p.y - k * self.v[1]] }
    fn inside(&self, p: Point3<f64>) -> bool { let k = p.z / self.v[2]; k > 0.0 && k < 1.0 && inside2(&self.segs, self.pull(p)) }
    /// How near the sketch image is to a wall, or the height to a cap: at least the true gap over the lean.
    fn gap(&self, p: Point3<f64>) -> f64 { let q = self.pull(p); let w = self.segs.iter().map(|s| s.dist(q)).fold(f64::MAX, f64::min); w.min(p.z.abs()).min((p.z - self.v[2]).abs()) }
}
fn hin(h: &[HalfSpace], p: Point3<f64>) -> bool { h.iter().all(|h| (p - h.origin).dot(h.normal) < 0.0) }
fn hgap(h: &[HalfSpace], p: Point3<f64>) -> f64 { h.iter().map(|h| ((p - h.origin).dot(h.normal) / h.normal.norm()).abs()).fold(f64::MAX, f64::min) }

/// Exact area of the prism's section at height `z` inside every half-space of `h`.
fn slice(pr: &Prism, h: &[HalfSpace], z: f64) -> f64 {
    let k = z / pr.v[2]; let off = [k * pr.v[0], k * pr.v[1]];
    let mut hp: Vec<([f64; 2], f64)> = vec![];
    for x in h { let l = x.normal.norm(); let n = x.normal * (1.0 / l); let d = n.x * (x.origin.x - off[0]) + n.y * (x.origin.y - off[1]) + n.z * (x.origin.z - z);
        let m = n.x.hypot(n.y); if m < 1e-13 { if d < 0.0 { return 0.0; } } else { hp.push(([n.x / m, n.y / m], d / m)); } }
    let mut area = 0.0; let mut c = vec![];
    for s in &pr.segs { c.clear(); c.push(0.0); c.push(1.0); for &(n, d) in &hp { s.cross(n, d, &mut c); } c.sort_by(f64::total_cmp);
        for w in c.windows(2) { if w[1] - w[0] < 1e-15 { continue; } let m = s.at(0.5 * (w[0] + w[1])); if hp.iter().all(|&(n, d)| n[0] * m[0] + n[1] * m[1] < d) { area += s.green(w[0], w[1]); } } }
    for (i, &(n, d)) in hp.iter().enumerate() {
        let (o, t) = ([n[0] * d, n[1] * d], [-n[1], n[0]]); let (mut lo, mut hi) = (-1e4, 1e4);
        for (j, &(m, e)) in hp.iter().enumerate() { if i == j { continue; } let (a, b) = (m[0] * t[0] + m[1] * t[1], e - m[0] * o[0] - m[1] * o[1]); if a.abs() < 1e-13 { if b < 0.0 { lo = 1.0; hi = 0.0; } } else if a > 0.0 { hi = f64::min(hi, b / a); } else { lo = f64::max(lo, b / a); } }
        if hi <= lo { continue; }
        let e = Seg::Line([o[0] + lo * t[0], o[1] + lo * t[1]], [o[0] + hi * t[0], o[1] + hi * t[1]]);
        // Crossings of this side with the prism's boundary.
        c.clear(); c.push(0.0); c.push(1.0); let mut q = vec![];
        for s in &pr.segs { q.clear(); s.cross(n, d, &mut q); q.push(0.0); for &u in &q { let p = s.at(u); let w = ((p[0] - o[0]) * t[0] + (p[1] - o[1]) * t[1] - lo) / (hi - lo); if w > 0.0 && w < 1.0 { c.push(w); } } }
        c.sort_by(f64::total_cmp);
        for w in c.windows(2) { if w[1] - w[0] < 1e-15 { continue; } if inside2(&pr.segs, e.at(0.5 * (w[0] + w[1]))) { area += e.green(w[0], w[1]); } }
    }
    area
}
/// The volume of the prism inside the half-spaces, and an estimate of its error.
fn exact(pr: &Prism, h: &[HalfSpace], corners: &[Point3<f64>]) -> f64 {
    let (lo, hi) = (pr.v[2].min(0.0), pr.v[2].max(0.0));
    let mut b = vec![lo, hi]; b.extend(corners.iter().map(|p| p.z).filter(|&z| z > lo && z < hi)); b.sort_by(f64::total_cmp);
    fn go(f: &dyn Fn(f64) -> f64, a: f64, b: f64, fa: f64, fm: f64, fb: f64, s: f64, eps: f64, depth: u32) -> f64 { let m = 0.5 * (a + b); let (l, r) = (0.5 * (a + m), 0.5 * (m + b)); let (fl, fr) = (f(l), f(r)); let (x, y) = ((m - a) / 6.0 * (fa + 4.0 * fl + fm), (b - m) / 6.0 * (fm + 4.0 * fr + fb)); if depth == 0 || depth < 11 && (x + y - s).abs() < 15.0 * eps { x + y + (x + y - s) / 15.0 } else { go(f, a, m, fa, fl, fm, x, eps * 0.6, depth - 1) + go(f, m, b, fm, fr, fb, y, eps * 0.6, depth - 1) } }
    let f = |z: f64| slice(pr, h, z); let mut sum = 0.0;
    for w in b.windows(2) { let e = 1e-11 * (w[1] - w[0]).max(1.0); if w[1] - w[0] < 1e-12 { continue; } for i in 0..12 { let (p, q) = (w[0] + (w[1] - w[0]) * i as f64 / 12.0, w[0] + (w[1] - w[0]) * (i + 1) as f64 / 12.0); let (p, q) = (if i == 0 { p + 1e-14 } else { p }, if i == 11 { q - 1e-14 } else { q }); let (fa, fm, fb) = (f(p), f(0.5 * (p + q)), f(q)); sum += go(&f, p, q, fa, fm, fb, (q - p) / 6.0 * (fa + 4.0 * fm + fb), e, 14); } }
    sum
}
/// Winding number of a mesh's triangles about `p`.
fn winding(tri: &[[Point3<f64>; 3]], p: Point3<f64>) -> f64 {
    let mut w = 0.0; for t in tri { let (a, b, c) = (t[0] - p, t[1] - p, t[2] - p); let (x, y, z) = (a.norm(), b.norm(), c.norm()); w += (a.dot(b.cross(c))).atan2(x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y); }
    w / std::f64::consts::TAU
}
fn triangles(m: &mesh::Mesh) -> Vec<[Point3<f64>; 3]> { m.patches.iter().flat_map(|f| f.triangles.iter().map(|t| t.map(|i| m.positions[i as usize]))).collect() }
fn shapes() -> Vec<(&'static str, Vec<L>)> {
    let q = std::f64::consts::SQRT_2 - 1.0;
    let p3 = |r: f64, y: f64, s: f64| -> L { (0..3).map(|i| { let a = 0.3 + s * i as f64 * std::f64::consts::TAU / 3.0; (r * a.cos(), y + r * a.sin(), s * (std::f64::consts::PI / 6.0).tan()) }).collect() };
    vec![
        ("disc", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)]]),
        ("disc-3", vec![p3(1.0, 0.0, 1.0)]),
        ("obround", vec![vec![(-1.0, -0.5, 0.0), (1.0, -0.5, 1.0), (1.0, 0.5, 0.0), (-1.0, 0.5, 1.0)]]),
        ("ring", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)], vec![(0.7, 0.1, 1.0), (-0.5, 0.1, 1.0)]]),
        ("concave", vec![vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 2.0, 0.0), (0.0, 2.0, -0.4)]]),
        ("lune", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, -0.4)]]),
        ("rounded-bored", vec![vec![(-1.0, -2.0, 0.0), (1.95, -2.0, q), (2.0, -1.95, 0.0), (2.0, 1.0, q), (1.0, 2.0, 0.0), (-1.95, 2.0, q), (-2.0, 1.95, 0.0), (-2.0, -1.0, q)], vec![(0.6, 0.1, 1.0), (-0.6, 0.1, 1.0)]]),
        ("wavy", vec![vec![(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 2.0, 0.5), (3.0, 2.0, -0.5), (2.0, 2.0, 0.5), (1.0, 2.0, -0.5), (0.0, 2.0, 0.0)]]),
        ("two-bores", vec![vec![(-2.0, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 1.0, 0.0), (-2.0, 1.0, 0.0)], vec![(1.5, 0.0, 1.0), (0.5, 0.0, 1.0)], vec![(-0.5, 0.0, 1.0), (-1.5, 0.0, 1.0)]]),
    ]
}
fn profile_of<T: Decide + geom::StoresFoot>(loops: &[L], tol: Tol) -> profile::ValidatedProfile<T> {
    let l = loops.iter().map(|lp| bulge_loop(lp.iter().map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))).collect())).collect();
    Profile::new(SketchPlane::xy(), l).validate(tol).unwrap()
}
fn hs(o: Point3<f64>, n: Vec3<f64>) -> HalfSpace { HalfSpace { origin: o, normal: n } }
/// A block about `c` on the orthonormal frame `f`, `lo` to `hi` along each axis.
fn block(c: Point3<f64>, f: [Vec3<f64>; 3], lo: [f64; 3], hi: [f64; 3]) -> Vec<HalfSpace> { (0..3).flat_map(|i| [hs(c + f[i] * lo[i], f[i] * -1.0), hs(c + f[i] * hi[i], f[i])]).collect() }
fn frame(rng: &mut Rng) -> [Vec3<f64>; 3] { let a = rng.dir(); let mut b = rng.dir(); b = (b - a * a.dot(b)).normalize(); [a, b, a.cross(b)] }
const OPS: [&str; 4] = ["union", "meet", "post-tool", "tool-post"];
fn combine(op: usize, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> Result<BooleanResult<f64>, BooleanError> { match op { 0 => topo::union(a, b, tol), 1 => topo::intersect(a, b, tol), 2 => topo::subtract(a, b, tol), _ => topo::subtract(b, a, tol) } }
fn mass(b: &AtRestBody<f64>, tol: Tol) -> Option<(f64, f64, f64)> { topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).ok().map(|m| (m.enclosure.volume, m.enclosure.surface_area, m.enclosure.volume_pad + m.enclosure.area_pad)) }
fn short(s: &str, n: usize) -> String { s.chars().take(n).collect() }
fn key(s: &str) -> String { let mut k = String::new(); for c in s.chars() { match c { '0'..='9' | '.' | '-' => {} _ => k.push(c) } if k.len() > 110 { break } } k }

const KINDS: [&str; 14] = ["any box", "small box on the wall", "edge on a ruling", "touching the wall", "face through a ruling", "face through a vertex", "edge through a vertex", "corner on the wall", "tetrahedron", "level box, flush", "in the hole", "slab along the lean", "touching in a hole", "huge half"];
/// A tool of the given kind about a body.
fn tool(kind: usize, pr: &Prism, body: &AtRestBody<f64>, rng: &mut Rng, eps: f64) -> Vec<HalfSpace> {
    let v = Vec3::new(pr.v[0], pr.v[1], pr.v[2]); let axis = v.normalize(); let ps: Vec<Point3<f64>> = body.vertex_points().map(|x| x.1).collect();
    let arcs: Vec<Seg> = pr.segs.iter().copied().filter(|s| matches!(s, Seg::Arc { .. })).collect();
    let s = if kind == 10 || kind == 12 { *arcs.last().unwrap() } else { arcs[rng.n(arcs.len())] };
    let u = match rng.n(4) { 0 => 0.0, 1 => 0.5, _ => rng.r(0.02, 0.98) }; let w = rng.r(0.05, 0.95);
    let q = s.at(u); let p0 = Point3::new(q[0], q[1], 0.0); let p = p0 + v * w;
    // The wall's outward normal of its circle at that ruling, square to the axis, and across it.
    let Seg::Arc { c, r, .. } = s else { unreachable!() };
    let t2 = Vec3::new(-(q[1] - c[1]) / r, (q[0] - c[0]) / r, 0.0); let n = { let n = t2.cross(axis).normalize(); if n.dot(Vec3::new(q[0] - c[0], q[1] - c[1], 0.0)) < 0.0 { n * -1.0 } else { n } }; let across = axis.cross(n);
    let size = |rng: &mut Rng, k: f64| { let mut f = || rng.r(0.05, 1.0) * k; ([-f(), -f(), -f()], [f(), f(), f()]) };
    let len = v.norm();
    match kind {
        0 => { let (lo, hi) = size(rng, 1.5); let f = frame(rng); block(p, f, lo, hi) }
        1 => { let (lo, hi) = size(rng, 0.25); let f = frame(rng); block(p, f, lo, hi) }
        2 => { let a = rng.r(0.0, 6.283); let b = a + rng.r(0.4, 2.6); let d = |a: f64| n * a.cos() + across * a.sin(); let back = (d(a) + d(b)) * -1.0; let e = back.normalize(); let mut h = vec![hs(p0, d(a)), hs(p0, d(b)), hs(p0 + e * rng.r(0.2, 1.2), e)]; ends(&mut h, p, v, rng); h }
        3 | 12 => { let side = if kind == 12 || rng.n(4) == 0 { -1.0 } else { 1.0 }; let d = [0.0, 0.0, 0.3 * eps, -0.3 * eps, 0.05, -0.05, 30.0 * eps, -30.0 * eps][rng.n(8)]; let e = n * side; let mut h = vec![hs(p0 + e * d, e * -1.0), hs(p0 + e * (d + rng.r(0.2, 1.0)), e), hs(p0 + across * rng.r(0.05, 0.5), across), hs(p0 - across * rng.r(0.05, 0.5), across * -1.0)]; ends(&mut h, p, v, rng); h }
        4 => { let a = rng.r(0.0, 6.283); let e = n * a.cos() + across * a.sin(); let f = axis.cross(e); let mut h = vec![hs(p0, e), hs(p0 - e * rng.r(0.2, 1.5), e * -1.0), hs(p0 + f * rng.r(0.1, 1.5), f), hs(p0 - f * rng.r(0.1, 1.5), f * -1.0)]; ends(&mut h, p, v, rng); h }
        5 => { let o = ps[rng.n(ps.len())]; let f = frame(rng); let (mut lo, hi) = size(rng, 1.0); lo[0] = 0.0; block(o, f, lo, hi) }
        6 => { let o = ps[rng.n(ps.len())]; let f = frame(rng); let (mut lo, hi) = size(rng, 1.0); lo[0] = 0.0; lo[1] = 0.0; block(o, f, lo, hi) }
        7 => { let f = frame(rng); let (_, hi) = size(rng, 1.0); block(p, f, [0.0; 3], hi) }
        8 => { let o = p + rng.dir() * rng.r(0.0, 0.4); loop { let d = [rng.dir(), rng.dir(), rng.dir()]; let e = (d[0] + d[1] + d[2]) * -1.0; if e.norm() < 0.3 || d[0].cross(d[1]).dot(d[2]).abs() < 0.2 { continue; } let e = e.normalize(); break [d[0], d[1], d[2], e].iter().map(|&d| hs(o + d * rng.r(0.1, 0.6), d)).collect(); } }
        9 => { let a = rng.r(0.0, 6.283); let x = Vec3::new(a.cos(), a.sin(), 0.0); let f = [x, Vec3::new(-a.sin(), a.cos(), 0.0), Vec3::new(0.0, 0.0, 1.0)]; let (lo, hi) = size(rng, 1.5); let mut h = block(p, f, lo, hi); if rng.n(2) == 0 { h[4] = hs(Point3::new(0.0, 0.0, pr.v[2].min(0.0)), f[2] * -1.0); } else { h[5] = hs(Point3::new(0.0, 0.0, pr.v[2].max(0.0)), f[2]); } h }
        10 => { let o = Point3::new(c[0], c[1], 0.0) + v * w; let f = if rng.n(2) == 0 { frame(rng) } else { [n, across, axis] }; let k = r * rng.r(0.1, 1.3) / len * v.z.abs(); let mut lo = [-k * rng.r(0.3, 1.0); 3]; let mut hi = [k * rng.r(0.3, 1.0); 3]; if rng.n(2) == 0 { lo[2] = -2.0 * len; hi[2] = 2.0 * len; } block(o, f, lo, hi) }
        11 => { let a = rng.r(0.0, 6.283); let e = n * a.cos() + across * a.sin(); let f = axis.cross(e); let d = rng.r(0.02, 0.4); let mut h = vec![hs(p0 + e * d, e), hs(p0 - e * d, e * -1.0), hs(p0 + f * 3.0, f), hs(p0 - f * 3.0, f * -1.0)]; ends(&mut h, p, v, rng); h }
        _ => { let f = frame(rng); block(p, f, [-60.0, -60.0, 0.0], [60.0; 3]) }
    }
}
/// Two ends for a prism along the lean: level, slant or beyond the caps.
fn ends(h: &mut Vec<HalfSpace>, p: Point3<f64>, v: Vec3<f64>, rng: &mut Rng) {
    let len = v.norm(); let up = v * (1.0 / len);
    let one = |rng: &mut Rng, sign: f64| { let k = rng.n(4); let d = if k == 0 { up } else if k == 1 { Vec3::new(0.0, 0.0, v.z.signum()) } else { let e = up + rng.dir() * 0.5; e.normalize() }; let far = if rng.n(3) == 0 { 1.5 * len } else { rng.r(0.05, 0.4) * len }; hs(p + up * (sign * far), d * sign) };
    let (a, b) = (one(rng, 1.0), one(rng, -1.0)); h.push(a); h.push(b);
}

/// A solid as a predicate, how near a point is to its walls, and its corners.
#[derive(Clone, Debug)]
enum Solid { Ball(Point3<f64>, f64), Cone(Point3<f64>, f64, f64, f64), Ring(Point3<f64>, f64, f64), Rod(Point3<f64>, Vec3<f64>, f64, f64), Moved(Box<Solid>, geom_core::RigidMotion<f64>), Pr(Prism, geom_core::RigidMotion<f64>), Pl(Vec<HalfSpace>), Op(usize, Box<Solid>, Box<Solid>) }
/// How far inside a radius-and-height profile `p` is: negative outside, a bound in size near the walls.
fn deep(s: &Solid, p: Point3<f64>) -> f64 { match s {
    Solid::Ball(c, r) => r - (p - *c).norm(),
    Solid::Cone(c, r0, r1, h) => { let d = p - *c; let rho = d.x.hypot(d.y); let k = (r0 - r1) / h; (d.z).min(h - d.z).min((r0 - k * d.z - rho) / (1.0 + k * k).sqrt()) }
    Solid::Ring(c, big, r) => { let d = p - *c; r - (d.x.hypot(d.y) - big).hypot(d.z) }
    Solid::Rod(c, w, r, l) => { let d = p - *c; let z = d.dot(*w); z.min(l - z).min(r - (d - *w * z).norm()) }
    _ => unreachable!() } }
impl Solid {
    fn inside(&self, p: Point3<f64>) -> bool { match self { Self::Ball(..) | Self::Cone(..) | Self::Ring(..) | Self::Rod(..) => deep(self, p) > 0.0, Self::Moved(s, m) => s.inside(m.inverse().unwrap().transform_point(p)), Self::Pr(q, m) => q.inside(m.inverse().unwrap().transform_point(p)), Self::Pl(h) => hin(h, p), Self::Op(o, a, b) => { let (x, y) = (a.inside(p), b.inside(p)); [x || y, x && y, x && !y, y && !x][*o] } } }
    /// A floor on the distance to a wall, the prism's sketch gap shrunk by its lean.
    fn gap(&self, p: Point3<f64>) -> f64 { match self { Self::Ball(..) | Self::Cone(..) | Self::Ring(..) | Self::Rod(..) => deep(self, p).abs(), Self::Moved(s, m) => s.gap(m.inverse().unwrap().transform_point(p)), Self::Pr(q, m) => { let v = q.v; q.gap(m.inverse().unwrap().transform_point(p)) * v[2].abs() / (v[0].hypot(v[1]).hypot(v[2])) }, Self::Pl(h) => hgap(h, p), Self::Op(_, a, b) => a.gap(p).min(b.gap(p)) } }
}
/// Finds a point of the mesh's box that the body and the predicate read apart.
fn members(body: &AtRestBody<f64>, s: &Solid, tol: Tol, rng: &mut Rng) -> Result<(usize, Option<String>), String> {
    let vol = mass(body, tol).ok_or("no mass")?.0; let chord = 2e-3 * vol.abs().cbrt().clamp(0.2, 1.0);
    let mesh = catch_unwind(AssertUnwindSafe(|| mesh::tessellate(body, chord, tol))).map_err(|_| "mesh panics".to_string())?.map_err(|e| key(&format!("{e:?}")))?;
    let tri = triangles(&mesh); let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]); for p in tri.iter().flatten() { for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() { lo[i] = lo[i].min(x); hi[i] = hi[i].max(x); } }
    for i in 0..3 { lo[i] -= 0.3; hi[i] += 0.3; }
    let (mut seen, mut bad, mut first) = (0, 0, String::new());
    for i in 0..(2_000_000 / tri.len().max(1)).clamp(300, 2000) { let p = if i % 2 == 0 { Point3::new(rng.r(lo[0], hi[0]), rng.r(lo[1], hi[1]), rng.r(lo[2], hi[2])) } else { let t = tri[rng.n(tri.len())]; t[0] + (t[1] - t[0]) * rng.r(0.0, 0.6) + (t[2] - t[0]) * rng.r(0.0, 0.4) + rng.dir() * (chord * rng.r(3.0, 14.0)) };
        if s.gap(p) < 2.0 * chord { continue; } seen += 1; let (k, w) = (winding(&tri, p), s.inside(p)); if (k - if w { 1.0 } else { 0.0 }).abs() > 0.2 { bad += 1; first = format!("{p:?} winding {k} want {w}"); } }
    Ok((seen, (bad > 0).then(|| format!("{bad} of {seen}: {first}"))))
}
fn along(loops: &[L], v: [f64; 3], m: geom_core::RigidMotion<f64>, tol: Tol) -> Option<AtRestBody<f64>> {
    let l = loops.iter().map(|lp| bulge_loop(lp.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())).collect();
    let pr = Profile::new(SketchPlane::from_frame(m), l).validate(tol).ok()?;
    let w = m.transform_vec(Vec3::new(v[0], v[1], v[2]));
    let b = sweep::extrude(&pr, sweep::Extrusion::Vector(w), tol).ok()?; topo::take::<f64>(&std::sync::Arc::new(b.body), tol).ok().map(|b| (*b).clone())
}
fn motion(rng: &mut Rng, o: Vec3<f64>, tol: Tol) -> geom_core::RigidMotion<f64> {
    let d = rng.dir(); let u = geom_core::UnitVec3::new(d, geom_core::test_support::StandIn::Reading, geom_core::Band::linear(tol).unwrap()).unwrap();
    geom_core::RigidMotion::rotation_then_translation(u, rng.r(-1.5, 1.5), o).unwrap()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (mode, seed, secs) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let tol = Tol::witness(); let eps = tol.eps(); let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut note = |k: String, w: String| { let e = tally.entry(k).or_insert((0, w)); e.0 += 1; };
    let all = shapes(); let mut pose = 0u64; let mut points = 0;
    let still = geom_core::RigidMotion::<f64>::identity();
    let count = std::env::var("COUNT").map_or(u64::MAX, |c| c.parse().unwrap());
    while std::time::Instant::now() < until && pose < count {
        pose += 1; let id = seed * 1_000_000 + pose; let rng = &mut Rng::new(id);
        let (name, loops) = &all[rng.n(all.len())];
        let lean: f64 = rng.r(5.0, 75.0); let z = rng.r(0.5, 2.5); let m = lean.to_radians().tan() * z; let az = rng.r(0.0, 6.2831); let v = [m * az.cos(), m * az.sin(), z];
        let Some(post) = along(loops, v, still, tol) else { note("post unbuilt".into(), format!("{id}")); continue };
        let pr = Prism { segs: segs(loops), v }; let sa = Solid::Pr(pr.clone(), still);
        match mode {
            "curved" => {
                // A tool with round or oval walls, posed so that they come near, touch, cross, hold or lie inside the post.
                let (tn, tl) = &all[rng.n(all.len())]; let k = rng.r(0.05, 0.9); let tl: Vec<L> = tl.iter().map(|l| l.iter().map(|&(x, y, b)| (k * x, k * y, b)).collect()).collect();
                let len = rng.r(0.05, 2.5); let tv = if rng.n(3) == 0 { let a = rng.r(0.0, 6.28); let t = rng.r(0.1, 2.0); [t * len * a.cos(), t * len * a.sin(), len] } else { [0.0, 0.0, len] };
                let at = Vec3::new(rng.r(-1.6, 1.6) + 0.5 * v[0], rng.r(-1.6, 1.6) + 0.5 * v[1], rng.r(-0.3, 1.2) * z);
                let tm = if rng.n(3) == 0 { geom_core::RigidMotion::translation(if rng.n(2) == 0 { Vec3::new(at.x, at.y, [0.0, z][rng.n(2)]) } else { at }).unwrap() } else { motion(rng, at, tol) };
                let Some(t) = along(&tl, tv, tm, tol) else { note("tool unbuilt".into(), format!("{id}")); continue };
                let sb = Solid::Pr(Prism { segs: segs(&tl), v: tv }, tm); let what = format!("#{id} {name} v={v:?} tool {tn} x{k:.3} v={tv:?} at {at:?}");
                let (Some(mp), Some(mt)) = (mass(&post, tol), mass(&t, tol)) else { continue };
                let mut vol = [None; 4];
                for op in 0..4 { let w = || format!("{what} {}", OPS[op]);
                    match catch_unwind(AssertUnwindSafe(|| combine(op, &post, &t, tol))) { Err(_) => note("PANIC".into(), w()), Ok(Err(e)) => note(format!("refuses {}", key(&format!("{e:?}")).chars().take(40).collect::<String>()), format!("{} {}", w(), short(&format!("{e:?}"), 300))),
                        Ok(Ok(BooleanResult::Empty)) => { vol[op] = Some(0.0); note("empty".into(), String::new()) }
                        Ok(Ok(BooleanResult::Body(b))) => { vol[op] = mass(&b.body, tol).map(|m| m.0); match members(&b.body, &Solid::Op(op, Box::new(sa.clone()), Box::new(sb.clone())), tol, rng) { Ok((n, None)) => { points += n; note(format!("right {}", OPS[op]), String::new()) } Ok((_, Some(b))) => note("WRONG MEMBERSHIP".into(), format!("{} {b}", w())), Err(e) => note(format!("unread {e}"), w()) } } } }
                if let [Some(u), Some(i), Some(x), Some(y)] = vol { let s = 1e-7 * (1.0 + mp.0 + mt.0) + 100.0 * eps * (mp.1 + mt.1); for (n, d) in [("union", u + i - mp.0 - mt.0), ("post", x + i - mp.0), ("tool", y + i - mt.0)] { if d.abs() > s { note(format!("LAW {n}"), format!("{what} off by {d:e}")); } } if i == 0.0 && sample_shared(&sa, &sb, &corners_of(&post), rng) { note("WRONG: they share points and the meet is empty".into(), what.clone()); } }
            }
            "round" => {
                // Discs, holed plates and bases about a leaned post, the rim nearest the wall's
                // level circle held at a clearance: a level slice of the post is its sketch, moved.
                let zoo = ["disc", "lens", "obround", "ring", "disc-3"]; let (name, loops) = loop { let s = &all[rng.n(all.len())]; if zoo.contains(&s.0) { break s; } }; let slender = rng.n(4) == 0; let lean: f64 = if slender { rng.r(75.0, 85.0) } else { rng.r(5.0, 65.0) }; let z = rng.r(0.8, 2.5); let m = lean.to_radians().tan() * z; let v = [m * az.cos(), m * az.sin(), z];
                let Some(post) = along(loops, v, still, tol) else { note("post unbuilt".into(), format!("{id}")); continue }; let pr = Prism { segs: segs(loops), v }; let sa = Solid::Pr(pr.clone(), still);
                let gap = [0.6, 0.2, 0.05, 1e-3, 1e-5, 30.0 * eps, 3.0 * eps, 0.3 * eps, 0.0, -0.3 * eps, -30.0 * eps, -1e-3, -0.1][rng.n(13)]; let kind = ["disc beside", "hole round", "hole beside", "base under", "base on top", "through a round plate", "pin inside", "disc on its side"][rng.n(8)];
                let circle = |x: f64, y: f64, r: f64| -> L { vec![(x + r, y, 1.0), (x - r, y, 1.0)] }; let big = 6.0 + m; let slab: L = vec![(-big, -big, 0.0), (big, -big, 0.0), (big, big, 0.0), (-big, big, 0.0)];
                // The post's own unit circle about the origin at height h stands moved by k v.
                let (h0, th) = (rng.r(0.15, 0.5) * z, rng.r(0.05, 0.4) * z); let phi = rng.r(0.0, 6.2831); let r = rng.r(0.2, 1.5);
                // How far the slice moves over the tool's height; the clearance is held at the nearer face.
                let k = if (m * (phi - az).cos()) > 0.0 { (h0 + th) / z } else { h0 / z }; let (ox, oy) = (k * v[0], k * v[1]);
                let (tl, lo, hi): (Vec<L>, f64, f64) = match kind {
                    "disc beside" => (vec![circle(ox + (1.0 + r + gap) * phi.cos(), oy + (1.0 + r + gap) * phi.sin(), r)], h0, h0 + th),
                    "hole round" => { let mid = (h0 + 0.5 * th) / z; let rr = 1.0 + 0.5 * th / z * m + gap; (vec![slab.clone(), circle(mid * v[0], mid * v[1], rr)], h0, h0 + th) }
                    "hole beside" => (vec![slab.clone(), circle(ox + (1.0 + r + gap) * phi.cos(), oy + (1.0 + r + gap) * phi.sin(), r)], h0, h0 + th),
                    "base under" => (vec![circle(0.1 * phi.cos(), 0.1 * phi.sin(), 1.1 + gap + if rng.n(2) == 0 { 1.0 } else { 0.0 })], -rng.r(0.1, 3.0), if rng.n(2) == 0 { 0.0 } else { 0.1 * z }),
                    "base on top" => (vec![circle(v[0], v[1], 1.0 + gap + if rng.n(2) == 0 { 1.0 } else { 0.0 })], z, z + rng.r(0.1, 2.0)),
                    "through a round plate" => { let mid = (h0 + 0.5 * th) / z; (vec![circle(mid * v[0], mid * v[1], 1.0 + 0.5 * th / z * m + gap)], h0, h0 + th) }
                    "pin inside" => { let mid = (h0 + 0.5 * th) / z; (vec![circle(mid * v[0], mid * v[1], (0.5 * rng.r(0.2, 1.0) - gap.max(0.0) * 0.2).max(0.02))], h0, h0 + th) }
                    _ => (vec![circle(0.0, 0.0, r)], 0.0, th) };
                let tm = if kind == "disc on its side" { let out = Vec3::new(phi.cos(), phi.sin(), 0.0); let mid = 0.5; let o = Vec3::new(mid * v[0], mid * v[1], mid * z) + out * (1.0 + r + 0.5 + gap); let u = geom_core::UnitVec3::new(out, geom_core::test_support::StandIn::Reading, geom_core::Band::linear(tol).unwrap()).unwrap(); geom_core::RigidMotion::rotation_then_translation(u, rng.r(1.2, 1.6), o).unwrap() } else { geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, lo)).unwrap() };
                let tv = [0.0, 0.0, hi - lo]; let Some(t) = along(&tl, tv, tm, tol) else { note("tool unbuilt".into(), format!("{id}")); continue }; let sb = Solid::Pr(Prism { segs: segs(&tl), v: tv }, tm); let bucket = if gap > 1e-2 { "clear" } else if gap > 100.0 * eps { "near" } else if gap.abs() <= 100.0 * eps { "touching" } else { "crossing" };
                let what = format!("#{id} {name} lean {lean:.1} v={v:?} {kind} gap {gap:e} r {r} at {h0}+{th} tool {tl:?} from {lo} to {hi}"); let (Some(mp), Some(mt)) = (mass(&post, tol), mass(&t, tol)) else { continue }; let mut vol = [None; 4];
                let boxed = std::env::var("BOXED").is_ok().then(|| { let l: Vec<_> = tl.iter().map(|lp| bulge_loop(lp.iter().map(|&(x, y, b)| (Point2::new(<Interval as geom_core::Real>::from_f64(x), <Interval as geom_core::Real>::from_f64(y)), <Interval as geom_core::Real>::from_f64(b))).collect())).collect(); (kind != "disc on its side").then(|| catch_unwind(AssertUnwindSafe(|| { let i = <Interval as geom_core::Real>::from_f64; let p = Profile::new(SketchPlane::xy_at(Point3::new(i(0.0), i(0.0), i(lo))), l).validate(tol).unwrap(); let t = topo::take::<Interval>(&std::sync::Arc::new(sweep::extrude(&p, sweep::Extrusion::Vector(Vec3::new(i(0.0), i(0.0), i(hi - lo))), tol).unwrap().body), tol).unwrap(); let [w, _] = twins::<Interval>(&profile_of(loops, tol), v, tol); (w, t) })).ok()).flatten() }).flatten();
                for op in 0..4 { let w = || format!("{what} {}", OPS[op]); let got = catch_unwind(AssertUnwindSafe(|| combine(op, &post, &t, tol)));
                    let tag = match &got { Err(_) => "PANIC", Ok(Err(_)) => "refuses", _ => "builds" }; note(format!("[{bucket}] {kind}: {tag}"), String::new());
                    match got { Err(_) => note("PANIC".into(), w()), Ok(Err(e)) => note(format!("refuses {}", key(&format!("{e:?}")).chars().take(60).collect::<String>()), format!("{} {}", w(), short(&format!("{e:?}"), 300))),
                        Ok(Ok(BooleanResult::Empty)) => vol[op] = Some(0.0),
                        Ok(Ok(BooleanResult::Body(b))) => { vol[op] = mass(&b.body, tol).map(|m| m.0); match members(&b.body, &Solid::Op(op, Box::new(sa.clone()), Box::new(sb.clone())), tol, rng) { Ok((n, None)) => { points += n; note(format!("right {}", OPS[op]), String::new()) } Ok((_, Some(b))) => note("WRONG MEMBERSHIP".into(), format!("{} {b}", w())), Err(e) => note(format!("unread {e}"), w()) } } }
                    if let Some((wp, wt)) = &boxed { let (wp, wt): (&AtRestBody<Interval>, &AtRestBody<Interval>) = (wp, wt); let g = catch_unwind(AssertUnwindSafe(|| match op { 0 => topo::union(wp, wt, tol), 1 => topo::intersect(wp, wt, tol), 2 => topo::subtract(wp, wt, tol), _ => topo::subtract(wt, wp, tol) })); use geom_core::test_support::RawEnds as _;
                        match (g, vol[op]) { (Err(_), _) => note("boxed PANIC".into(), w()), (Ok(Err(_)), Some(_)) => note("boxed refuses, f64 builds".into(), w()), (Ok(Err(_)), None) => note("boxed refuses too".into(), String::new()), (Ok(Ok(_)), None) => note("boxed builds, f64 refuses".into(), w()), (Ok(Ok(BooleanResult::Empty)), Some(x)) => if x > 1e-7 { note("boxed WRONG: EMPTY".into(), w()) } else { note("boxed right".into(), String::new()) }, (Ok(Ok(BooleanResult::Body(b))), Some(x)) => match topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol)) { Err(_) => note("boxed no mass".into(), w()), Ok(m) => { let e = m.enclosure; let p = e.volume_pad + 1e-9; if x < e.volume.lo() - p || x > e.volume.hi() + p { note("boxed WRONG VOLUME".into(), format!("{} {x} {:?}", w(), e.volume)) } else { note("boxed right".into(), String::new()) } } } } }
                }
                let s = 1e-7 * (1.0 + mp.0 + mt.0) + 100.0 * eps * (mp.1 + mt.1); for (n, i, j, w) in [("union", 0, 1, mp.0 + mt.0), ("post", 2, 1, mp.0), ("tool", 3, 1, mt.0)] { if let (Some(x), Some(y)) = (vol[i], vol[j]) { if (x + y - w).abs() > s { note(format!("LAW {n}"), format!("{what} off by {:e}", x + y - w)); } } }
                if vol[1] == Some(0.0) && sample_shared(&sa, &sb, &corners_of(&post), rng) { note("WRONG: they share points and the meet is empty".into(), what.clone()); }
            }
            "turned" => {
                // A ball, a cone, a ring, a rod standing or lying about a leaned wall or in a leaned bore, at any clearance either side of none.
                let circle = |r: f64| -> L { vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)] }; let slab: L = vec![(-4.0, -4.0, 0.0), (4.0, -4.0, 0.0), (4.0, 4.0, 0.0), (-4.0, 4.0, 0.0)];
                let bore = rng.n(2) == 0; // The section, an arc of it by its centre, radius and middle, and half its turn.
                let part = std::env::var("SLOT").is_ok(); let q = 0.5f64.sqrt(); let (c15, s15) = (15f64.to_radians().cos(), 15f64.to_radians().sin());
                let (shape, ac, ar, am, ah): (L, [f64; 2], f64, f64, f64) = if !part { (circle(1.0), [0.0; 2], 1.0, 0.0, 3.1415926) } else { match rng.n(5) { 0 | 1 => { let e = [1.0, -1.0][rng.n(2)]; (vec![(-1.0, -0.5, 0.0), (1.0, -0.5, 1.0), (1.0, 0.5, 0.0), (-1.0, 0.5, 1.0)], [e, 0.0], 0.5, if e > 0.0 { 0.0 } else { std::f64::consts::PI }, 1.5707963267948966) } 2 => (vec![(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)], [0.0; 2], 1.0, 0.0, 1.5707963267948966), 3 => (vec![(c15, s15, 82.5f64.to_radians().tan()), (c15, -s15, 0.0)], [0.0; 2], 1.0, std::f64::consts::PI, 165f64.to_radians()), _ => (vec![(0.0, -q, 22.5f64.to_radians().tan()), (0.0, q, 22.5f64.to_radians().tan())], [-q, 0.0], 1.0, 0.0, std::f64::consts::FRAC_PI_4) } };
                let loops = if bore { vec![slab, shape] } else { vec![shape] }; let lean: f64 = rng.r(3.0, 70.0); let m = lean.to_radians().tan() * z; let v = [m * az.cos(), m * az.sin(), z]; let vv = Vec3::new(v[0], v[1], v[2]);
                let Some(post) = along(&loops, v, still, tol) else { note("post unbuilt".into(), format!("{id}")); continue }; let sa = Solid::Pr(Prism { segs: segs(&loops), v }, still);
                let kind = { let ks = ["ball", "cone", "ring", "rod standing", "rod lying", "rod along"]; let k = rng.n(6); std::env::var("KIND").map_or(ks[k], |x| ks[x.parse::<usize>().unwrap()]) }; let h = rng.r(0.0, 1.0); let phi = if part { am + ah * [rng.r(-1.0, 1.0), 1.0, -1.0, [1.0, -1.0][rng.n(2)] + rng.r(-0.1, 0.1), 0.0][rng.n(5)] } else { rng.r(0.0, 6.2831) }; let out = Vec3::new(phi.cos(), phi.sin(), 0.0); let r = rng.r(0.1, 0.45);
                let at = Point3::new(ac[0], ac[1], 0.0) + vv * h + out * (ar + [r, -r][rng.n(2)] + [0.0, 0.3 * eps, 30.0 * eps, -30.0 * eps, 1e-4, -1e-4, 0.02, -0.02, 0.2, -0.2, rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)][rng.n(12)]);
                let fin = |b: topo::Body<f64>| catch_unwind(AssertUnwindSafe(|| topo::test_support::finished("t", b, tol))).ok();
                let turned = |l: Vec<(f64, f64, f64)>| { let b = sweep::test_support::revolved_about_y(l.into_iter().map(|(x, y, b)| (Point2::new(x, y), b)).collect(), sweep::Revolution::Full, tol); let x = geom_core::UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)); let up = geom_core::RigidMotion::rotation_then_translation(x, std::f64::consts::FRAC_PI_2, at - Point3::origin()).unwrap(); fin(topo::transform_rigid(&b, &up).unwrap()) };
                let rod = |w: Vec3<f64>, c: Point3<f64>, l: f64, rng: &mut Rng| { let _ = rng; let u = w.cross(if w.x.abs() < 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) }).normalize(); let w3 = geom_core::UnitVec3::along(w); let f = geom_core::RigidMotion::from_aim_and_reference(c, w3, u, geom_core::test_support::StandIn::Reading, geom_core::Band::linear(tol).unwrap()).ok()?; along(&[vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)]], [0.0, 0.0, l], f, tol) };
                let l = rng.r(0.05, 3.0);
                let built = catch_unwind(AssertUnwindSafe(|| match kind {
                    "ball" => (fin(sweep::test_support::ball_poled_z(r, at - Point3::origin(), tol)), Solid::Ball(at, r)),
                    "cone" => { let r1 = r * rng.r(0.2, 0.9); let hh = rng.r(0.1, 1.5); (turned(vec![(0.0, 0.0, 0.0), (r, 0.0, 0.0), (r1, hh, 0.0), (0.0, hh, 0.0)]), Solid::Cone(at, r, r1, hh)) }
                    "ring" => { let big = r + rng.r(0.05, 1.8); (turned(vec![(big + r * 0.9, 0.0, 1.0), (big - r * 0.9, 0.0, 1.0)]), Solid::Ring(at, big, 0.9 * r)) }
                    "rod standing" => { let w = Vec3::new(0.0, 0.0, 1.0); let c = at - w * (l * rng.u()); (rod(w, c, l, rng), Solid::Rod(c, w, r, l)) }
                    "rod lying" => { let a = [phi, phi + 1.5707963267948966, az, rng.r(0.0, 6.28)][rng.n(4)]; let w = Vec3::new(a.cos(), a.sin(), 0.0); let c = at - w * (l * rng.u()); (rod(w, c, l, rng), Solid::Rod(c, w, r, l)) }
                    _ => { let w = vv.normalize(); let c = at - w * (l * rng.u()); (rod(w, c, l, rng), Solid::Rod(c, w, r, l)) } }));
                let Ok((Some(t), sb)) = built else { note(format!("tool unbuilt {kind}"), format!("{id}")); continue };
                let mv = if rng.n(2) == 0 || std::env::var("MOVED").is_ok() { let o = rng.dir(); Some(motion(rng, o, tol)) } else { None };
                let (post, t, sa, sb) = match mv { None => (post, t, sa, sb), Some(m) => { let go = |b: &AtRestBody<f64>| fin(topo::transform_rigid(b, &m).unwrap()); let (Some(p), Some(q)) = (go(&post), go(&t)) else { note("moved unbuilt".into(), format!("{id}")); continue }; (p, q, Solid::Moved(Box::new(sa), m), Solid::Moved(Box::new(sb), m)) } };
                let what = format!("#{id} {} {loops:?} lean {lean:.1} v={v:?} {kind} r {r} at {at:?} moved {} {sb:?}", if bore { "bore" } else { "post" }, mv.is_some()); let (Some(mp), Some(mt)) = (mass(&post, tol), mass(&t, tol)) else { note(format!("no mass {kind}"), what); continue }; let mut vol = [None; 4];
                for op in 0..4 { let w = || format!("{what} {}", OPS[op]); let got = catch_unwind(AssertUnwindSafe(|| combine(op, &post, &t, tol))); let tag = match &got { Err(_) => "PANIC", Ok(Err(_)) => "refuses", _ => "builds" }; note(format!("[{kind}] {tag}"), String::new());
                    match got { Err(_) => note("PANIC".into(), w()), Ok(Err(e)) => note(format!("refuses {}", key(&format!("{e:?}")).chars().take(60).collect::<String>()), format!("{} {}", w(), short(&format!("{e:?}"), 300))), Ok(Ok(BooleanResult::Empty)) => vol[op] = Some(0.0),
                        Ok(Ok(BooleanResult::Body(b))) => { vol[op] = mass(&b.body, tol).map(|m| m.0); match members(&b.body, &Solid::Op(op, Box::new(sa.clone()), Box::new(sb.clone())), tol, rng) { Ok((n, None)) => { points += n; note(format!("right {}", OPS[op]), String::new()) } Ok((_, Some(b))) => note("WRONG MEMBERSHIP".into(), format!("{} {b}", w())), Err(e) => note(format!("unread {e}"), w()) } } } }
                let s = 1e-7 * (1.0 + mp.0 + mt.0) + 100.0 * eps * (mp.1 + mt.1); for (n, i, j, w) in [("union", 0, 1, mp.0 + mt.0), ("post", 2, 1, mp.0), ("tool", 3, 1, mt.0)] { if let (Some(x), Some(y)) = (vol[i], vol[j]) { if (x + y - w).abs() > s { note(format!("LAW {n}"), format!("{what} off by {:e}", x + y - w)); } } }
                if vol.iter().any(Option::is_some) && matches!(kind, "ball" | "ring") { let own = |p: Point3<f64>| sa.inside(p); let _ = own; }
                if vol[1] == Some(0.0) && sample_shared(&sa, &sb, &corners_of(&t), rng) { note("WRONG: they share points and the meet is empty".into(), what.clone()); }
            }
            "hunt" => {
                // A rod lying square to the lean, let into the wall a little, the pair turned by many rigid motions.
                let circle = |r: f64| -> L { vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)] }; let m = rng.r(0.2, 1.2) * z; let v = [m * az.cos(), m * az.sin(), z]; let loops = vec![circle(1.0)]; let Some(post) = along(&loops, v, still, tol) else { continue };
                let thin = false; let r = if thin { rng.r(0.3, 3.0) } else { rng.r(0.1, 0.8) }; let l = if thin { (rng.r(0.003f64.ln(), 0.3f64.ln())).exp() } else { rng.r(1.0, 3.0) }; let lean = m / z; let ax = Vec3::new(v[0], v[1], v[2]).normalize(); let u = Vec3::new(-az.sin(), az.cos(), 0.0); let v2 = ax.cross(u); let b = 1.0 / (1.0 + lean * lean).sqrt();
                // The contact's normal at a middle of a piece of the turn, from the section's axes; the rod level and square to it.
                let th = std::f64::consts::FRAC_PI_4 * [1.0, 3.0, 5.0, 7.0, 0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5][rng.n(12)]; let (cc, ss) = (th.cos(), th.sin()); let hh = (cc * cc + b * b * ss * ss).sqrt(); let n = u * cc + v2 * ss;
                let depth = rng.r(0.005, 0.08); let at = Point3::origin() + Vec3::new(v[0], v[1], v[2]) * rng.r(0.3, 0.7) + u * (cc / hh) + v2 * (b * b * ss / hh) + n * (r - depth); let w = Vec3::new(0.0, 0.0, 1.0).cross(n).normalize(); let c = at - w * (0.5 * l);
                let f = geom_core::RigidMotion::from_aim_and_reference(c, geom_core::UnitVec3::along(w), Vec3::new(0.0, 0.0, 1.0), geom_core::test_support::StandIn::Reading, geom_core::Band::linear(tol).unwrap()).unwrap(); let Some(t) = along(&[circle(r)], [0.0, 0.0, l], f, tol) else { continue };
                let (sa, sb) = (Solid::Pr(Prism { segs: segs(&loops), v }, still), Solid::Rod(c, w, r, l));
                for _ in 0..40 { pose += 1; let mv = motion(rng, Vec3::new(0.0, 0.0, 0.0), tol); let go = |b: &AtRestBody<f64>| topo::test_support::finished("t", topo::transform_rigid(b, &mv).unwrap(), tol); let (p, q) = (go(&post), go(&t));
                    let got = catch_unwind(AssertUnwindSafe(|| topo::intersect(&p, &q, tol)));
                    match got { Ok(Err(e)) => note(format!("refuses {}", key(&format!("{e:?}")).chars().take(40).collect::<String>()), String::new()), Err(_) => note("PANIC".into(), format!("{id}")),
                        Ok(Ok(_)) => { let (na, nb) = (Solid::Moved(Box::new(sa.clone()), mv), Solid::Moved(Box::new(sb.clone()), mv)); let (mp, mt) = (mass(&p, tol).unwrap(), mass(&q, tol).unwrap());
                            for op in 0..4 { let what = format!("#{id} v={v:?} rod r {r} length {l} from {c:?} along {w:?} let in {depth} motion {mv:?} {} (post {} rod {})", OPS[op], mp.0, mt.0); match catch_unwind(AssertUnwindSafe(|| combine(op, &p, &q, tol))) { Err(_) => note(format!("LET IN then PANIC {}", OPS[op]), what), Ok(Err(e)) => note(format!("LET IN then refuses {} {}", OPS[op], key(&format!("{e:?}"))), what), Ok(Ok(BooleanResult::Empty)) => note(format!("LET IN: EMPTY {}", OPS[op]), format!("{what} shares {}", sample_shared(&na, &nb, &corners_of(&q), rng))),
                                Ok(Ok(BooleanResult::Body(b))) => { let vol = mass(&b.body, tol).map(|m| m.0); match members(&b.body, &Solid::Op(op, Box::new(na.clone()), Box::new(nb.clone())), tol, rng) { Ok((_, None)) => note(format!("LET IN right {}", OPS[op]), format!("{what} vol {vol:?}")), Ok((_, Some(b))) => note(format!("LET IN: WRONG BODY {}", OPS[op]), format!("{what} vol {vol:?} {b}")), Err(e) => note(format!("unread {e}"), what) } } } } } } }
            }
            "chain" => {
                let (mut body, mut solid, mut trail) = (post, sa, format!("#{id} {name} v={v:?}"));
                for _ in 0..4 { let kind = rng.n(10); let h = tool(kind, &pr, &body, rng, eps); let Ok(t) = catch_unwind(AssertUnwindSafe(|| body_of_planes(&h, [(-130.0, 130.0); 3], tol))) else { continue }; let op = [0, 1, 2, 2, 0][rng.n(5)]; trail += &format!(" | {} {}", OPS[op], KINDS[kind]);
                    let got = match catch_unwind(AssertUnwindSafe(|| combine(op, &body, &t, tol))) { Err(_) => { note("PANIC".into(), trail.clone()); break } Ok(Err(e)) => { note(format!("refuses {}", key(&format!("{e:?}")).chars().take(60).collect::<String>()), format!("{trail} {}", short(&format!("{e:?}"), 300))); break } Ok(Ok(BooleanResult::Empty)) => { note("empty".into(), trail.clone()); break } Ok(Ok(BooleanResult::Body(b))) => b.body };
                    let want = [0, 1, 2, 3].map(|o| if o == op { mass(&got, tol).map(|m| m.0) } else { None })[op]; let next = Solid::Op(op, Box::new(solid.clone()), Box::new(Solid::Pl(h)));
                    match members(&got, &next, tol, rng) { Ok((n, None)) => { points += n; note(format!("right after {}", trail.matches('|').count()), String::new()) } Ok((_, Some(b))) => { note("WRONG MEMBERSHIP".into(), format!("{trail} {b} vol {want:?}")); break } Err(e) => { note(format!("unread {e}"), trail.clone()); break } }
                    body = got; solid = next; }
            }
            _ => {
                // The enclosure scalar: a box of the f64 pose, its verdict against the f64 one's and the closed form.
                let c = Point3::new(0.5 * v[0] + rng.r(-1.0, 1.0), 0.5 * v[1] + rng.r(-0.8, 0.8), 0.5 * z); let s = [rng.r(0.1, 2.0), rng.r(0.1, 2.0), rng.r(0.05, 1.5)];
                let rs = [(c.x - s[0], c.x + s[0] * rng.r(0.2, 1.0)), (c.y - s[1], c.y + s[1] * rng.r(0.2, 1.0)), (c.z - s[2], c.z + s[2])];
                let Ok([wide_arc, _]) = catch_unwind(|| twins::<Interval>(&profile_of(loops, tol), v, tol)) else { note("post unbuilt at Interval".into(), String::new()); continue }; let wide = &*wide_arc;
                let bx = topo::test_support::finished("t", sweep::test_support::brick::<Interval>(rs[0], rs[1], rs[2], tol), tol); let sm = topo::test_support::finished("t", sweep::test_support::brick::<f64>(rs[0], rs[1], rs[2], tol), tol);
                let h: Vec<HalfSpace> = (0..3).flat_map(|i| { let e = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][i]; let o = Point3::origin(); [hs(o + e * rs[i].0, e * -1.0), hs(o + e * rs[i].1, e)] }).collect(); let cs = corners_of(&sm); let shared = exact(&pr, &h, &cs); let whole = exact(&pr, &[], &[]); let vt: f64 = rs.iter().map(|r| r.1 - r.0).product();
                for op in 0..4 { let want = [whole + vt - shared, shared, whole - shared, vt - shared][op]; let w = || format!("#{id} {name} v={v:?} box {rs:?} {}", OPS[op]);
                    let got = catch_unwind(AssertUnwindSafe(|| match op { 0 => topo::union(wide, &bx, tol), 1 => topo::intersect(wide, &bx, tol), 2 => topo::subtract(wide, &bx, tol), _ => topo::subtract(&bx, wide, tol) }));
                    match got { Err(_) => note("PANIC".into(), w()), Ok(Err(e)) => { let f = combine(op, &post, &sm, tol).is_ok(); note(format!("refuses, f64 builds {f}: {}", key(&format!("{e:?}")).chars().take(60).collect::<String>()), w()) } Ok(Ok(BooleanResult::Empty)) => if want.abs() > 1e-7 { note("WRONG: EMPTY".into(), format!("{} {want}", w())) } else { note("empty, right".into(), String::new()) },
                        Ok(Ok(BooleanResult::Body(b))) => match topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol)) { Err(_) => note("no mass".into(), w()), Ok(m) => { let e = m.enclosure; let (lo, hi) = { use geom_core::test_support::RawEnds as _; (e.volume.lo(), e.volume.hi()) }; let p = e.volume_pad + 1e-8; if want < lo - p || want > hi + p { note("WRONG VOLUME".into(), format!("{} {want} not in [{lo}, {hi}]", w())) } else { note("held".into(), String::new()); points += 1; } } } } }
            }
        }
    }
    println!("== {mode} seed {seed} eps {eps:e}: {pose} poses, {points} points"); let mut t: Vec<_> = tally.into_iter().collect(); t.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    for (k, (n, w)) in t { println!("{n:6} {k}\n         {}", short(&w, 2500)); }
}
fn corners_of(b: &AtRestBody<f64>) -> Vec<Point3<f64>> { b.vertex_points().map(|x| x.1).collect() }
/// Whether random points about the post show a place well inside both.
fn sample_shared(a: &Solid, b: &Solid, c: &[Point3<f64>], rng: &mut Rng) -> bool { let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]); for p in c { for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() { lo[i] = lo[i].min(x - 1.0); hi[i] = hi[i].max(x + 1.0); } } (0..20000).any(|_| { let p = Point3::new(rng.r(lo[0], hi[0]), rng.r(lo[1], hi[1]), rng.r(lo[2], hi[2])); a.inside(p) && b.inside(p) && a.gap(p) > 1e-3 && b.gap(p) > 1e-3 }) }
