//! Review probe: `meet` against a truth of its own, and boxes against members.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, dead_code)]
use super::{Hit, MeetFault, MeetingKind, Span, meet};
use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::fixture as fx;
use geom_core::{Band, Dual, Interval, Point3, Tol, UnitVec3, Vec3, k_stats::Bracket};
use std::sync::Arc;
use test_utils::fuzz::Rng;

#[derive(Clone, Debug)]
enum C {
    Line([f64; 6]),
    Conic([f64; 6]), // cx cy cz a b turn; circle where a == b
    Spiric([f64; 6]), // cx cy cz R r d
    Spline { deg: usize, knots: Vec<f64>, pts: Vec<[f64; 3]>, w: Vec<f64> },
}
#[derive(Clone, Debug)]
struct Side { c: C, span: (f64, f64), hot: Vec<f64> }
#[derive(Clone, Debug)]
struct Pose { a: Side, b: Side, fam: &'static str }
/// What moves: side (0/1), datum index (span ends are 1000, 1001).
type Mv = (usize, usize);

fn curve<T: StoresFoot>(c: &C, d: &dyn Fn(usize, f64) -> T) -> Curve3<T> {
    match c {
        C::Line(v) => {
            let g: Vec<T> = v.iter().enumerate().map(|(i, x)| d(i, *x)).collect();
            Curve3::line(Point3::new(g[0], g[1], g[2]), UnitVec3::squared(Vec3::new(g[3], g[4], g[5])))
        }
        C::Conic(v) => {
            let g: Vec<T> = v.iter().enumerate().map(|(i, x)| d(i, *x)).collect();
            let u = Vec3::new(fx::<T>(v[5].cos()), fx::<T>(v[5].sin()), T::zero());
            let c = Point3::new(g[0], g[1], g[2]);
            if v[3] == v[4] {
                Curve3::circle(c, Vec3::unit_z(), geom_core::Size::fixture(g[3]), u)
            } else {
                Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(c, Vec3::unit_z(), u),
                    geom_core::Size::fixture(g[3]), geom_core::Size::fixture(g[4])))
            }
        }
        C::Spiric(v) => {
            let g: Vec<T> = v.iter().enumerate().map(|(i, x)| d(i, *x)).collect();
            Curve3::Spiric {
                frame: geom::Frame::new(Point3::new(g[0], g[1], g[2] - fx::<T>(v[5])), Vec3::unit_x(), Vec3::unit_z()),
                ring: geom::RingTorus::fixture(g[3], g[4], Tol::witness()),
                offset: fx::<T>(v[5]),
            }
        }
        C::Spline { deg, knots, pts, w } => {
            let k = Knots::<f64>::from(KnotVector::clamped(knots.clone(), *deg).unwrap()).fixture_at(|x| fx::<T>(x));
            let p = pts.iter().enumerate().map(|(i, q)| Point3::new(d(3 * i, q[0]), d(3 * i + 1, q[1]), d(3 * i + 2, q[2]))).collect();
            Curve3::Nurbs(Arc::new(NurbsCurve3::new(k, p, w.iter().map(|x| fx::<T>(*x)).collect()).unwrap()))
        }
    }
}
fn build<T: StoresFoot>(s: &Side, side: usize, mv: Option<(Mv, T)>) -> (Curve3<T>, (T, T)) {
    let d = |i: usize, x: f64| match mv {
        Some(((sd, k), p)) if sd == side && k == i => fx::<T>(x) + p,
        _ => fx::<T>(x),
    };
    (curve(&s.c, &d), (d(1000, s.span.0), d(1001, s.span.1)))
}
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

/// A whole answer: kinds and sides of each meeting, in order; or the refusal's.
#[derive(Clone, Debug, PartialEq)]
struct Ans { ok: bool, pts: Vec<([u8; 3], [f64; 3])>, open: usize, fault: String }
fn ans<T: StoresFoot>(p: &Pose, flip: bool, mv: Option<(Mv, T)>, mid: &dyn Fn(T) -> f64) -> Ans {
    let ((ca, sa), (cb, sb)) = (build(&p.a, 0, mv), build(&p.b, 1, mv));
    let (a, b) = (Span::new(&ca, sa), Span::new(&cb, sb));
    let br = Bracket::open();
    let m = if flip { meet(&b, &a, band()) } else { meet(&a, &b, band()) };
    let open = br.finish().escalations.len();
    let hit = |h: &Hit<T>| match h { Hit::On { .. } => 0, Hit::End(super::SpanEnd::Start) => 1, Hit::End(super::SpanEnd::Stop) => 2 };
    let kind = |k: &MeetingKind<T>| match k { MeetingKind::Crossing => 0, MeetingKind::Touch { .. } => 1, MeetingKind::AtEnd => 2, MeetingKind::Along => 3, MeetingKind::Undecided => 4 };
    let of = |v: &[super::Meeting<T>]| v.iter().map(|m| {
        let (x, y) = if flip { (&m.on_b, &m.on_a) } else { (&m.on_a, &m.on_b) };
        ([kind(&m.kind), hit(x), hit(y)], [mid(m.point.x), mid(m.point.y), mid(m.point.z)])
    }).collect();
    match &m {
        Ok(m) => Ans { ok: true, pts: of(&m.points), open, fault: String::new() },
        Err(r) => Ans { ok: false, pts: of(&r.found), open, fault: fault(&r.fault) },
    }
}
fn fault(f: &MeetFault) -> String { format!("{f:?}").replace('\n', " ").chars().take(160).collect() }
fn at(p: &Pose, flip: bool) -> Ans { ans::<f64>(p, flip, None, &|x| x) }

fn var(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }

