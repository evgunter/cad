//! Review probes (second review of 10816).
use super::*;
use geom_core::{Dual64, Interval, Real as _, Tol, Vec3};
use crate::test_support_fixtures as fx;

pub(super) struct R(pub u64);
impl R {
    pub fn f(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    }
    pub fn n(&mut self, n: usize) -> usize { (self.f(0.0, n as f64) as usize).min(n - 1) }
}
#[derive(Clone, Debug)]
enum Out { At(f64, f64, f64, &'static str), No, Other(String), Refused(String) }

#[derive(Clone)]
struct Pose { wall: bool, poly: Vec<(f64, f64)>, from: (f64, f64), th: f64, d: f64, high: f64, curve: &'static str, len: f64 }

fn read<T>(p: &Pose, lift: &dyn Fn(f64) -> T) -> Out
where T: geom_core::Bounds + crate::props::AtRestPolicy + geom_brep::curve_face::StoresCrossing {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    // body: xy polygon in zero bands about the origin, top at z = 1; or the wall sheet with its corner at (1.3, 1.0).
    let (body, face) = if p.wall {
        let mut b = Body::<T>::new();
        let f = fx::cyl_wall_sheet(&mut b, fx::CylFrame::canonical(1.0), (0.1, 1.3), (0.0, 1.0), tol);
        (b, f)
    } else {
        let prof: Vec<_> = p.poly.iter().map(|&(x, y)| (x * z, y * z)).collect();
        (fx::prism_z::<T>(&prof, 0.0, 1.0, tol).body, fx::face_facing(&fx::prism_z::<f64>(&prof, 0.0, 1.0, tol).body, 1.0))
    };
    let surface = body.face(face).unwrap().surface().unwrap().clone();
    // frame at the start: e1,e2 tangent, n normal
    let sl = p.high / p.d; // descends
    let (start, d, n) = if p.wall {
        let u = 1.3 + p.from.0 * z;
        let n = Vec3::new(u.cos(), u.sin(), 0.0);
        let e1 = Vec3::new(-u.sin(), u.cos(), 0.0);
        let e2 = Vec3::new(0.0, 0.0, 1.0);
        let s = Point3::new(0.0, 0.0, 1.0 + p.from.1 * z) + n * (1.0 + p.high * z);
        (s, e1 * p.th.cos() + e2 * p.th.sin() - n * sl, n)
    } else {
        let n = Vec3::new(0.0, 0.0, 1.0);
        (Point3::new(p.from.0 * z, p.from.1 * z, 1.0 + p.high * z), Vec3::new(p.th.cos(), p.th.sin(), 0.0) - n * sl, n)
    };
    let d = d / d.norm();
    let (curve, t1): (geom::Curve3<f64>, f64) = match p.curve {
        "line" => (geom::Curve3::line(start, geom_core::UnitVec3::squared(d)), p.len),
        "circ" => {
            // bends down (into the face), radius 0.5 (inside the wall)
            let m = n - d * n.dot(d); let m = m * (-p.high.signum() / m.norm());
            let r = 0.5;
            let ax = (m * -1.0).cross(d); let ax = ax / ax.norm();
            (geom::Curve3::circle(start + m * r, ax, geom_core::Size::fixture(r), m * -1.0), p.len)
        }
        c => {
            let h = match c { "cubic" => 1.0 / 3.0, "slow" => 0.0, "slowish" => 1e-3, "quick" => 0.15, _ => panic!() };
            let ctl: Vec<_> = [0.0, h, 1.0 / 3.0 + 0.0 * h, 1.0].iter().map(|s| start + d * (s * p.len)).collect();
            let k = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3).unwrap();
            (geom::Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(k, ctl, vec![1.0; 4]).unwrap())), 1.0)
        }
    };
    let c = curve.fixture_at(geom_core::lift::Stated(lift));
    let got = wall_crossing(&body, face, Operand::B, &surface, &c, lift(0.0), lift(t1), band, &super::door_escalates);
    match got {
        Ok(SpanVerdict::Pierce { p: q, at, .. }) => {
            let hi = |x: T| geom_core::interval::certified_hi(x);
            let (x, y, w) = (hi(q.x), hi(q.y), hi(q.z));
            let s = ((x - start.x).powi(2) + (y - start.y).powi(2) + (w - start.z).powi(2)).sqrt() / z;
            let k = match at { StandsOn::In(_) => "In", StandsOn::OnEdge(..) => "Edge", StandsOn::OnVertex(..) => "Vertex" };
            Out::At(s, 0.0, 0.0, k)
        }
        Ok(SpanVerdict::NoInterior) => Out::No,
        Ok(o) => Out::Other(format!("{o:?}").chars().take(200).collect()),
        Err(e) => Out::Refused(format!("{e:?}").chars().take(260).collect()),
    }
}