// ---------- generators ----------
fn clamped(rng: &mut Rng, deg: usize, n: usize) -> Vec<f64> {
    // n control points; interior knots, with full multiplicity (creases) sometimes
    let inner = n - deg - 1;
    let mut v: Vec<f64> = vec![0.0; deg + 1];
    let mut x = 0.0;
    let mut left = inner;
    let mut mid = Vec::new();
    while left > 0 {
        x += rng.range(0.2, 1.0);
        let m = if rng.below(3) == 0 { deg.min(left) } else { 1 };
        mid.extend(core::iter::repeat_n(x, m));
        left -= m;
    }
    let last = x + rng.range(0.2, 1.0);
    v.extend(mid);
    v.extend(core::iter::repeat_n(last, deg + 1));
    v
}
fn spline_through(rng: &mut Rng, e: f64, x: [f64; 2]) -> Side {
    let deg = 1 + rng.below(5);
    let n = deg + 1 + rng.below(6);
    let knots = clamped(rng, deg, n);
    let mut pts: Vec<[f64; 3]> = Vec::new();
    // Clustered nets: part of the control points sit within `s` of x.
    let s = rng.log_uniform(20.0 * e, 1e-1);
    let (c0, cn) = (rng.below(n), 1 + rng.below(n));
    for i in 0..n {
        let r = if i >= c0 && i < c0 + cn { s } else { 1.0 };
        pts.push([x[0] + r * rng.range(-1.0, 1.0), x[1] + r * rng.range(-1.0, 1.0), 0.0]);
    }
    if rng.below(4) == 0 { let k = rng.below(n); pts[k] = [x[0], x[1], 0.0]; }
    if rng.below(6) == 0 { pts[n - 1] = [pts[0][0] + rng.log_uniform(e, 1e-3), pts[0][1], 0.0]; }
    let w = (0..n).map(|_| if rng.below(2) == 0 { 1.0 } else { rng.log_uniform(0.2, 5.0) }).collect::<Vec<_>>();
    let w = if rng.below(2) == 0 { vec![1.0; n] } else { w };
    let span = (0.0, *knots.last().unwrap());
    let mut hot = knots.clone(); hot.dedup();
    Side { c: C::Spline { deg, knots, pts, w }, span, hot }
}
fn flat(mut c: C, hot: Vec<f64>, span: (f64, f64)) -> Side { if let C::Line(v) = &mut c { v[2] = 0.0; } Side { c, span, hot } }
/// A closed form through x at parameter t.
fn closed_through(rng: &mut Rng, x: [f64; 2], kind: usize, dir: f64) -> (C, f64) {
    match kind {
        0 => { let t = rng.range(-1.0, 1.0); (C::Line([x[0] - t * dir.cos(), x[1] - t * dir.sin(), 0.0, dir.cos(), dir.sin(), 0.0]), t) }
        1 | 2 => {
            let a = rng.log_uniform(0.3, 3.0);
            let b = if kind == 1 { a } else { a * rng.range(0.05, 0.95) };
            let t = rng.range(-3.0, 3.0);
            let own = (b * t.cos()).atan2(-a * t.sin());
            let turn = dir - own;
            let (px, py) = (a * t.cos(), b * t.sin());
            (C::Conic([x[0] - px * turn.cos() + py * turn.sin(), x[1] - px * turn.sin() - py * turn.cos(), 0.0, a, b, turn]), t)
        }
        _ => {
            let (r, d) = (rng.range(0.3, 1.0), rng.range(0.1, 0.9));
            let big = r + d + rng.log_uniform(0.05, 2.0);
            let t = rng.range(-3.0, 3.0);
            let c = C::Spiric([0.0, 0.0, 0.0, big, r, d]);
            let q = curve::<f64>(&c, &|_, x| x).eval(t);
            (C::Spiric([x[0] - q.x, x[1] - q.y, 0.0, big, r, d]), t)
        }
    }
}
fn draw(rng: &mut Rng, fam: usize, e: f64) -> Pose {
    let x = if rng.below(2) == 0 { [0.0, 0.0] } else { [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)] };
    match fam {
        // a clustered spline against a closed form, or another
        0 => {
            let b = spline_through(rng, e, x);
            let a = if rng.below(4) == 0 { spline_through(rng, e, x) } else {
                let k = rng.below(4);
                let dir = rng.range(-3.1, 3.1);
                let (c, t) = closed_through(rng, x, k, dir);
                let lo = if rng.below(2) == 0 { rng.log_uniform(e, 1.0) } else { 1.0 };
                let hi = if rng.below(2) == 0 { rng.log_uniform(e, 1.0) } else { 1.0 };
                flat(c, vec![t], (t - lo, t + hi))
            };
            Pose { a, b, fam: "cluster" }
        }
        // folds: a line/arc and a polyline (or degree 2/3 creased) folding back near it
        1 => {
            let kind = rng.below(4);
            let (c, t) = closed_through(rng, x, kind, 0.0);
            let a = flat(c.clone(), vec![t], (t, t + 1.0));
            // local frame of a at x
            let ca = curve::<f64>(&c, &|_, v| v);
            let tan = ca.ders1(t).1.normalize();
            let s = rng.log_uniform(8.0 * e, 1e4 * e);
            let lean = rng.log_uniform(1e-3, 1.0);
            let deg = 1 + rng.below(3);
            let h = rng.log_uniform(e, s);
            let q = |u: f64, v: f64| [x[0] + u * tan.x - v * tan.y, x[1] + u * tan.y + v * tan.x, 0.0];
            let mut verts = vec![q(0.0, 0.0), q(s * rng.range(0.1, 3.0), h * rng.range(0.5, 1.5)), q(s * rng.range(0.1, 3.0), -h * rng.range(0.5, 1.5)), q(0.01 + s, if rng.below(2) == 0 { lean } else { -lean })];
            if rng.below(2) == 0 { verts.push([x[0] + rng.range(-1.0, 1.0), x[1] + rng.range(-1.0, 1.0), 0.0]); }
            if rng.below(3) == 0 { verts.insert(2, q(s * rng.range(-3.0, 3.0), h * rng.range(-3.0, 3.0))); }
            let legs = verts.len() - 1;
            let mut pts = vec![verts[0]]; let mut knots = vec![0.0; deg + 1];
            for i in 0..legs {
                for k in 1..=deg {
                    let f = k as f64 / deg as f64;
                    let wob = if k < deg { h * 0.3 * rng.range(-1.0, 1.0) } else { 0.0 };
                    pts.push([verts[i][0] * (1.0 - f) + verts[i + 1][0] * f, verts[i][1] * (1.0 - f) + verts[i + 1][1] * f + wob, 0.0]);
                }
                knots.extend(core::iter::repeat_n((i + 1) as f64, deg));
            }
            knots.push(legs as f64);
            let n = pts.len();
            let w = if rng.below(3) == 0 { (0..n).map(|_| rng.log_uniform(0.3, 3.0)).collect() } else { vec![1.0; n] };
            let hot = (0..=legs).map(|k| k as f64).collect();
            Pose { a, b: Side { c: C::Spline { deg, knots, pts, w }, span: (0.0, legs as f64), hot }, fam: "fold" }
        }
        // near-tangent: a parabola/cubic by a line, arc or spiric, two or three crossings L apart
        2 => {
            let kind = rng.below(4);
            let l = rng.log_uniform(1e2 * e, 1e-1);
            let k = rng.log_uniform(1e-2, 10.0);
            let (c, t) = closed_through(rng, x, kind, 0.0);
            let ca = curve::<f64>(&c, &|_, v| v);
            let tan = ca.ders1(t).1.normalize();
            let lean = k * l;
            let deg = 2 + rng.below(3);
            let run = if rng.below(2) == 0 { 1.0 } else { 4.0 * l };
            let q = |u: f64, v: f64| [x[0] + u * tan.x - v * tan.y, x[1] + u * tan.y + v * tan.x, 0.0];
            let n = deg + 1;
            let pts: Vec<_> = (0..n).map(|i| { let u = run * (i as f64) / (deg as f64);
                // v = k u(u-l) in Bezier form
                let i2 = i as f64; let d = deg as f64;
                let v2 = run * run * i2 * (i2 - 1.0) / (d * (d - 1.0));
                q(u, k * v2 - lean * u) }).collect();
            let knots = [vec![0.0; n], vec![1.0; n]].concat();
            let lo = if rng.below(2) == 0 { 0.0 } else { rng.log_uniform(e, 0.3) };
            let hot = vec![0.0, (l / run).min(1.0), 1.0];
            Pose { a: flat(c, vec![t, t + l], (t - lo, t + 1.0)), b: Side { c: C::Spline { deg, knots, pts, w: vec![1.0; n] }, span: (0.0, 1.0), hot }, fam: "tangent" }
        }
        // zigzags: legs of a few bands about a line or an arc, then out
        4 => {
            let kind = rng.below(4);
            let (c, t) = closed_through(rng, x, kind, 0.0);
            let ca = curve::<f64>(&c, &|_, v| v);
            let tan = ca.ders1(t).1.normalize();
            let q = |u: f64, v: f64| [x[0] + u * tan.x - v * tan.y, x[1] + u * tan.y + v * tan.x, 0.0];
            let (mut u, mut v) = (0.0f64, 0.0f64);
            let mut verts = vec![q(0.0, 0.0)];
            for k in 0..2 + rng.below(4) {
                u += rng.log_uniform(3.0 * e, 200.0 * e) * if k > 0 && rng.below(2) == 0 { -1.0 } else { 1.0 };
                v = if rng.below(3) == 0 { -v.signum() * rng.log_uniform(2.0 * e, 100.0 * e) } else { v + rng.log_uniform(2.0 * e, 100.0 * e) * if rng.below(2) == 0 { 1.0 } else { -1.0 } };
                verts.push(q(u, v));
            }
            let lean = rng.log_uniform(1e-2, 1.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            verts.push(q(u + rng.range(0.1, 1.0), lean));
            let (cs, _) = (rng.below(2), 0);
            let a = flat(c, vec![t], (if cs == 0 { t } else { t - 0.5 }, t + 1.5));
            let deg = 1 + rng.below(3);
            Pose { a, b: polyline(&verts.iter().map(|q| [q[0], q[1], 0.0]).collect::<Vec<_>>(), deg), fam: "zigzag" }
        }
        // ends beside a crossing at a shallow angle, any closed form pair
        _ => {
            let (ka, kb) = (rng.below(4), rng.below(4));
            let d = rng.range(-3.0, 3.0);
            let (ca, ta) = closed_through(rng, x, ka, d);
            let sine = rng.log_uniform(1e-4, 1.0);
            let (cb, tb) = closed_through(rng, x, kb, d + sine);
            let end = |t: f64, r: &mut Rng| {
                let near = if r.below(2) == 0 { 0.0 } else { r.log_uniform(e, 1e4 * e) * if r.below(2) == 0 { 1.0 } else { -1.0 } };
                match r.below(3) { 0 => (t + near, t + 0.9), 1 => (t - 0.9, t + near), _ => (t - 0.7, t + 0.8) }
            };
            let (sa, sb) = (end(ta, rng), end(tb, rng));
            Pose { a: flat(ca, vec![ta], sa), b: flat(cb, vec![tb], sb), fam: "ends" }
        }
    }
}

// ---------- truth ----------
fn params(s: &Side, e: f64) -> Vec<f64> {
    let (t0, t1) = s.span;
    let mut v: Vec<f64> = (0..=240).map(|i| t0 + (t1 - t0) * i as f64 / 240.0).collect();
    for &h in s.hot.iter().chain([&t0, &t1]) {
        let mut d = e * 0.3;
        while d < (t1 - t0) { v.push(h + d); v.push(h - d); d *= 1.35; }
        v.push(h);
    }
    v.retain(|t| *t >= t0 && *t <= t1);
    v.sort_by(f64::total_cmp); v.dedup();
    v
}
struct Truth { cross: Vec<(Point3<f64>, f64, f64)>, near: Vec<(Point3<f64>, f64)>, far: Vec<Point3<f64>> }
/// The closest pair by projected Newton with halving, from (s, t).
fn closest(a: &Curve3<f64>, b: &Curve3<f64>, sa: (f64, f64), sb: (f64, f64), mut s: f64, mut t: f64) -> (f64, f64, f64) {
    let d = |s: f64, t: f64| (a.eval(s) - b.eval(t)).norm();
    let mut best = d(s, t);
    for _ in 0..60 {
        let ((pa, da), (pb, db)) = (a.ders1(s), b.ders1(t));
        let w = pb - pa;
        let (aa, bb, ab) = (da.dot(da), db.dot(db), da.dot(db));
        let det = aa * bb - ab * ab;
        let mut cand = vec![(w.dot(da) / aa, 0.0), (0.0, -w.dot(db) / bb)];
        if det > 1e-18 * aa * bb { cand.push(((w.dot(da) * bb - w.dot(db) * ab) / det, (w.dot(da) * ab - w.dot(db) * aa) / det)); }
        let mut any = false;
        for (ds, dt) in cand {
            let mut f = 1.0;
            for _ in 0..12 {
                let (u, v) = ((s + f * ds).clamp(sa.0, sa.1), (t + f * dt).clamp(sb.0, sb.1));
                let g = d(u, v);
                if g < best * (1.0 - 1e-9) { best = g; s = u; t = v; any = true; break; }
                f *= 0.5;
            }
        }
        if !any { break; }
    }
    (s, t, best)
}
fn truth(p: &Pose, e: f64) -> Truth {
    let (ca, cb) = (build::<f64>(&p.a, 0, None).0, build::<f64>(&p.b, 1, None).0);
    let (ta, tb) = (params(&p.a, e), params(&p.b, e));
    let pa: Vec<_> = ta.iter().map(|t| ca.eval(*t)).collect();
    let pb: Vec<_> = tb.iter().map(|t| cb.eval(*t)).collect();
    let mut out = Truth { cross: vec![], near: vec![], far: vec![] };
    let seg = |p: Point3<f64>, q: Point3<f64>, r: Point3<f64>| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let mut dist = vec![(f64::INFINITY, 0usize); pa.len()];
    for i in 0..pa.len() {
        for j in 0..pb.len() {
            let d = (pa[i].x - pb[j].x).hypot(pa[i].y - pb[j].y);
            if d < dist[i].0 { dist[i] = (d, j); }
            if i + 1 < pa.len() && j + 1 < pb.len() {
                let (p0, p1, q0, q1) = (pa[i], pa[i + 1], pb[j], pb[j + 1]);
                if p0.x.max(p1.x) < q0.x.min(q1.x) || q0.x.max(q1.x) < p0.x.min(p1.x) || p0.y.max(p1.y) < q0.y.min(q1.y) || q0.y.max(q1.y) < p0.y.min(p1.y) { continue; }
                let (s1, s2, s3, s4) = (seg(p0, p1, q0), seg(p0, p1, q1), seg(q0, q1, p0), seg(q0, q1, p1));
                if s1 * s2 < 0.0 && s3 * s4 < 0.0 {
                    let (f, g) = (s3 / (s3 - s4), s1 / (s1 - s2));
                    let (s, t, gap) = closest(&ca, &cb, (ta[i], ta[i + 1]), (tb[j], tb[j + 1]), ta[i] + f * (ta[i + 1] - ta[i]), tb[j] + g * (tb[j + 1] - tb[j]));
                    if gap < 1e-3 * e { let q = ca.eval(s); if !out.cross.iter().any(|c| (c.0 - q).norm() < e) { out.cross.push((q, s, t)); } }
                }
            }
        }
    }
    // near misses: local minima of A's samples' distance, polished within the neighbours
    for i in 0..pa.len() {
        let l = if i > 0 { dist[i - 1].0 } else { f64::INFINITY };
        let r = if i + 1 < pa.len() { dist[i + 1].0 } else { f64::INFINITY };
        if dist[i].0 <= l && dist[i].0 <= r && dist[i].0 < 1e-2 {
            let j = dist[i].1;
            let (s, t, g) = closest(&ca, &cb, (ta[i.saturating_sub(1)], ta[(i + 1).min(ta.len() - 1)]), p.b.span, ta[i], tb[j]);
            if g < 9.0 * e && g > 1.5 * e { out.near.push((ca.eval(s), g)); }
            let _ = t;
            // A true near miss: free of the neighbours it stays where it is.
            if out.near.last().is_some_and(|n| (n.0 - ca.eval(s)).norm() == 0.0) {
                let (_, _, free) = closest(&ca, &cb, p.a.span, p.b.span, s, t);
                let (l, r) = (s - (p.a.span.1 - p.a.span.0) * 1e-9, s + (p.a.span.1 - p.a.span.0) * 1e-9);
                let side = |u: f64| closest(&ca, &cb, (u.min(s), u.max(s)), p.b.span, u.clamp(p.a.span.0, p.a.span.1), t).2;
                if free < 0.95 * g || side(l) < g * (1.0 - 1e-6) || side(r) < g * (1.0 - 1e-6) { out.near.pop(); }
            }
        }
    }
    out
}
/// The most the first curve stands off the second between the parameters.
fn parts(p: &Pose, s0: f64, s1: f64) -> f64 {
    let (ca, cb) = (build::<f64>(&p.a, 0, None).0, build::<f64>(&p.b, 1, None).0);
    let tb = params(&p.b, 1e-9);
    (0..=40).map(|k| {
        let s = s0 + (s1 - s0) * k as f64 / 40.0;
        let q = ca.eval(s);
        let t = tb.iter().copied().min_by(|u, v| (cb.eval(*u) - q).norm().total_cmp(&(cb.eval(*v) - q).norm())).unwrap();
        let mut t = t; let mut g = (cb.eval(t) - q).norm();
        for _ in 0..30 { let (pb, db) = cb.ders1(t); let n = (t - (pb - q).dot(db) / db.dot(db)).clamp(p.b.span.0, p.b.span.1); let h = (cb.eval(n) - q).norm(); if h < g { g = h; t = n } else { break } }
        g
    }).fold(0.0, f64::max)
}
/// Nearest parameter on A's span of q.
fn param_of(p: &Pose, q: [f64; 3]) -> f64 {
    let ca = build::<f64>(&p.a, 0, None).0; let q = Point3::from_array(q);
    let ta = params(&p.a, 1e-9);
    let mut t = ta.iter().copied().min_by(|u, v| (ca.eval(*u) - q).norm().total_cmp(&(ca.eval(*v) - q).norm())).unwrap();
    for _ in 0..30 { let (pb, db) = ca.ders1(t); t = (t - (pb - q).dot(db) / db.dot(db)).clamp(p.a.span.0, p.a.span.1); }
    t
}
fn judge(p: &Pose, got: &Ans, tr: &Truth, e: f64) -> Vec<String> {
    let mut out = vec![];
    if !got.ok { return out; }
    let least = |q: Point3<f64>| got.pts.iter().map(|m| (Point3::from_array(m.1) - q).norm()).fold(f64::INFINITY, f64::min);
    for (q, s, _) in &tr.cross {
        let d = least(*q);
        if d > 11.0 * e {
            let off = got.pts.iter().map(|m| parts(p, *s, param_of(p, m.1))).fold(f64::INFINITY, f64::min);
            if off > 1.01 * e { out.push(format!("LOST at {:?} d={d:e} parts={off:e}", (q.x, q.y))); }
        }
    }
    for (q, g) in &tr.near {
        let d = least(*q);
        if d > 11.0 * e {
            let s = param_of(p, [q.x, q.y, q.z]);
            let off = got.pts.iter().map(|m| parts(p, s, param_of(p, m.1))).fold(f64::INFINITY, f64::min);
            if off > 10.05 * e { out.push(format!("NEAR gap={g:e} d={d:e} parts={off:e}")); }
        }
    }
    out
}