struct Truth { cross: Vec<f64>, vgap: f64, start_gap: f64 }
fn truth(p: &Pose) -> Truth {
    let (dx, dy) = (p.th.cos(), p.th.sin());
    let poly: Vec<(f64, f64)> = if p.wall { vec![(-1e6, -1e6), (0., -1e6), (0., 0.), (-1e6, 0.)] } else { p.poly.clone() };
    let mut cross = vec![]; let (mut vgap, mut start_gap) = (f64::INFINITY, f64::INFINITY);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ax, ay, bx, by) = (a.0 - p.from.0, a.1 - p.from.1, b.0 - p.from.0, b.1 - p.from.1);
        let (sa, ca) = (ax * dx + ay * dy, ax * dy - ay * dx);
        let (sb, cb) = (bx * dx + by * dy, bx * dy - by * dx);
        if sa > -15.0 && sa < 3.5 * p.d + 40.0 { vgap = vgap.min(ca.abs()); }
        if (ca > 0.0) != (cb > 0.0) { let s = sa + (sb - sa) * ca / (ca - cb); if s > 0.0 { cross.push(s); } }
        // distance start to edge
        let (ex, ey) = (bx - ax, by - ay); let l2 = ex * ex + ey * ey;
        let t = (-(ax * ex + ay * ey) / l2).clamp(0.0, 1.0);
        start_gap = start_gap.min(((ax + t * ex).powi(2) + (ay + t * ey).powi(2)).sqrt());
    }
    cross.sort_by(f64::total_cmp);
    Truth { cross, vgap, start_gap }
}

/// `None` where right, else why not.
fn judge(p: &Pose, t: &Truth, got: &Out) -> (&'static str, bool) {
    let clear = t.vgap > 12.0 && t.start_gap > 12.0
        && t.cross.windows(2).all(|w| w[1] - w[0] > 12.0)
        && t.cross.iter().all(|s| (s - p.d).abs() > 14.0);
    let want = t.cross.iter().copied().find(|s| *s < p.d);
    let v = match got {
        Out::At(s, _, _, k) => {
            if *k == "In" { if *s > 1e4 && want.is_none() { "ok" } else if want.is_some_and(|w| w > 1.5 && w < p.d - 1.5) { "SILENT" } else if *s > 1e4 { "ok" } else { "INSIDE" } }
            else if *k == "Vertex" && t.vgap < 1.6 { "ok" }
            else if t.cross.iter().any(|c| *c > 1.0 && *c < s - 1.5) { "SKIPPED" }
            else if *s > p.d + 12.0 { "PASTROOT" }
            else if clear && want.is_none() { "SPURIOUS" }
            else { "ok" }
        }
        Out::No => if want.is_some_and(|w| w > 1.5 && w < p.d - 1.5) { "SILENT" } else { "ok" },
        Out::Other(_) | Out::Refused(_) => if clear { "REFUSED" } else { "ok-refused" },
    };
    (v, clear)
}