/// f64 truth sweep: PR_SEED, PR_N, PR_FAM (0..4, 9 all), PR_WILD (0 none), PR_OUT file of verdicts.
#[test]
#[ignore]
fn truth_sweep() {
    use std::io::Write;
    let (seed, n, fam, wild) = (var("PR_SEED", 1), var("PR_N", 1000), var("PR_FAM", 9), var("PR_WILD", 0));
    let e = band().zero();
    let mut f = std::env::var("PR_OUT").ok().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let (mut shown, mut slow) = (0, vec![]);
    for i in 0..n {
        let mut rng = Rng::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(i));
        let fm = if fam == 9 { rng.below(4) } else { fam as usize };
        let p = draw(&mut rng, fm, e);
        let tr = truth(&p, e);
        for flip in [false, true] {
            let t0 = std::time::Instant::now();
            let runs: Vec<(u64, Ans)> = if wild == 0 { vec![(0, at(&p, flip))] } else {
                (1..=wild).map(|k| (k, super::polish::wild::during(k.wrapping_mul(0x9e37_79b9_7f4a_7c15), || at(&p, flip)))).collect() };
            slow.push((t0.elapsed().as_secs_f64(), i, flip));
            for (k, got) in runs {
                let bad = judge(&p, &got, &tr, e);
                let key = format!("{} {}", p.fam, if got.ok { "ok" } else { "refused" });
                *count.entry(key).or_default() += 1;
                *count.entry(format!("{} ok over {} crossings", p.fam, tr.cross.len().min(3))).or_default() += usize::from(got.ok);
                for b in &bad {
                    *count.entry(format!("{} BAD {}", p.fam, &b[..4])).or_default() += 1;
                    if shown < var("PR_SHOW", 6) { shown += 1; println!("i={i} flip={flip} wild={k}: {b}\n   got {:?}\n   cross {:?}\n   {}", got.pts, tr.cross.iter().map(|c| (c.0.x, c.0.y)).collect::<Vec<_>>(), if var("PR_POSE", 0) == 1 { format!("{p:?}") } else { String::new() }); }
                }
                if let Some(f) = &mut f { writeln!(f, "{i} {flip} {k} {} {} n{} t{} open{} {} {}", p.fam, got.ok, got.pts.len(), tr.cross.len(), got.open, bad.iter().map(|b| &b[..4]).collect::<Vec<_>>().join(","), got.fault).unwrap(); }
            }
        }
    }
    println!("{count:#?}");
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("time {:.2}s, worst {:?}", slow.iter().map(|x| x.0).sum::<f64>(), &slow[..slow.len().min(6)]);
}