fn poses(seed: u64, n: usize, wall: bool) -> Vec<Pose> {
    let mut r = R(seed);
    let e = Band::linear(Tol::witness()).unwrap().zero();
    let far = 0.5 / e;
    let kind: Option<&'static str> = std::env::var("RV_CURVE").ok().map(|s| &*Box::leak(s.into_boxed_str()));
    (0..n).map(|_| {
        let curve = ["line", "cubic", "circ", "quick"][r.n(4)];
        let d = r.f(30.0, 260.0);
        let (th, s0) = (r.f(-3.14, 3.14), r.f(0.1, 0.9) * d);
        // the line passes the origin's neighbourhood at s0, offset by o
        let o = r.f(-30.0, 30.0);
        let from = (-th.cos() * s0 - th.sin() * o, -th.sin() * s0 + th.cos() * o);
        let poly = if wall { vec![] } else {
            match r.n(3) {
                0 => { // a wedge with its corner at the origin
                    let (a, w) = (r.f(-3.1, 3.1), r.f(0.25, 2.8));
                    vec![(0.0, 0.0), (far * a.cos(), far * a.sin()), (far * (a + w).cos(), far * (a + w).sin())]
                }
                1 => { // a slab
                    let (a, w) = (r.f(-3.1, 3.1), r.f(14.0, 120.0));
                    let (c, s) = (a.cos(), a.sin());
                    let m = |x: f64, y: f64| (x * c - y * s, x * s + y * c);
                    vec![m(-w / 2., -far), m(w / 2., -far), m(w / 2., far), m(-w / 2., far)]
                }
                _ => { // small quad
                    let k: Vec<f64> = (0..4).map(|i| f64::from(i) * 1.57 + r.f(-0.5, 0.5)).collect();
                    k.iter().map(|a| { let q = r.f(25.0, 120.0); (q * a.cos(), q * a.sin()) }).collect()
                }
            }
        };
        let poly = { let mut q = poly; let k = r.n(q.len().max(1)); if !q.is_empty() { q.rotate_left(k); } q };
        let curve = kind.unwrap_or(curve);
        Pose { wall, poly, from, th, d, high: 0.5 * if r.n(2) == 0 { 1.0 } else { -1.0 }, curve, len: 0.3 }
    }).collect()
}

fn run(tag: &str, ps: Vec<Pose>, scalars: bool) {
    use std::collections::BTreeMap;
    let only: Option<usize> = std::env::var("RV_ONE").ok().and_then(|s| s.parse().ok());
    let idx = std::sync::atomic::AtomicUsize::new(0);
    let sum = std::sync::Mutex::new(BTreeMap::<String, usize>::new());
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(p) = ps.get(i) else { break };
        if only.is_some_and(|o| o != i) { continue; }
        let t = truth(p);
        let go = |f: &dyn Fn() -> Out| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Out::Other("PANIC".into()));
        let mut outs = vec![("f64", go(&|| read::<f64>(p, &|x| x)))];
        if scalars {
            outs.push(("dual", go(&|| read::<Dual64>(p, &|x| Dual64::constant(x)))));
            outs.push(("intv", go(&|| read::<Interval>(p, &|x| Interval::from_bounds(x, x)))));
        }
        for (s, o) in outs {
            let (v, clear) = judge(p, &t, &o);
            *sum.lock().unwrap().entry(format!("{tag} {s} {} clear={clear} {v}", p.curve)).or_default() += 1;
            println!("RAW {tag} {i} {s} {} clear={clear} {v} d={:.1} vgap={:.1} sgap={:.1} cross={:.1?} got={o:.1?}", p.curve, p.d, t.vgap, t.start_gap, t.cross);
        }
    }); });
    for (k, n) in sum.into_inner().unwrap() { println!("SUM {k}: {n}"); }
}
fn count() -> usize { std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000) }
#[test] fn rv2_plane() { run("plane", poses(11, count(), false), false) }
#[test] fn rv2_plane_scalars() { run("planeS", poses(12, count() / 8, false), true) }
#[test] fn rv2_wall() { run("wall", poses(13, count(), true), false) }
#[test] fn rv2_wall_scalars() { run("wallS", poses(14, count() / 8, true), true) }

fn clip(mut p: Vec<(f64, f64)>, q: &[(f64, f64)]) -> f64 {
    for i in 0..q.len() {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        let f = |c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        let mut out = vec![];
        for j in 0..p.len() {
            let (c, d) = (p[j], p[(j + 1) % p.len()]);
            let (fc, fd) = (f(c), f(d));
            if fc >= 0.0 { out.push(c); }
            if (fc > 0.0 && fd < 0.0) || (fc < 0.0 && fd > 0.0) { let t = fc / (fc - fd); out.push((c.0 + (d.0 - c.0) * t, c.1 + (d.1 - c.1) * t)); }
        }
        p = out;
        if p.is_empty() { return 0.0; }
    }
    area(&p)
}
fn area(p: &[(f64, f64)]) -> f64 { (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - a.1 * b.0 }).sum::<f64>() / 2.0 }

/// Prisms whose long edge starts in band of a wedge's face `y = 0` beside its slanted side.
#[test]
fn rv2_bodies() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let mut r = R(77);
    let ps: Vec<_> = (0..count() / 10).map(|_| {
        let sine = [3e-2_f64, 1e-2, 1e-3][r.n(3)];
        (sine, [0.5_f64, -0.5][r.n(2)], r.f(0.25, 0.95), r.f(-1.2, 1.2), r.n(2) == 0, r.f(-0.6, 0.6), r.n(2) == 0)
    }).collect();
    let idx = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(&(sine, high, part, slant, onto, turn, flip)) = ps.get(i) else { break };
        let run = 0.5 * z / sine;
        // the brick's material is y > 0; the edge starts at (-run, h) and heads to y = 0 at x = 0.
        let up = -high.signum(); // direction in y
        let e = ((1.0 - sine * sine).sqrt(), up * sine);
        let s = (-run * e.0, -run * e.1);
        let far = (0.27 * e.0, 0.27 * e.1);
        // third corner on one side
        let side = if flip { -1.0 } else { 1.0 };
        let k = (0.05 + 0.1 * turn, side * 0.2);
        let mut a = vec![s, far, k]; if area(&a) < 0.0 { a.reverse(); }
        // the brick's side crosses the edge at x = -run*(1-part)
        let x0 = -run * (1.0 - part);
        let t = slant.tan();
        let mut b = if onto { vec![(x0, 0.0), (1.0, 0.0), (1.0, 1.0), (x0 + 0.0 + t * 1.0_f64.min(0.9), 1.0)] }
                    else { vec![(-1.0, 0.0), (x0, 0.0), (x0 + t * 0.9, 1.0), (-1.0, 1.0)] };
        if area(&b) < 0.0 { b.reverse(); }
        let lap = 0.6 * clip(a.clone(), &b);
        let (va, vb) = (0.6 * area(&a), 2.0 * area(&b));
        let mk = |p: &[(f64, f64)], z0, z1, cubic: bool| {
            let mut body = fx::prism_z::<f64>(p, z0, z1, tol).body;
            if cubic { state_as_cubics(&mut body, Vec3::new(e.0, e.1, 0.0), tol); }
            crate::finish(crate::Built::of(body), tol)
        };
        let cubic = std::env::var("RV_BODYCUBIC").is_ok();
        let (Ok(ba), Ok(bb)) = (mk(&a, -0.3, 0.3, cubic), mk(&b, -1.0, 1.0, false)) else { println!("BODY {i} bad fixture"); continue };
        for (op, owed) in [("A+B", va + vb - lap), ("A-B", va - lap), ("B-A", vb - lap), ("A.B", lap)] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op { "A+B" => crate::union(&ba, &bb, tol), "A-B" => crate::subtract(&ba, &bb, tol), "B-A" => crate::subtract(&bb, &ba, tol), _ => crate::intersect(&ba, &bb, tol) }));
            let said = match got {
                Err(_) => "PANIC".to_owned(),
                Ok(Ok(crate::BooleanResult::Empty)) => if owed.abs() < 1e-6 { "right-empty".into() } else { format!("WRONG empty, owed {owed}") },
                Ok(Ok(crate::BooleanResult::Body(g))) => match crate::mass_properties(&g.body, tol, crate::test_support::resolution(1e-6)).map(|m| m.met().map(|m| m.volume)) {
                    Ok(Ok(v)) => if (v - owed).abs() < 1e-5 { "right".into() } else { format!("WRONG {v} owed {owed}") },
                    _ => "NOVOLUME".into() },
                Ok(Err(e)) => format!("refused {}", format!("{e:?}").chars().take(110).collect::<String>()),
            };
            println!("BODY {i} {op} sine={sine} high={high} part={part:.2} slant={slant:.2} onto={onto} flip={flip}: {said}");
        }
    }); });
}