/// One pose in full.
#[test]
#[ignore]
fn show_one() {
    let (seed, i, fam) = (var("PR_SEED", 1), var("PR_I", 0), var("PR_FAM", 9));
    let e = band().zero();
    let mut rng = Rng::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(i));
    let fm = if fam == 9 { rng.below(4) } else { fam as usize };
    let p = draw(&mut rng, fm, e);
    println!("{p:#?}");
    let tr = truth(&p, e);
    println!("cross {:?}\nnear {:?}", tr.cross, tr.near);
    for flip in [false, true] { let t = std::time::Instant::now(); println!("{flip}: {:?} {:?}", at(&p, flip), t.elapsed()); }
}

/// Boxes against members: every answer compared whole, a refusal counted.
#[test]
#[ignore]
fn box_sweep() {
    let (seed, n, fam) = (var("PR_SEED", 1), var("PR_N", 200), var("PR_FAM", 9));
    let e = band().zero();
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for i in 0..n {
        let mut rng = Rng::from_seed(seed.wrapping_mul(7_000_003).wrapping_add(i));
        let fm = if fam == 9 { [0, 1, 2, 3, 3][rng.below(5)] } else { fam as usize };
        let p = draw(&mut rng, fm, e);
        let data = |s: &Side| match &s.c { C::Line(_) => 6, C::Conic(v) => if v[3] == v[4] { 4 } else { 5 }, C::Spiric(_) => 5, C::Spline { pts, .. } => 3 * pts.len() };
        let mut mvs = vec![];
        for (k, s) in [(0, &p.a), (1, &p.b)] {
            mvs.push((k, rng.below(data(s))));
            mvs.push((k, if rng.below(2) == 0 { 1000 } else { 1001 }));
        }
        let flip = rng.below(2) == 0;
        let id = |x: f64| x;
        for mv in mvs {
            let member = |x: f64| ans::<f64>(&p, flip, Some((mv, x)), &id);
            let shape = |a: &Ans| (a.ok, a.pts.iter().map(|q| q.0).collect::<Vec<_>>());
            let mid = member(0.0);
            if !mid.ok || mid.open > 0 { *count.entry("middle not clean".into()).or_default() += 1; continue; }
            // Bisect to the nearest turn of the answer, and set the box's end past it.
            let mut turn = None;
            for k in 0..14 {
                let w = e * 0.05 * 2f64.powi(k);
                for sg in [1.0, -1.0] {
                    if turn.is_none() && shape(&member(sg * w)) != shape(&mid) {
                        let (mut lo, mut hi) = (0.0, sg * w);
                        for _ in 0..24 { let m = 0.5 * (lo + hi); if shape(&member(m)) == shape(&mid) { lo = m } else { hi = m } }
                        turn = Some(hi.abs());
                    }
                }
            }
            let halves = match turn { Some(t) => vec![t * 1.0001, t * 1.2, t * 3.0], None => vec![e, 30.0 * e] };
            for h in halves {
                let boxed = ans::<Interval>(&p, flip, Some((mv, Interval::from_bounds(-h, h))), &|x| geom_core::SpanLocate::middle(x).unwrap_or(f64::NAN));
                if !boxed.ok || boxed.open > 0 { *count.entry(format!("{} open", p.fam)).or_default() += 1; continue; }
                *count.entry(format!("{} closed", p.fam)).or_default() += 1;
                let ms: Vec<_> = (-10..=10).map(|k| h * k as f64 / 10.0).chain([0.9999 * h, -0.9999 * h]).map(|x| (x, member(x))).collect();
                let refused = ms.iter().filter(|m| !m.1.ok).count();
                let other = ms.iter().filter(|m| m.1.ok && shape(&m.1) != shape(&boxed)).count();
                let open = ms.iter().filter(|m| m.1.ok && m.1.open > 0).count();
                for (nm, c) in [("REFUSED", refused), ("OTHER", other), ("member open", open)] {
                    if c > 0 { *count.entry(format!("{} {nm}", p.fam)).or_default() += 1; }
                }
                if refused + other > 0 && shown < var("PR_SHOW", 6) {
                    shown += 1;
                    let bad = ms.iter().find(|m| !m.1.ok || shape(&m.1) != shape(&boxed)).unwrap();
                    println!("i={i} mv={mv:?} flip={flip} h={h:e} refused {refused} other {other} of 23\n  box {boxed:?}\n  mid {mid:?}\n  at {:e} {:?}\n {}", bad.0, bad.1, if var("PR_POSE", 0) == 1 { format!("{p:?}") } else { String::new() });
                }
            }
        }
    }
    println!("{count:#?}");
}

/// f64 against a dual, whole answers.
#[test]
#[ignore]
fn dual_sweep() {
    let (seed, n) = (var("PR_SEED", 1), var("PR_N", 500));
    let e = band().zero();
    let (mut bad, mut same) = (0, 0);
    for i in 0..n {
        let mut rng = Rng::from_seed(seed.wrapping_mul(9_000_003).wrapping_add(i));
        let fm = rng.below(4);
        let p = draw(&mut rng, fm, e);
        let mv = (rng.below(2), rng.below(4));
        for flip in [false, true] {
            let x = ans::<f64>(&p, flip, Some((mv, 0.0)), &|x| x);
            let y = ans::<Dual<f64>>(&p, flip, Some((mv, Dual::<f64>::variable(0.0))), &|x| x.value);
            if (x.ok, &x.pts, x.open, &x.fault) == (y.ok, &y.pts, y.open, &y.fault) { same += 1 } else { bad += 1; if bad < 5 { println!("i={i} {flip} {mv:?}\n {x:?}\n {y:?}"); } }
        }
    }
    println!("same {same} bad {bad}");
}

fn polyline(pts: &[[f64; 3]], deg: usize) -> Side {
    let legs = pts.len() - 1;
    let (mut net, mut knots) = (vec![pts[0]], vec![0.0; deg + 1]);
    for i in 0..legs {
        for k in 1..=deg { let f = k as f64 / deg as f64; net.push(core::array::from_fn(|c| pts[i][c] * (1.0 - f) + pts[i + 1][c] * f)); }
        knots.extend(core::iter::repeat_n((i + 1) as f64, deg));
    }
    knots.push(legs as f64);
    let n = net.len();
    Side { c: C::Spline { deg, knots, pts: net, w: vec![1.0; n] }, span: (0.0, legs as f64), hot: (0..=legs).map(|k| k as f64).collect() }
}