/// Sharp corners: two sides met within the gap of each other, clear of the corner.
#[test] fn rv2_sharp() {
    let mut r = R(5);
    let e = Band::linear(Tol::witness()).unwrap().zero();
    let far = 0.5 / e;
    let ps = (0..count()).map(|_| {
        let (w, q, d) = (r.f(0.1, 0.6), r.f(11.0, 40.0), r.f(120.0, 260.0));
        // the line crosses the wedge (corner at the origin, opening along +x) at x = q, along +-y or a little aslant
        let th = 1.5707963 * if r.n(2) == 0 { 1.0 } else { -1.0 } + r.f(-0.3, 0.3);
        let s0 = r.f(0.2, 0.8) * d;
        let from = (q - th.cos() * s0, -th.sin() * s0);
        let mut poly = vec![(0.0, 0.0), (far * (w / 2.).cos(), -far * (w / 2.).sin()), (far * (w / 2.).cos(), far * (w / 2.).sin())];
        poly.rotate_left(r.n(3));
        Pose { wall: false, poly, from, th, d, high: 0.5, curve: ["line", "cubic"][r.n(2)], len: 0.3 }
    }).collect();
    run("sharp", ps, false)
}

fn state_as_cubics(a: &mut Body<f64>, e: Vec3<f64>, tol: Tol) { state_as_cubics_of(a, e, tol, 2) }
fn state_as_cubics_of(a: &mut Body<f64>, e: Vec3<f64>, tol: Tol, many: usize) {
    let long: Vec<_> = a.edges().map(|(k, _)| k).filter(|&k| {
        let c = a.proven_edge(k).certified().unwrap();
        let (t0, t1) = c.params();
        let ch = c.carrier().eval(t1) - c.carrier().eval(t0);
        ch.norm() > 0.2 && ch.normalize().dot(e).abs() > 0.99999
    }).collect();
    assert_eq!(long.len(), many);
    for k in long {
        let c = a.proven_edge(k).certified().unwrap();
        let (t0, t1) = c.params();
        let (q0, q1) = (c.carrier().eval(t0), c.carrier().eval(t1));
        let (s1, s2) = crate::readback::edge_sides(a, k).unwrap().surfaces();
        let knots = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3).unwrap();
        let net = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|t| q0 + (q1 - q0) * t);
        let net = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        a.set_edge_curve(k, geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(q0 + (q1 - q0) * 0.5),
            },
            carrier: geom::Curve3::Nurbs(std::sync::Arc::new(net)),
            param_start: 0.0, param_end: 1.0,
        }, tol).unwrap();
    }
}