/// A line that starts at (or crosses) an interior corner of a polyline, well
/// away from any band: the answer is one meeting.
#[test]
#[ignore]
fn corner_scan() {
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    for deg in 1..=3 {
        for turn in [20.0f64, 60.0, 90.0, 120.0, 150.0, 170.0] {
            for lean in (0..24).map(|k| 7.0 + 15.0 * k as f64) {
                for (nm, span) in [("starts", (0.0, 1.0)), ("crosses", (-1.0, 1.0)), ("short", (0.0, 1e-3))] {
                    let (t, l) = (turn.to_radians(), lean.to_radians());
                    let b = polyline(&[[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [t.cos(), t.sin(), 0.0]], deg);
                    let a = Side { c: C::Line([0.0, 0.0, 0.0, l.cos(), l.sin(), 0.0]), span, hot: vec![0.0] };
                    let p = Pose { a, b, fam: "corner" };
                    for flip in [false, true] {
                        let got = at(&p, flip);
                        let key = format!("{nm} deg {deg} turn {turn}: {} {}", if got.ok { "ok" } else { "refused" }, got.fault.split("row:").nth(1).unwrap_or(&got.fault).trim().chars().take(60).collect::<String>());
                        *count.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{count:#?}");
}

/// Two polylines that share a corner point: vertex on vertex, end on vertex.
#[test]
#[ignore]
fn polyline_scan() {
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for i in 0..var("PR_N", 2000) {
        let mut rng = Rng::from_seed(77_000 + i);
        let deg = 1 + rng.below(3);
        let q = |rng: &mut Rng| [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0];
        let o = [0.0; 3];
        let fam = rng.below(3);
        let a = match fam { 0 => vec![o, q(&mut rng)], _ => vec![q(&mut rng), o, q(&mut rng)] };
        let b = match fam { 2 => vec![q(&mut rng), o], _ => vec![q(&mut rng), o, q(&mut rng)] };
        let p = Pose { a: polyline(&a, deg), b: polyline(&b, deg), fam: ["end on corner", "corner on corner", "corner on end"][fam] };
        for flip in [false, true] {
            let got = at(&p, flip);
            let key = format!("{} deg {deg}: {} {}", p.fam, if got.ok { "ok" } else { "refused" }, got.fault.split("row:").nth(1).unwrap_or(&got.fault).trim().chars().take(60).collect::<String>());
            *count.entry(key).or_default() += 1;
            if !got.ok && got.fault.contains("OneStretch") && shown < 3 { shown += 1; println!("i={i} {flip} a {a:?} b {b:?} {got:?}"); }
        }
    }
    println!("{count:#?}");
}

/// Under wild places: a near miss at `gap` beside a found meeting, and two
/// crossings in one stretch. Neither may be answered as the first alone.
#[test]
#[ignore]
fn wild_beside() {
    let e = band().zero();
    let bez = |pts: Vec<[f64; 3]>| { let n = pts.len(); Side { c: C::Spline { deg: n - 1, knots: [vec![0.0; n], vec![1.0; n]].concat(), pts, w: vec![1.0; n] }, span: (0.0, 1.0), hot: vec![0.0, 1.0] } };
    let mut poses = vec![];
    for g in [0.0, 1.5, 2.0, 3.0, 5.0, 7.0, 9.0, 12.0, 30.0] {
        // z at t = 0.8516685 of a quartic with one control point lifted
        let t: f64 = 0.8516685; let b3 = 4.0 * t.powi(3) * (1.0 - t);
        let a = bez(vec![[-1.0, 0.0, 0.0], [-0.5, 0.0, 0.0], [0.0, 0.0, 0.0]]);
        let b = bez(vec![[0.0, 0.0, 0.0], [0.5, 5e-3, 0.0], [0.5, 0.5, 0.0], [-0.5, 0.3, g * e / b3], [-0.5, -0.3, 0.0]]);
        poses.push((format!("quartic past at {g} zeros"), Pose { a, b, fam: "miss" }));
    }
    for (d, l) in [(0.5, 1e-4), (2.0, 1e-4), (5.0, 1e-4), (8.0, 1e-4), (5.0, 1e-3), (5.0, 1e-2), (8.0, 1e-5), (20.0, 1e-4), (200.0, 1e-3)] {
        // y = 4 d e x (l - x) / l^2, on [0, 3l], against the x axis from its start
        let r = 3.0 * l; let k = 4.0 * d * e / (l * l);
        let b = bez(vec![[0.0, 0.0, 0.0], [r / 2.0, k * l * r / 2.0, 0.0], [r, k * r * (l - r), 0.0]]);
        let a = bez(vec![[0.0, 0.0, 0.0], [r, 0.0, 0.0]]);
        poses.push((format!("two crossings {l:e} apart, {d} zeros between"), Pose { a, b, fam: "two" }));
    }
    for (nm, p) in poses {
        for flip in [false, true] {
            let own = at(&p, flip);
            let (mut ones, mut more, mut refused) = (0, 0, 0);
            for k in 1..=var("PR_WILD", 200) {
                let got = super::polish::wild::during(k.wrapping_mul(0x9e37_79b9_7f4a_7c15), || at(&p, flip));
                if !got.ok { refused += 1 } else if got.pts.len() == 1 { ones += 1 } else { more += 1 }
            }
            println!("{nm} flip {flip}: own ok={} n={} {}; wild one {ones}, more {more}, refused {refused}", own.ok, own.pts.len(), own.fault.chars().take(110).collect::<String>());
        }
    }
}

/// A line, arc or spiric that ends on an interior corner of a creased spline, at
/// a wide angle to both legs, the corner at any parameter.
#[test]
#[ignore]
fn corner_any_param() {
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for i in 0..var("PR_N", 3000) {
        let mut rng = Rng::from_seed(991_000 + i);
        let deg = 1 + rng.below(3);
        let (turn, lean) = (rng.range(0.3, 2.8), 0.0);
        let _ = lean;
        let mut b = polyline(&[[-1.0, 0.0, 0.0], [0.0; 3], [turn.cos(), turn.sin(), 0.0]], deg);
        let at_knot = rng.range(0.2, 1.8);
        if let C::Spline { knots, .. } = &mut b.c { for k in knots.iter_mut() { if *k == 1.0 { *k = at_knot; } } }
        b.hot = vec![0.0, at_knot, 2.0];
        // a direction at least 0.2 rad off both legs
        let dir = loop { let d = rng.range(-3.14, 3.14); let off = |x: f64| { let y: f64 = (d - x).rem_euclid(std::f64::consts::TAU); y.min(std::f64::consts::TAU - y) }; if off(std::f64::consts::PI) > 0.2 && off(turn) > 0.2 { break d } };
        let kind = rng.below(3);
        let (c, t) = closed_through(&mut rng, [0.0, 0.0], kind, dir);
        let a = flat(c, vec![t], (t, t + 0.3));
        let p = Pose { a, b, fam: ["line", "circle", "ellipse"][kind] };
        let flips = [false, true].map(|f| at(&p, f));
        for got in &flips {
            let why = got.fault.split("row:").nth(1).map_or_else(|| got.fault.chars().take(12).collect::<String>(), |w| w.trim().to_owned());
            *count.entry(format!("{} on a corner deg {deg}: {} n{} {}", p.fam, if got.ok { "ok" } else { "refused" }, got.pts.len(), why)).or_default() += 1;
            if !got.ok && shown < 2 { shown += 1; println!("i={i} {p:?}\n {got:?}"); }
        }
    }
    println!("{count:#?}");
}

/// The pose the box sweep found (seed 32, family 3, draw 814): the ellipse's
/// first semi-axis boxed.
fn found_814() -> Pose {
    Pose {
        a: Side { c: C::Conic([1.3053820411775414, -0.08483346446799833, 0.0, 1.1348690802528434, 0.8853017398236487, -2.6395291570021473]), span: (-0.3371104934702892, 0.5628895065297108), hot: vec![0.5628895065297108] },
        b: Side { c: C::Line([0.13722935237827294, -0.7466493705819419, 0.0, 0.9327545603702863, -0.3605120387843297, 0.0]), span: (0.5941194125947665, 1.4941194465016734), hot: vec![0.5941194465016733] },
        fam: "ends",
    }
}
#[test]
#[ignore]
fn show_814() {
    let p = found_814();
    let id = |x: f64| x;
    let h = 5.4751571936011325e-11;
    fn logged<T: StoresFoot>(p: &Pose, x: T, mid: &dyn Fn(T) -> f64) {
        let br = Bracket::open();
        let a = ans::<T>(p, true, Some(((0, 3), x)), mid);
        let _ = br;
        println!("  ok {} n {} open {} {}", a.ok, a.pts.len(), a.open, a.fault);
        // again for the record
        let mv = Some(((0usize, 3usize), x));
        let ((ca, sa), (cb, sb)) = (build(&p.a, 0, mv), build(&p.b, 1, mv));
        let (a, b) = (Span::new(&ca, sa), Span::new(&cb, sb));
        let br = Bracket::open();
        let _ = meet(&b, &a, band());
        let log = br.finish();
        for v in &log.verdicts { println!("    {}", format!("{v:?}").replace("geom_brep::", "").chars().take(230).collect::<String>()); }
        println!("  open {:?}", log.escalations.iter().map(|e| format!("{:?}", e).chars().take(200).collect::<String>()).collect::<Vec<_>>());
    }
    for x in [0.0, -h * 0.999, -h, -h * 1.1, -h * 2.0, h, 2.0 * h] { println!("member {x:e}"); logged::<f64>(&p, x, &id); }
    for k in [0.5, 1.0, 1.05, 1.1, 1.2, 1.5, 3.0] { println!("box {k} h"); logged::<Interval>(&p, Interval::from_bounds(-k * h, k * h), &|x| geom_core::SpanLocate::middle(x).unwrap_or(f64::NAN)); }
}

/// Boxes about lines that start short of a tangent-ish ellipse end: how wide a
/// box answers past the member that turns.
#[test]
#[ignore]
fn box_margin() {
    let e = band().zero();
    let mut worst = 0.0f64;
    let (mut boxes, mut bad) = (0, 0);
    for i in 0..var("PR_N", 4000) {
        let mut rng = Rng::from_seed(var("PR_SEED", 1) * 13_000_027 + i);
        let mut p = draw(&mut rng, 3, e);
        // the first ends on the second, near-tangent, and the second ends a few bands short
        let sine = rng.log_uniform(1e-3, 0.3);
        let (ka, kb) = (rng.below(3), 0);
        let d = rng.range(-3.0, 3.0);
        let (ca, ta) = closed_through(&mut rng, [0.0, 0.0], ka, d);
        let turned = d + sine * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let (cb, tb) = closed_through(&mut rng, [0.0, 0.0], kb, turned);
        p.a = flat(ca, vec![ta], (ta - 0.9, ta));
        let short = rng.log_uniform(11.0 * e, 300.0 * e);
        p.b = flat(cb, vec![tb], (tb - short, tb + 0.9));
        let mv: Mv = (rng.below(2), rng.below(4));
        let id = |x: f64| x;
        for flip in [false, true] {
            let member = |x: f64| ans::<f64>(&p, flip, Some((mv, x)), &id);
            let mid = member(0.0);
            if !mid.ok || mid.open > 0 { continue; }
            for sg in [1.0, -1.0] {
                let Some(w) = (0..16).map(|k| sg * e * 0.02 * 1.6f64.powi(k)).find(|w| !member(*w).ok) else { continue };
                let (mut lo, mut hi) = (0.0, w);
                for _ in 0..30 { let m = 0.5 * (lo + hi); if member(m).ok { lo = m } else { hi = m } }
                for k in [1.0001, 1.02, 1.05, 1.1, 1.2, 1.4, 1.7] {
                    let h = hi.abs() * k;
                    let b = ans::<Interval>(&p, flip, Some((mv, Interval::from_bounds(-h, h))), &|x| geom_core::SpanLocate::middle(x).unwrap_or(f64::NAN));
                    if b.ok && b.open == 0 { boxes += 1; if !member(sg * h).ok { bad += 1; if k > worst { worst = k; println!("i={i} flip={flip} mv={mv:?} k={k} h={h:e} {:?} / {:?}\n  {p:?}", b.pts, member(sg * h).fault); } } }
                }
            }
        }
    }
    println!("boxes past the turn that answer {boxes}, with a member that refuses {bad}, widest {worst}");
}

/// Boxes aimed at the ring: a line, arc or spline that ends on another curve at a
/// shallow angle, one quantity boxed about where the `f64` answer turns.
#[test]
#[ignore]
fn aimed_boxes() {
    let e = band().zero();
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for i in 0..var("PR_N", 1000) {
        let mut rng = Rng::from_seed(var("PR_SEED", 1) * 17_000_023 + i);
        let sine = rng.log_uniform(3e-3, 0.1) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let walk = var("PR_WALK", 0) == 1;
        let (ka, kb) = if walk { ([0, 1, 3][rng.below(3)], 9) } else { (rng.below(2), 2) };
        let d = rng.range(-3.0, 3.0);
        let (ca, ta) = closed_through(&mut rng, [0.0, 0.0], ka, d + sine);
        let ends_a = rng.below(2) == 0;
        let a = flat(ca, vec![ta], if ends_a { (ta - 0.9, ta) } else { (ta, ta + 0.9) });
        let b = if walk {
            // a spline through the origin along d, bent
            let deg = 2 + rng.below(3);
            let k = rng.log_uniform(0.1, 2.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let n = deg + 1;
            let q = |u: f64, v: f64| [u * d.cos() - v * d.sin(), u * d.sin() + v * d.cos(), 0.0];
            let lo = -rng.range(0.2, 1.0);
            let hi = rng.range(0.2, 1.0);
            // blossom of (u, k u^2 / 2)
            let pts = (0..n).map(|j| { let (m, dd) = (j as f64, deg as f64); let u = lo + (hi - lo) * m / dd;
                let uu = (lo * lo * (dd - m) * (dd - m - 1.0) + 2.0 * lo * hi * m * (dd - m) + hi * hi * m * (m - 1.0)) / (dd * (dd - 1.0));
                q(u, 0.5 * k * uu) }).collect();
            Side { c: C::Spline { deg, knots: [vec![0.0; n], vec![1.0; n]].concat(), pts, w: vec![1.0; n] }, span: (0.0, 1.0), hot: vec![-lo / (hi - lo)] }
        } else {
            let (cb, tb) = closed_through(&mut rng, [0.0, 0.0], kb, d);
            flat(cb, vec![tb], (tb - 0.8, tb + 0.9))
        };
        let mut p = Pose { a, b, fam: "aimed" };
        if rng.below(2) == 0 { if let C::Line(v) = &mut p.a.c { v[5] = rng.log_uniform(1e-6, 1e-3); let t = v[5] * ta; v[2] = -t; } }
        let flip = rng.below(2) == 0;
        let id = |x: f64| x;
        let na = match &p.a.c { C::Line(_) => 6, C::Conic(_) => 4, _ => 5 };
        let nb = match &p.b.c { C::Spline { pts, .. } => 3 * pts.len(), _ => 5 };
        for mv in (0..na).map(|k| (0, k)).chain([(0, 1000), (0, 1001)]).chain((0..nb).map(|k| (1, k))) {
            let member = |x: f64| ans::<f64>(&p, flip, Some((mv, x)), &id);
            let shape = |a: &Ans| (a.ok, a.open == 0, a.pts.iter().map(|q| q.0).collect::<Vec<_>>());
            let mid = member(0.0);
            if !mid.ok || mid.open > 0 { *count.entry("middle not clean".into()).or_default() += 1; continue; }
            let mut turn = None;
            for w in (0..24).map(|k| e * 0.004 * 1.45f64.powi(k)) {
                for sg in [1.0, -1.0] {
                    if turn.is_none() && shape(&member(sg * w)) != shape(&mid) {
                        let (mut lo, mut hi) = (0.0, sg * w);
                        for _ in 0..24 { let m = 0.5 * (lo + hi); if shape(&member(m)) == shape(&mid) { lo = m } else { hi = m } }
                        turn = Some(hi.abs());
                    }
                }
            }
            let Some(t) = turn else { *count.entry("no turn".into()).or_default() += 1; continue };
            for f in [0.1, 0.5, 1.0001, 1.1, 1.5, 3.0] {
                let h = t * f;
                let bx = ans::<Interval>(&p, flip, Some((mv, Interval::from_bounds(-h, h))), &|x| geom_core::SpanLocate::middle(x).unwrap_or(f64::NAN));
                let closed = bx.ok && bx.open == 0;
                *count.entry(format!("{} {}", if f < 1.0 { "inside the turn:" } else { "past the turn:" }, if closed { "closed" } else { "open" })).or_default() += 1;
                if !closed { continue; }
                let ms: Vec<_> = (-10..=10).map(|k| h * k as f64 / 10.0).map(|x| (x, member(x))).collect();
                let (refused, other) = (ms.iter().filter(|m| !m.1.ok).count(), ms.iter().filter(|m| m.1.ok && shape(&m.1) != shape(&bx)).count());
                if refused > 0 { *count.entry("A MEMBER REFUSES".into()).or_default() += 1; }
                if other > 0 { *count.entry("a member answers otherwise or open".into()).or_default() += 1; }
                if refused + other > 0 && shown < var("PR_SHOW", 3) { shown += 1; let bad = ms.iter().find(|m| !m.1.ok || shape(&m.1) != shape(&bx)).unwrap(); println!("i={i} flip={flip} mv={mv:?} h={h:e} f={f} refused {refused} other {other}\n  {bx:?}\n  at {:e} {:?}\n  {}", bad.0, bad.1, if var("PR_POSE", 0) == 1 { format!("{p:?}") } else { String::new() }); }
            }
        }
    }
    println!("{count:#?}");
}