type V = Vec3<f64>;
/// Volume of the convex set `n·x <= c` over all planes: each face's polygon clipped by the rest.
fn hull_volume(h: &[(V, f64)]) -> f64 {
    let mut vol = 0.0;
    for (i, &(n, c)) in h.iter().enumerate() {
        let a = if n.x.abs() < 0.9 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
        let u = n.cross(a); let u = u / u.norm(); let v = n.cross(u);
        let o = n * c;
        let mut p = vec![o + u * 9. + v * 9., o - u * 9. + v * 9., o - u * 9. - v * 9., o + u * 9. - v * 9.];
        for (j, &(m, e)) in h.iter().enumerate() {
            if i == j { continue; }
            let f = |q: V| e - m.dot(q);
            let mut out = vec![];
            for k in 0..p.len() {
                let (q, r) = (p[k], p[(k + 1) % p.len()]);
                let (fq, fr) = (f(q), f(r));
                if fq >= 0.0 { out.push(q); }
                if (fq > 0.0 && fr < 0.0) || (fq < 0.0 && fr > 0.0) { out.push(q + (r - q) * (fq / (fq - fr))); }
            }
            p = out;
            if p.len() < 3 { break; }
        }
        if p.len() < 3 { continue; }
        let mut ar = Vec3::new(0.0, 0.0, 0.0);
        for k in 1..p.len() - 1 { ar = ar + (p[k] - p[0]).cross(p[k + 1] - p[0]); }
        vol += ar.dot(n).abs() / 2.0 * c / 3.0;
    }
    vol
}
/// A bar whose apex edge starts in band of a wedge's top beside its corner, heading over a side to its crossing.
#[test]
fn rv2_bars() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let near: f64 = std::env::var("RV_NEAR").ok().and_then(|s| s.parse().ok()).unwrap_or(15.0);
    let mut r = R(std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99));
    let ps: Vec<[f64; 9]> = (0..count() / 4).map(|_| [r.f(-3.1, 3.1), r.f(30., 260.), r.f(0.1, 1.4), r.f(-near, near), [0.5, -0.5][r.n(2)], r.f(-3.1, 3.1), r.f(0.4, 2.5), r.f(0.3, 2.8), r.f(-3.1, 3.1)]).collect();
    let idx = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(&[th, d, s0, o, high, sec, wid, w, a]) = ps.get(i) else { break };
        let (e0, l0) = (Vec3::new(th.cos(), th.sin(), 0.0), Vec3::new(-th.sin(), th.cos(), 0.0));
        let up = Vec3::new(0.0, 0.0, 1.0);
        let e = e0 - up * (high / d); let e = e / e.norm();
        let f1 = l0; let f2 = e.cross(f1);
        let st = e0 * (-s0 * d * z) - l0 * (o * z) + up * (0.5 + high * z);
        let sec_at = |t: f64| (0.2 * t.cos(), 0.2 * t.sin());
        let (p1, p2) = (sec_at(sec), sec_at(sec + wid));
        let map = |u: f64, v: f64, t: f64| { let q = st + f1 * u + f2 * v + e * t; Point3::new(q.x, q.y, q.z) };
        let mut body = Body::<f64>::new();
        fx::prism_ops(&mut body, &[(0.0, 0.0), p1, p2], (0.0, 0.31), map, fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut body, tol);
        if std::env::var("RV_BODYCUBIC").is_ok() { state_as_cubics_n(&mut body, e, tol); }
        let far = 0.6;
        let wedge = [(0.0, 0.0), (far * a.cos(), far * a.sin()), (far * (a + w).cos(), far * (a + w).sin())];
        let b = fx::prism_z::<f64>(&wedge, -0.5, 0.5, tol).body;
        let fin = |b| crate::finish(crate::Built::of(b), tol);
        let (Ok(ba), Ok(bb)) = (fin(body), fin(b)) else { println!("BODY {i} bad fixture"); continue };
        let side = |q: [V; 3], inside: V| { let n = (q[1] - q[0]).cross(q[2] - q[0]); let n = n / n.norm(); let c = n.dot(q[0]); if n.dot(inside) > c { (n * -1.0, -c) } else { (n, c) } };
        let at = |u: f64, v: f64, t: f64| st + f1 * u + f2 * v + e * t;
        let mid = at((p1.0 + p2.0) / 3., (p1.1 + p2.1) / 3., 0.15);
        let c3 = [(0.0, 0.0), p1, p2];
        let mut ha: Vec<(V, f64)> = (0..3).map(|k| { let (g, q) = (c3[k], c3[(k + 1) % 3]); side([at(g.0, g.1, 0.0), at(q.0, q.1, 0.0), at(g.0, g.1, 0.31)], mid) }).collect();
        ha.push((e * -1.0, -e.dot(st))); ha.push((e, e.dot(st) + 0.31));
        let bm = Vec3::new((wedge[1].0 + wedge[2].0) / 3., (wedge[1].1 + wedge[2].1) / 3., 0.0);
        let g = |k: usize, h: f64| Vec3::new(wedge[k].0, wedge[k].1, h);
        let mut hb: Vec<(V, f64)> = (0..3).map(|k| side([g(k, -0.5), g((k + 1) % 3, -0.5), g(k, 0.5)], bm)).collect();
        hb.push((up, 0.5)); hb.push((up * -1.0, 0.5));
        let (va, vb) = (hull_volume(&ha), hull_volume(&hb));
        let lap = hull_volume(&ha.iter().chain(&hb).copied().collect::<Vec<_>>());
        for (op, owed) in [("A+B", va + vb - lap), ("A-B", va - lap), ("B-A", vb - lap), ("A.B", lap)] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op { "A+B" => crate::union(&ba, &bb, tol), "A-B" => crate::subtract(&ba, &bb, tol), "B-A" => crate::subtract(&bb, &ba, tol), _ => crate::intersect(&ba, &bb, tol) }));
            let said = match got {
                Err(_) => "PANIC".to_owned(),
                Ok(Ok(crate::BooleanResult::Empty)) => if owed.abs() < 1e-6 { "right-empty".into() } else { format!("WRONG empty, owed {owed}") },
                Ok(Ok(crate::BooleanResult::Body(g))) => match crate::mass_properties(&g.body, tol, crate::test_support::resolution(1e-6)).map(|m| m.met().map(|m| m.volume)) {
                    Ok(Ok(v)) => if (v - owed).abs() < 1e-5 { "right".into() } else { format!("WRONG {v} owed {owed}") },
                    _ => "NOVOLUME".into() },
                Ok(Err(e)) => format!("refused {}", format!("{e:?}").chars().take(230).collect::<String>()),
            };
            println!("BODY {i} {op} d={d:.1} s0={:.1} o={o:.1} high={high} th={th:.2} sec={sec:.2} wid={wid:.2} w={w:.2} a={a:.2}: {said}", s0 * d);
        }
    }); });
}
fn state_as_cubics_n(a: &mut Body<f64>, e: V, tol: Tol) { state_as_cubics_of(a, e, tol, 3) }

/// The sweep's loop on one face: read, split, read both pieces again.
#[test]
fn rv2_loop() {
    let ps = poses(21, count(), false);
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let idx = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(p) = ps.get(i) else { break };
        let t = truth(p);
        let prof: Vec<_> = p.poly.iter().map(|&(x, y)| (x * z, y * z)).collect();
        let body = fx::prism_z::<f64>(&prof, 0.0, 1.0, tol).body;
        let face = fx::face_facing(&body, 1.0);
        let surface = body.face(face).unwrap().surface().unwrap().clone();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let start = Point3::new(p.from.0 * z, p.from.1 * z, 1.0 + p.high * z);
        let d = Vec3::new(p.th.cos(), p.th.sin(), 0.0) - n * (p.high / p.d);
        let d = d / d.norm();
        let (c, t1) = if i % 2 == 0 { (geom::Curve3::line(start, geom_core::UnitVec3::squared(d)), 0.3) } else {
            let ctl: Vec<_> = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].iter().map(|s| start + d * (s * 0.3)).collect();
            let k = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3).unwrap();
            (geom::Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(k, ctl, vec![1.0; 4]).unwrap())), 1.0)
        };
        let mut todo = vec![(0.0, t1)];
        let (mut at, mut ins, mut refused, mut reads) = (vec![], vec![], vec![], 0);
        while let Some((a, b)) = todo.pop() {
            reads += 1;
            if reads > 60 { refused.push("ENDLESS".to_owned()); break; }
            match wall_crossing(&body, face, Operand::B, &surface, &c, a, b, band, &super::door_escalates) {
                Ok(SpanVerdict::Pierce { t, p: q, at: on }) => {
                    let s = (q - start).norm() / z;
                    if matches!(on, StandsOn::In(_)) { ins.push(s) } else { at.push(s) }
                    todo.push((a, t)); todo.push((t, b));
                }
                Ok(SpanVerdict::NoInterior | SpanVerdict::Elsewhere | SpanVerdict::OffFace | SpanVerdict::LiesOn | SpanVerdict::Miss) => {}
                Ok(o) => refused.push(format!("{o:?}")),
                Err(e) => refused.push(format!("{e:?}").chars().take(150).collect()),
            }
        }
        at.sort_by(f64::total_cmp);
        let clear = t.vgap > 12.0 && t.start_gap > 12.0 && t.cross.windows(2).all(|w| w[1] - w[0] > 12.0) && t.cross.iter().all(|s| (s - p.d).abs() > 14.0);
        let want: Vec<f64> = t.cross.iter().copied().filter(|s| *s < p.d).collect();
        let same = want.len() == at.len() && want.iter().zip(&at).all(|(a, b)| (a - b).abs() < 1.5);
        let v = if refused.iter().any(|r| r == "ENDLESS") { "ENDLESS" } else if !refused.is_empty() { "refused" } else if same && ins.is_empty() { "all" } else { "DIFFERS" };
        println!("LOOP {i} {} clear={clear} want{} {v} reads={reads} d={:.1} vgap={:.1} sgap={:.1} cross={:.1?} at={at:.1?} in={ins:.1?} {refused:?}", if i % 2 == 0 { "line" } else { "cubic" }, want.len(), p.d, t.vgap, t.start_gap, t.cross);
    }); });
}
