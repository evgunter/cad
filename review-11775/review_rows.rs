//! Reviewer's harness. `wall seed n`: the nets of random lofts, for `walls.py`.
//! `bool seed n`: random lofts with random partners under a random rigid
//! motion: four operations, both orders, tier 3, and the volumes; `RV_FAM`,
//! `RV_SHARED` (1: on the loft's rim, 0: through it), `RV_OPS` (of 012345),
//! `RV_PART`, `RV_STILL` fix the loft's family, the partner's kind and no motion.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{finished, revolved_about_y, brick};
use sweep::{LoftMatch, Revolution, loft_body};
use topo::{AtRestBody, Body};

struct Draw(u64);
impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.unit() }
    fn pick(&mut self, n: usize) -> usize { ((self.unit() * n as f64) as usize).min(n - 1) }
}
type P = (f64, f64);
/// A side from `a` to `b` of signed sweep `s` (0: a line), or a full turn about `c`.
#[derive(Clone, Copy, Debug)]
enum Side { Line(P, P), Arc { c: P, r: f64, t0: f64, s: f64 } }
impl Side {
    fn new(a: P, b: P, s: f64) -> Side {
        if s == 0.0 { return Side::Line(a, b) }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let ch = dx.hypot(dy);
        let r = ch / (2.0 * (s.abs() / 2.0).sin());
        let rise = r * (s.abs() / 2.0).cos() * s.signum();
        let c = ((a.0 + b.0) / 2.0 - dy / ch * rise, (a.1 + b.1) / 2.0 + dx / ch * rise);
        Side::Arc { c, r, t0: (a.1 - c.1).atan2(a.0 - c.0), s }
    }
    fn at(self, u: f64) -> P {
        match self {
            Side::Line(a, b) => (a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1)),
            Side::Arc { c, r, t0, s } => {
                let m = (s.abs() / (FRAC_PI_2 * 1.0625)).ceil().max(1.0);
                let k = (u * m).floor().clamp(0.0, m - 1.0);
                let h = s / m;
                let t = t0 + (k + 0.5) * h + 2.0 * ((2.0 * (u * m - k) - 1.0) * (h / 4.0).tan()).atan();
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            }
        }
    }
}
struct Loft { sides: Vec<Vec<Vec<Side>>>, zs: Vec<f64>, deg: usize, text: String }
fn turn(l: &[Side]) -> ProfileLoop<f64> {
    if let [Side::Arc { c, r, t0, s }] = *l {
        let arc = Arc2 { centre: Point2::new(c.0, c.1), radius: r, sweep: s };
        return <ProfileLoop<f64> as RawLoop<f64>>::new(vec![(Point2::new(c.0 + r * t0.cos(), c.1 + r * t0.sin()), Segment::Arc(arc))]);
    }
    bulge_loop(l.iter().map(|s| { let a = s.at(0.0); (Point2::new(a.0, a.1), match s { Side::Line(..) => 0.0, Side::Arc { s, .. } => (s / 4.0).tan() }) }).collect())
}
fn circle(r: f64, c: P, start: f64, arcs: usize) -> Vec<Side> {
    (0..arcs).map(|k| Side::Arc { c, r, t0: start + TAU * k as f64 / arcs as f64, s: TAU / arcs as f64 }).collect()
}
fn ring(q: &[P], sweeps: &[f64]) -> Vec<Side> {
    (0..q.len()).map(|i| Side::new(q[i], q[(i + 1) % q.len()], sweeps[i])).collect()
}
impl Loft {
    /// The section curves and `v` nodes give the wall; here at height `z`, for
    /// a loft whose basis is Lagrange's (degree one less than the sections) or
    /// slabs. The nodes are the body's own.
    fn slice(&self, vs: &[f64], z: f64, l: usize, per: usize) -> Vec<P> {
        let n = self.zs.len();
        let basis: Vec<(usize, f64)> = if self.deg == 1 {
            let s = (0..n - 2).take_while(|&s| z > self.zs[s + 1]).count();
            let x = (z - self.zs[s]) / (self.zs[s + 1] - self.zs[s]);
            vec![(s, 1.0 - x), (s + 1, x)]
        } else {
            let lag = |k: usize, v: f64| (0..n).filter(|&j| j != k).map(|j| (v - vs[j]) / (vs[k] - vs[j])).product::<f64>();
            let height = |v: f64| (0..n).map(|k| self.zs[k] * lag(k, v)).sum::<f64>();
            let (mut a, mut b) = (0.0, 1.0);
            for _ in 0..60 { let m = (a + b) / 2.0; if height(m) < z { a = m } else { b = m } }
            (0..n).map(|k| (k, lag(k, a))).collect()
        };
        let mut out = vec![];
        for j in 0..self.sides[0][l].len() {
            for i in 0..per {
                let u = i as f64 / per as f64;
                out.push(basis.iter().fold((0.0, 0.0), |p, &(k, w)| { let q = self.sides[k][l][j].at(u); (p.0 + w * q.0, p.1 + w * q.1) }));
            }
        }
        out
    }
    fn build(&self, tol: Tol) -> Result<sweep::Lofted<f64>, sweep::LoftError> {
        let sections: Vec<Vec<ProfileLoop<f64>>> = self.sides.iter().map(|s| s.iter().map(|l| turn(l)).collect()).collect();
        let places = sweep::test_support::stacked_at(&self.zs);
        loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, self.deg, tol)
    }
}
fn inside(poly: &[P], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let ((xi, yi), (xj, yj)) = (poly[i], poly[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi { c = !c }
        j = i;
    }
    c
}
fn loft(d: &mut Draw, fam: usize) -> Loft {
    let n = 2 + d.pick(if fam == 5 { 5 } else { 2 });
    let mut zs: Vec<f64> = vec![0.0];
    for _ in 1..n { zs.push(zs.last().unwrap() + d.of(0.7, 1.3)) }
    let deg = if d.pick(3) == 0 { 1 } else { n - 1 };
    let drawn = 1 + d.pick(3);
    let arcs = std::env::var("RV_ARCS").ok().map_or(drawn, |x| x.parse().unwrap());
    let start = [0.0, d.of(-3.0, 3.0), FRAC_PI_2][d.pick(3)];
    let same = d.pick(2) == 0;
    let hole = d.pick(4) == 0 && fam != 2;
    let (lx, ly) = if d.pick(2) == 0 { (0.0, 0.0) } else { (d.of(-0.3, 0.3), d.of(-0.3, 0.3)) };
    let base = [d.of(0.2, 2.6), d.of(-0.9, 1.4), 0.0, d.of(-0.9, 1.4)];
    let sides: Vec<Vec<Vec<Side>>> = (0..n).map(|k| {
        let r = if k == 0 || d.pick(4) == 0 { 1.0 } else { d.of(0.7, 1.3) };
        let c = (lx * k as f64, ly * k as f64);
        let mut s = vec![match fam {
            0 => circle(r, c, start, arcs),
            1 | 5 => {
                let q = [(c.0 - r, c.1 - r), (c.0 + r, c.1 - r), (c.0 + r, c.1 + r), (c.0 - r, c.1 + r)];
                let sw = if same { base } else { [d.of(0.0, 2.8), [0.0, d.of(-0.9, 1.4)][d.pick(2)], 0.0, d.of(0.0, 1.4)] };
                ring(&q, &sw)
            }
            2 => { // a disc cut by an upright chord, a wide arc
                let h = if same { base[0].max(0.6) } else { d.of(0.6, 2.7) };
                let (a, b) = ((c.0 + r * h.cos(), c.1 - r * h.sin()), (c.0 + r * h.cos(), c.1 + r * h.sin()));
                vec![Side::Arc { c, r, t0: -h, s: 2.0 * h }, Side::Line(b, a)]
            }
            _ => { // a stadium: tangent joints
                let w = 0.5 * r;
                vec![Side::Line((c.0 - w, c.1 - r), (c.0 + w, c.1 - r)), Side::Arc { c: (c.0 + w, c.1), r, t0: -FRAC_PI_2, s: PI },
                     Side::Line((c.0 + w, c.1 + r), (c.0 - w, c.1 + r)), Side::Arc { c: (c.0 - w, c.1), r, t0: FRAC_PI_2, s: PI }]
            }
        }];
        if hole {
            let mut h = circle(0.35 * r, (c.0 + 0.1, c.1), start, arcs);
            // A hole is written either way round: here clockwise.
            h = h.iter().rev().map(|x| match *x { Side::Arc { c, r, t0, s } => Side::Arc { c, r, t0: t0 + s, s: -s }, l => l }).collect();
            s.push(h);
        }
        s
    }).collect();
    let text = format!("fam {fam} n {n} deg {deg} arcs {arcs} start {start:.3} same {same} hole {hole} lean {lx:.3} {ly:.3}");
    Loft { sides, zs, deg, text }
}

/// A partner in the loft's own frame: its body and its membership.
struct Partner { body: Body<f64>, holds: Box<dyn Fn(Vec3<f64>) -> bool>, text: String }
/// Turned about `axis` through `at`: `y ↦ axis`, the profile's `y` along it.
fn revolved(chain: Vec<(P, f64)>, at: Vec3<f64>, axis: Vec3<f64>, spin: f64, tol: Tol) -> Body<f64> {
    let b = revolved_about_y(chain.into_iter().map(|(p, b)| (Point2::new(p.0, p.1), b)).collect(), Revolution::Full, tol);
    let y = Vec3::unit_y();
    let ax = y.cross(axis);
    let ang = ax.norm().atan2(y.dot(axis));
    let rot = if ax.norm() < 1e-12 { if y.dot(axis) > 0.0 { Affine3::identity() } else { Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI) } } else { Affine3::rotation_about_axis(Point3::origin(), ax / ax.norm(), ang) };
    let m = Affine3::translation(at) * rot * Affine3::rotation_about_axis(Point3::origin(), y, spin);
    let b = finished("partner", b, tol);
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).unwrap()
}
fn partner(d: &mut Draw, l: &Loft, kind: usize, tol: Tol) -> Partner {
    let v = |x, y, z| Vec3::new(x, y, z);
    let top = *l.zs.last().unwrap();
    // The rim it stands on: at the foot (z = 0) or the top, or through the wall.
    let place = d.pick(4);
    let axis_cyl = |p: Vec3<f64>, at: Vec3<f64>, ax: Vec3<f64>| { let q = p - at; let h = q.dot(ax); (h, (q - ax * h).norm()) };
    let spin = d.of(-3.0, 3.0);
    let along = [v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), v(0.36, 0.48, 0.8), { let a = d.of(0.0, TAU); v(a.cos(), a.sin(), 0.0) }][d.pick(4)];
    let on = l.sides[0][0][0].at(d.of(0.1, 0.9));
    // For circles: centred under the loft's foot with the rim shared.
    let shared = match std::env::var("RV_SHARED").as_deref() { Ok("1") => true, Ok("0") => false, _ => place == 0 };
    let c0 = match l.sides[0][0][0] { Side::Arc { c, r, .. } => (v(c.0, c.1, 0.0), r), _ => (v(0.0, 0.0, 0.0), 1.0) };
    let mid = v(on.0, on.1, top * d.of(0.0, 1.0));
    match kind {
        0 => {
            let h = [d.of(0.2, 0.7), d.of(0.2, 0.7), d.of(0.2, 0.7)];
            let c = if shared { v(on.0, on.1, -h[2]) } else { mid };
            let b = brick::<f64>((c.x - h[0], c.x + h[0]), (c.y - h[1], c.y + h[1]), (c.z - h[2], c.z + h[2]), tol);
            Partner { body: b, holds: Box::new(move |p| (p.x - c.x).abs() < h[0] && (p.y - c.y).abs() < h[1] && (p.z - c.z).abs() < h[2]), text: format!("box shared {shared} at {c:?} half {h:?}") }
        }
        1 | 2 => {
            // A cylinder (1) or a frustum (2), radius `r1` at the top, `r0` at the foot.
            let (at, ax, r0, r1, h) = if shared {
                let h = d.of(0.5, 1.5);
                (c0.0 - v(0.0, 0.0, h), v(0.0, 0.0, 1.0), if kind == 1 { c0.1 } else { c0.1 * d.of(0.6, 1.4) }, c0.1, h)
            } else {
                let h = d.of(0.6, 3.0);
                let r = d.of(0.15, 0.7);
                (mid - along * (h * d.of(0.2, 0.8)), along, r, if kind == 1 { r } else { r * d.of(0.4, 1.6) }, h)
            };
            let b = revolved(vec![((0.0, 0.0), 0.0), ((r0, 0.0), 0.0), ((r1, h), 0.0), ((0.0, h), 0.0)], at, ax, spin, tol);
            Partner { body: b, holds: Box::new(move |p| { let (y, r) = axis_cyl(p, at, ax); y > 0.0 && y < h && r < r0 + (r1 - r0) * y / h }), text: format!("cone{kind} shared {shared} at {at:?} ax {ax:?} r {r0} {r1} h {h}") }
        }
        3 => {
            let (at, r) = if shared { let dz = d.of(-0.6, 0.6); (c0.0 + v(0.0, 0.0, dz), c0.1.hypot(dz)) } else { (mid, d.of(0.2, 0.9)) };
            let b = revolved(vec![((0.0, -r), 1.0), ((0.0, r), 0.0)], at, v(0.0, 0.0, 1.0), spin, tol);
            Partner { body: b, holds: Box::new(move |p| (p - at).norm() < r), text: format!("ball shared {shared} at {at:?} r {r}") }
        }
        4 => {
            let r = d.of(0.1, 0.35);
            let (at, big, ax) = if shared {
                let a = d.of(0.0, TAU);
                (c0.0 - v(0.0, 0.0, r * a.sin()), c0.1 - r * a.cos(), v(0.0, 0.0, 1.0))
            } else { (mid, d.of(0.5, 1.2), along) };
            let b = revolved(vec![((big + r, 0.0), 1.0), ((big - r, 0.0), 1.0)], at, ax, spin, tol);
            Partner { body: b, holds: Box::new(move |p| { let (y, q) = axis_cyl(p, at, ax); (q - big).hypot(y) < r }), text: format!("torus shared {shared} at {at:?} ax {ax:?} R {big} r {r}") }
        }
        6 => {
            // A loft whose top section is this one's foot, side for side, over
            // another outline of the same family: every rim is shared.
            let fam: usize = std::env::var("RV_FAM").unwrap().parse().unwrap();
            let h = d.of(0.6, 1.4);
            let o = loft(d, fam);
            let foot = o.sides[1][0].clone();
            let same = foot.len() == l.sides[0][0].len();
            let o = Loft { sides: vec![vec![if same { foot } else { l.sides[0][0].clone() }], vec![l.sides[0][0].clone()]], zs: vec![-h, 0.0], deg: 1, text: String::new() };
            // Where the two walls' slopes out of each shared rim cross: a turn.
            for j in 0..l.sides[0][0].len() {
                let gap = |u: f64| {
                    let (e, at) = (1e-6, |s: &Side, u: f64| s.at(u));
                    let (rim, up, down) = (l.sides[0][0][j], l.sides[1][0][j], o.sides[0][0][j]);
                    let (a, b) = (at(&rim, u - e), at(&rim, u + e));
                    let (tx, ty) = (b.0 - a.0, b.1 - a.1);
                    let n = (ty / tx.hypot(ty), -tx / tx.hypot(ty));
                    let (p, q, r) = (at(&rim, u), at(&up, u), at(&down, u));
                    ((q.0 - p.0) * n.0 + (q.1 - p.1) * n.1) / (l.zs[1] - l.zs[0]) - ((p.0 - r.0) * n.0 + (p.1 - r.1) * n.1) / h
                };
                let v: Vec<f64> = (0..=400).map(|i| gap(1e-5 + (1.0 - 2e-5) * i as f64 / 400.0)).collect();
                let turns: Vec<f64> = (0..400).filter(|&i| v[i] * v[i + 1] < 0.0).map(|i| (i as f64 + v[i] / (v[i] - v[i + 1])) / 400.0).collect();
                let most = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
                println!("  SHOULD side {j} {} turns {turns:.4?} ends {:.2e} {:.2e} most {most:.2e}", if matches!(l.sides[0][0][j], Side::Arc { .. }) { "arc" } else { "line" }, v[0], v[400]);
            }
            let b = o.build(tol).expect("the foot builds").body.into_body();
            Partner { body: b, holds: Box::new(move |p| p.z > -h && p.z < 0.0 && inside(&o.slice(&[0.0, 1.0], p.z, 0, 48), p.x, p.y)), text: format!("the outline's own foot, h {h}") }
        }
        _ => {
            // Another loft: round, leaning, standing under this one's foot or across it.
            let r1 = d.of(0.6, 1.2);
            let (lx, ly) = (d.of(-0.4, 0.4), d.of(-0.4, 0.4));
            let arcs = 1 + d.pick(3);
            let st = d.of(-3.0, 3.0);
            let h = d.of(0.6, 1.4);
            let (top_c, top_r) = if shared { ((c0.0.x, c0.0.y), c0.1) } else { ((on.0, on.1), d.of(0.3, 0.8)) };
            let z1 = if shared { 0.0 } else { d.of(0.3, 1.0) * top };
            let o = Loft { sides: vec![vec![circle(r1 * top_r, (top_c.0 + lx, top_c.1 + ly), st, arcs)], vec![circle(top_r, top_c, st, arcs)]], zs: vec![z1 - h, z1], deg: 1, text: String::new() };
            let b = o.build(tol).unwrap().body.into_body();
            let text = format!("loft shared {shared} z1 {z1} h {h} r {} {top_r} lean {lx} {ly} arcs {arcs} start {st}", r1 * top_r);
            Partner { body: b, holds: Box::new(move |p| { let x = (p.z - z1 + h) / h; x > 0.0 && x < 1.0 && (p.x - (top_c.0 + lx * (1.0 - x))).hypot(p.y - (top_c.1 + ly * (1.0 - x))) < r1 * top_r + (top_r - r1 * top_r) * x }), text }
        }
    }
}

/// The chart normal of `s` at `p`, or at `uv` on a spline.
fn chart_normal(s: &geom::Surface<f64>, p: Point3<f64>, uv: Option<Point2<f64>>) -> Option<Vec3<f64>> {
    use geom::Surface as S;
    let radial = |f: &geom::Frame<f64>| { let d = p - f.origin(); let h = d.dot(f.axis()); let w = d - f.axis() * h; (w / w.norm(), h, w.norm()) };
    Some(match s {
        S::Plane { frame, .. } => frame.axis(),
        S::Cylinder { frame, .. } => radial(frame).0,
        S::Cone { frame, slope } => { let (sa, ca) = slope.sin_cos(); let (w, h, _) = radial(frame); w * ca - frame.axis() * (sa * h.signum()) }
        S::Sphere { frame, .. } => (p - frame.origin()).normalize(),
        S::Torus { frame, .. } => { let (w, h, r) = radial(frame); let (big, _) = s.revolved_radii(); (w * (r - big) + frame.axis() * h).normalize() }
        S::Nurbs(_) => { let q = uv?; let n = s.normal(q.x, q.y); n / n.norm() }
        _ => return None,
    })
}
/// The edges whose two faces turn between convex and concave inside them:
/// the least and the greatest sine at 400 places clear of the ends.
fn turns(b: &Body<f64>, least: f64) -> Vec<String> {
    let mut out = vec![];
    for (k, e) in b.edges() {
        let Ok(c) = b.stored_curve(k) else { continue };
        let ((t0, t1), carrier) = (c.params(), c.carrier());
        let sides = [e.he_plus, e.he_minus].map(|h| { let f = b.face_of_half_edge(h).unwrap(); (b.get_face(f).unwrap().sense, b.face_surface(f), b.pcurve(h)) });
        let (mut lo, mut hi, mut at) = (0.0f64, 0.0f64, 0.0);
        for i in 1..400 {
            let t = t0 + (t1 - t0) * i as f64 / 400.0;
            let p = carrier.eval(t);
            let h = 1e-6 * (t1 - t0);
            let tau = (carrier.eval(t + h) - carrier.eval(t - h)).normalize();
            let n = [0, 1].map(|s: usize| sides[s].1.as_ref().ok().and_then(|f| chart_normal(f, p, sides[s].2.map(|c| c.pcurve().eval(t)))).map(|n| geom_brep::OutwardNormal::from_chart(n, sides[s].0).vec()));
            let [Some(a), Some(b)] = n else { continue };
            let x = a.cross(b).dot(tau);
            if x < lo { lo = x; at = t }
            hi = hi.max(x);
        }
        if lo < -least && hi > least { out.push(format!("edge {k:?} sine {lo:.3e} .. {hi:.3e}, least at {at:.4} of [{t0:.4}, {t1:.4}] {:?}", sides.map(|s| s.1.map(|f| f.kind()).ok()))) }
    }
    out
}

/// Every stored row, by its half-edge: its kind, its bits' hash, its
/// certificate's envelope, and how far a fresh derivation of it is (`fresh`),
/// or how that refuses.
fn rows(seed: u64, op: &str, b: &Body<f64>, tol: Tol) {
    use std::hash::{Hash, Hasher};
    use topo::construction::Construct;
    let hash = |t: &str| { let mut h = std::hash::DefaultHasher::new(); t.hash(&mut h); h.finish() };
    let band = geom_core::Band::linear(tol).unwrap();
    for (he, _) in b.half_edges() {
        let Some(row) = b.pcurve(he) else { continue };
        let face = b.face_of_half_edge(he).unwrap();
        let spline = b.face_surface(face).unwrap().spline_chart().is_some();
        if !spline { continue }
        let text = format!("{:?}", row.pcurve());
        let kind = text.split(['(', ' ', '{']).next().unwrap().to_owned();
        let (t0, t1) = row.params();
        let mut bare: Body<f64> = b.clone();
        bare.detach_pcurve(he);
        let fresh = match topo::pcurve_of(&bare, he, band) {
            Ok(p) => { let same = format!("{p:?}") == text; let far = (0..=16).map(|k| { let t = t0 + (t1 - t0) * k as f64 / 16.0; p.eval(t).distance(row.pcurve().eval(t)) }).fold(0.0, f64::max); format!("fresh {} {far:.1e}", if same { "same" } else { "other" }) }
            Err(e) => format!("fresh REFUSED {:.150}", format!("{e:?}")),
        };
        println!("  ROW {seed} {op} {he:?} {kind} {:016x} joint {:?} envelope {:.3e} {fresh}", hash(&text), b.joint(he), row.certificate().envelope);
    }
}

fn volume(b: &AtRestBody<f64>, tol: Tol) -> Result<(f64, f64), String> {
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("{e:?}"))
}
fn halton(mut i: usize, b: usize) -> f64 { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= b as f64; r += f * (i % b) as f64; i /= b } r }

fn boolean(seed: u64, tol: Tol) {
    let env = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<usize>().ok());
    let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
    let fam = env("RV_FAM").unwrap_or([0, 0, 1, 2, 3][d.pick(5)]);
    let kind = env("RV_PART").unwrap_or(d.pick(6));
    let l = loft(&mut d, fam);
    let made = match l.build(tol) { Ok(b) => b, Err(e) => return println!("CASE {seed} | {} | NOLOFT {:.200}", l.text, format!("{e:?}")) };
    let vs = made.section_params.clone();
    let p = partner(&mut d, &l, kind, tol);
    let motion = Affine3::translation(Vec3::new(d.of(-3.0, 3.0), d.of(-3.0, 3.0), d.of(-3.0, 3.0))) * Affine3::rotation_about_axis(Point3::origin(), { let w = Vec3::new(d.of(-1.0, 1.0), d.of(-1.0, 1.0), d.of(-1.0, 1.0)); w / w.norm() }, d.of(-3.0, 3.0));
    let motion = if env("RV_STILL").is_some() { Affine3::identity() } else { motion };
    let m = geom_core::test_support::rigid(&motion, tol);
    let a = made.body;
    let b = finished("partner", p.body, tol);
    let (a, b) = (topo::transform_rigid(&a, &m), topo::transform_rigid(&b, &m));
    let (Ok(a), Ok(b)) = (a, b) else { return println!("CASE {seed} | {} | NOMOVE", l.text) };
    let (a, b) = (finished("a", a, tol), finished("b", b, tol));
    // The oracle: V(A ∩ B) by a quasi-random sum over the loft's box, in the still frame.
    let (mut hits, mut own) = (0usize, 0usize);
    const N: usize = 60_000;
    let (w, top) = (4.0, *l.zs.last().unwrap());
    const SLICES: usize = 300;
    for i in 0..SLICES {
        let z = (i as f64 + 0.5) / SLICES as f64 * top;
        let outline: Vec<Vec<P>> = (0..l.sides[0].len()).map(|k| l.slice(&vs, z, k, 48)).collect();
        for j in 0..N / SLICES {
            let k = i * (N / SLICES) + j + 1;
            let (x, y) = (w * (halton(k, 2) - 0.5) , w * (halton(k, 3) - 0.5));
            let _ = own;
            if inside(&outline[0], x, y) && !outline[1..].iter().any(|h| inside(h, x, y)) { own += 1; if (p.holds)(Vec3::new(x, y, z)) { hits += 1 } }
        }
    }
    let cell = w * w * top / N as f64;
    let (oa, oi) = (own as f64 * cell, hits as f64 * cell);
    let sd = |n: usize| cell * (n as f64).sqrt().max(1.0);
    let (Ok(va), Ok(vb)) = (volume(&a, tol), volume(&b, tol)) else { return println!("CASE {seed} | {} | NOVOL {:?}", l.text, volume(&a, tol)) };
    for (w, b) in [("A", &a), ("B", &b)] { for x in turns(b, 1e-4) { println!("  TURNS {seed} {w} {x}") } }
    let what = format!("CASE {seed} | {} | {}", l.text, p.text);
    println!("{what} | A {:.12} ±{:.1e} sampled {oa:.4} | B {:.12} ±{:.1e}", va.0, va.1, vb.0, vb.1);
    if (va.0 - oa).abs() > va.1 + 6.0 * sd(own) + 0.02 * va.0 { println!("  WRONG-LOFT {seed} {} {oa}", va.0) }
    let mut got: Vec<Option<(f64, f64)>> = vec![];
    let only = std::env::var("RV_OPS").unwrap_or_else(|_| "012345".into());
    for (i, (op, swap)) in [("U", 0), ("U", 1), ("I", 0), ("I", 1), ("A-B", 0), ("B-A", 1)].into_iter().enumerate() {
        if !only.contains(&i.to_string()) { got.push(None); continue }
        let (x, y) = if swap == 0 { (&a, &b) } else { (&b, &a) };
        let t = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op { "U" => topo::union(x, y, tol), "I" => topo::intersect(x, y, tol), _ => topo::subtract(x, y, tol) }));
        let ms = t.elapsed().as_millis();
        let line = match r {
            Err(e) => { got.push(None); format!("PANIC {:.200}", e.downcast_ref::<String>().cloned().unwrap_or_default()) }
            Ok(Err(e)) => { got.push(None); format!("ERR {:.700}", format!("{e:?}").replace('\n', " ")) }
            Ok(Ok(r)) => match r.body() {
                None => { got.push(Some((0.0, 0.0))); "EMPTY".to_owned() }
                Some(o) => {
                    let t3 = topo::validate_geometric(&o.body, tol).err().map(|e| format!("{e:?}"));
                    let v = volume(&o.body, tol);
                    got.push(v.as_ref().ok().copied());
                    rows(seed, &format!("{op}{swap}"), &o.body, tol);
                    for x in turns(&o.body, 1e-4) { println!("  TURNS {seed} {op}{swap} {x}") }
                    format!("{} f {} e {} v {}{}", match &v { Ok(v) => format!("V {:.12} ±{:.1e}", v.0, v.1), Err(e) => format!("NOVOL {e:.120}") }, o.body.faces().count(), o.body.edges().count(), o.body.vertices().count(), t3.map_or(String::new(), |e| format!(" TIER3 {e:.200}")))
                }
            },
        };
        println!("  {seed} {op}{swap} {ms}ms {line}");
    }
    // What each result says V(A ∩ B) is.
    let says = [got[0].map(|u| (va.0 + vb.0 - u.0, u.1 + va.1 + vb.1)), got[1].map(|u| (va.0 + vb.0 - u.0, u.1 + va.1 + vb.1)), got[2], got[3], got[4].map(|d| (va.0 - d.0, d.1 + va.1)), got[5].map(|d| (vb.0 - d.0, d.1 + vb.1))];
    let known: Vec<(usize, (f64, f64))> = says.iter().enumerate().filter_map(|(i, s)| s.map(|s| (i, s))).collect();
    for &(i, s) in &known {
        if (s.0 - oi).abs() > s.1 + 6.0 * sd(hits) + 0.02 * oi { println!("  WRONG-SAMPLED {seed} op {i}: says {:.6} ±{:.1e}, sampled {oi:.4}", s.0, s.1) }
        for &(j, t) in &known { if j > i && (s.0 - t.0).abs() > s.1 + t.1 + 1e-9 { println!("  WRONG-IDENTITY {seed} ops {i} {j}: {:.12} {:.12}", s.0, t.0) } }
    }
    println!("  {seed} END ok {} of 6 meet {oi:.4}", known.len());
}

fn net(seed: u64, tol: Tol) {
    let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
    let fam = d.pick(6);
    let mut l = loft(&mut d, fam);
    if fam == 4 { // arcs near nothing, near a half turn and past it, one arc and its chord
        let sweeps: Vec<f64> = l.zs.iter().map(|_| [1e-3, 1e-5, 0.02, PI - 1e-9, PI, PI + 0.1, 5.0, 6.1][d.pick(8)]).collect();
        l.sides = sweeps.iter().map(|&s| vec![vec![Side::Arc { c: (0.0, 0.0), r: 1.0 / (s / 2.0).sin().abs().max(0.05), t0: -s / 2.0, s }, { let r = 1.0 / (s / 2.0).sin().abs().max(0.05); Side::Line((r * (s / 2.0).cos(), r * (s / 2.0).sin()), (r * (s / 2.0).cos(), -r * (s / 2.0).sin())) }]]).collect();
        l.text = format!("dee sweeps {sweeps:?} deg {}", l.deg);
    }
    if let Ok(by) = std::env::var("RV_NEAR") {
        // Sections of a few angles, each nudged so that its arc's crown moves
        // by up to `by`·ε: past the limit unless the nudges are forgiven.
        let by: f64 = by.parse().unwrap();
        let n = 4 + d.pick(5);
        let few = [d.of(0.3, 1.6), if std::env::var_os("RV_WIDE").is_some() { d.of(3.3, 4.8) } else { d.of(1.7, 3.0) }, d.of(-0.9, -0.3)];
        let few = if d.pick(3) == 0 { [few[0], few[0] * 0.7, few[2]] } else { few };
        let chain = d.pick(4) == 0;
        l.zs = vec![0.0]; for _ in 1..n { let z = l.zs.last().unwrap() + d.of(0.3, 1.5); l.zs.push(z) }
        l.deg = 2 + d.pick(2);
        let mut run = 0.0;
        l.sides = (0..n).map(|k| {
            let r = d.of(0.5, 1.6);
            let q = [(-r, -r), (r, -r * d.of(0.5, 1.0)), (r * d.of(0.9, 1.3), r), (-r, r)];
            let a = few[d.pick(3)];
            let chord = (q[2].0 - q[1].0).hypot(q[2].1 - q[1].1);
            // The crown stands chord/2·tan(a/4) off the chord.
            let nudge = d.of(-1.0, 1.0) * by * tol.eps() * 8.0 / chord * (a / 4.0).cos().powi(2);
            run += nudge.abs();
            vec![ring(&q, &[0.0, if chain { few[0] + run } else { a + nudge }, 0.0, 0.0])]
        }).collect();
        l.text = format!("near {by} chain {chain} n {n} deg {} few {few:?}", l.deg);
    }
    let made = match l.build(tol) { Ok(b) => b, Err(e) => return println!("{{\"seed\":{seed},\"text\":\"{}\",\"err\":\"{:.160}\"}}", l.text, format!("{e:?}").replace(['"', '\\', '\n'], "'")) };
    let sides: Vec<String> = l.sides.iter().map(|s| format!("[{}]", s.iter().map(|lp| format!("[{}]", lp.iter().map(|s| match s {
        Side::Line(a, b) => format!("[0,{:?},{:?},{:?},{:?}]", a.0, a.1, b.0, b.1), Side::Arc { c, r, t0, s } => format!("[1,{:?},{:?},{r:?},{t0:?},{s:?}]", c.0, c.1) }).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))).collect();
    let mut walls = vec![];
    for (li, lp) in made.side_faces.iter().enumerate() { for (j, subs) in lp.iter().enumerate() { for (q, slabs) in subs.iter().enumerate() { for (s, f) in slabs.iter().enumerate() {
        let Some(f) = f else { continue };
        let Ok(geom::Surface::Nurbs(n)) = made.body.face_surface(*f) else { continue };
        let ks = |k: Vec<f64>| format!("{k:?}");
        let pts: Vec<String> = n.control().iter().zip(n.weights()).map(|(p, w)| format!("[{:?},{:?},{:?},{w:?}]", p.x, p.y, p.z)).collect();
        walls.push(format!("{{\"at\":[{li},{j},{q},{s}],\"of\":{},\"pu\":{},\"pv\":{},\"ku\":{},\"kv\":{},\"net\":[{}]}}", subs.len(), n.knot_values_u().degree(), n.knot_values_v().degree(), ks(n.knot_values_u().values().to_vec()), ks(n.knot_values_v().values().to_vec()), pts.join(",")));
    } } } }
    println!("{{\"seed\":{seed},\"text\":\"{}\",\"deg\":{},\"zs\":{:?},\"vs\":{:?},\"sides\":[{}],\"walls\":[{}]}}", l.text, l.deg, l.zs, made.section_params, sides.join(","), walls.join(","));
}

/// A round loft leaning on a round foot, `d` from the pose where their walls
/// touch without turning: the union has a turn, twice, for `d > 0`, the
/// stretch between narrowing with it.
fn near(seed: u64, tol: Tol) {
    let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
    let kind = d.pick(3);
    let (lean, height, start) = (d.of(0.1, 0.5), d.of(0.6, 1.4), d.of(-3.0, 3.0));
    let past = 10f64.powf(d.of(-7.0, -1.5)) * [1.0, 1.0, 1.0, -1.0][d.pick(4)];
    let foot = if kind == 0 { 1.0 } else { d.of(0.7, 1.3) };
    // Along the rim the loft goes out by `lean cos θ + top − 1` over `height`,
    // and the foot runs on out by `(1 − foot) height`.
    let wide = d.pick(2) == 0;
    let out = (1.0 - foot) * height;
    let top = if wide { 1.0 + out + lean - past } else { 1.0 + out - lean + past };
    let arcs = 1 + d.pick(3);
    let l = Loft { sides: vec![vec![circle(1.0, (0.0, 0.0), start, arcs)], vec![circle(top, (lean, 0.0), start, arcs)]], zs: vec![0.0, height], deg: 1, text: String::new() };
    let a = match l.build(tol) { Ok(b) => b.body, Err(e) => return println!("NEAR {seed} NOLOFT {e:?}") };
    let b = if kind < 2 { finished("foot", revolved(vec![((0.0, 0.0), 0.0), ((foot, 0.0), 0.0), ((1.0, 1.0), 0.0), ((0.0, 1.0), 0.0)], Vec3::new(0.0, 0.0, -1.0), Vec3::unit_z(), d.of(-3.0, 3.0), tol), tol) }
        else { Loft { sides: vec![vec![circle(foot, (0.0, 0.0), start, arcs)], vec![circle(1.0, (0.0, 0.0), start, arcs)]], zs: vec![-1.0, 0.0], deg: 1, text: String::new() }.build(tol).unwrap().body };
    let motion = Affine3::translation(Vec3::new(d.of(-3.0, 3.0), d.of(-3.0, 3.0), d.of(-3.0, 3.0))) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.36, 0.48, 0.8), d.of(-3.0, 3.0));
    let m = geom_core::test_support::rigid(&motion, tol);
    let (a, b) = (finished("a", topo::transform_rigid(&a, &m).unwrap(), tol), finished("b", topo::transform_rigid(&b, &m).unwrap(), tol));
    let what = format!("NEAR {seed} foot {kind} {foot:.3} lean {lean:.3} height {height:.3} start {start:.3} arcs {arcs} wide {wide} past {past:.2e}");
    let t = std::time::Instant::now();
    match topo::union(&a, &b, tol) {
        Err(e) => println!("{what} {}ms ERR {:.260}", t.elapsed().as_millis(), format!("{e:?}")),
        Ok(r) => {
            let o = &r.body().unwrap().body;
            let ms = t.elapsed().as_millis();
            let say = topo::validate_geometric(o, tol).err().map_or(String::new(), |e| format!(" TIER3 {e:.200?}"));
            let v = [&a, &b, o].map(|x| volume(x, tol).unwrap_or((f64::NAN, 0.0)));
            let off = v[2].0 - v[0].0 - v[1].0;
            println!("{what} {ms}ms builds f {} e {} v {} volume off {off:.1e} of {:.1e}{say}", o.faces().count(), o.edges().count(), o.vertices().count(), v[0].1 + v[1].1 + v[2].1);
            for x in turns(o, (past.abs() / 20.0).max(3e-8)) { println!("  UNCUT {seed} {x}") }
        }
    }
}

/// A round loft with a round hole, its outer and inner circles drawn as `p` and
/// `q` arcs (0: no hole), against five partners at rest: no motion, no lean.
fn rings(tol: Tol) {
    let only = std::env::var("RV_WITH").ok();
    for (p, q) in [(1, 0), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2)] {
        let sec = |r: f64| { let mut s = vec![circle(r, (0.0, 0.0), 0.0, p)]; if q > 0 { s.push(circle(0.35, (0.0, 0.0), 0.0, q).iter().rev().map(|x| match *x { Side::Arc { c, r, t0, s } => Side::Arc { c, r, t0: t0 + s, s: -s }, l => l }).collect()) } s };
        let a = Loft { sides: vec![sec(1.0), sec(0.8)], zs: vec![0.0, 1.0], deg: 1, text: String::new() }.build(tol).unwrap().body;
        let round = |r0: f64, r1: f64, z0: f64, z1: f64, arcs: usize, st: f64| Loft { sides: vec![vec![circle(r0, (0.0, 0.0), st, arcs)], vec![circle(r1, (0.0, 0.0), st, arcs)]], zs: vec![z0, z1], deg: 1, text: String::new() }.build(tol).unwrap().body;
        let z = Vec3::unit_z();
        let partners: Vec<(&str, AtRestBody<f64>)> = vec![
            ("cylinder foot", finished("b", revolved(vec![((0.0, 0.0), 0.0), ((1.0, 0.0), 0.0), ((1.0, 1.0), 0.0), ((0.0, 1.0), 0.0)], z * -1.0, z, 0.7, tol), tol)),
            ("two-arc loft foot", round(0.7, 1.0, -1.0, 0.0, 2, 0.4)),
            ("one-arc loft foot", round(0.7, 1.0, -1.0, 0.0, 1, 0.0)),
            ("ball through the foot rim", finished("b", revolved(vec![((0.0, -1.25), 1.0), ((0.0, 1.25), 0.0)], z * -0.75, z, 0.7, tol), tol)),
            ("box across the wall", finished("b", brick::<f64>((0.5, 2.0), (-0.2, 0.3), (0.3, 0.7), tol), tol)),
        ];
        for (what, b) in &partners {
            if only.as_ref().is_some_and(|o| !what.contains(o.as_str())) { continue }
            for (op, r) in [("U", topo::union(&a, b, tol)), ("A-B", topo::subtract(&a, b, tol))] {
                println!("RINGS outer {p} hole {q} | {what} {op}: {:.200}", match r { Ok(r) => r.body().map_or("empty".into(), |o| format!("builds f {} V {:?}", o.body.faces().count(), volume(&o.body, tol))), Err(e) => format!("ERR {e:?}") });
            }
        }
    }
}

/// The other verbs on round lofts drawn as 1, 2 and 3 arcs: mesh, STEP text,
/// shell, a fillet of the top rim, a cut cut again, and two halves reunited.
fn verbs(tol: Tol) {
    let env = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<usize>().ok());
    for arcs in 1..=3 {
        if env("RV_ARCS").is_some_and(|a| a != arcs) { continue }
        for (shape, rs) in [("frustum", vec![1.0, 0.7]), ("cylinder", vec![1.0, 1.0]), ("vase", vec![1.0, 1.3, 0.9])] {
            let n = rs.len();
            let zs: Vec<f64> = (0..n).map(|k| k as f64).collect();
            let top = zs[n - 1];
            let l = Loft { sides: rs.iter().map(|&r| vec![circle(r, (0.0, 0.0), 0.0, arcs)]).collect(), zs, deg: n - 1, text: String::new() };
            let made = l.build(tol).unwrap();
            let a = made.body;
            let whole = volume(&a, tol).unwrap().0;
            let say = |what: &str, r: Result<String, String>| println!("VERB arcs {arcs} {shape} {what}: {}", r.unwrap_or_else(|e| format!("ERR {e:.170}")));
            let vol = |b: &AtRestBody<f64>| volume(b, tol).map(|v| format!("V {:.7} ±{:.0e} f {}{}", v.0, v.1, b.faces().count(), topo::validate_geometric(b, tol).err().map_or(String::new(), |e| format!(" TIER3 {e:?}"))));
            say("mesh", mesh::tessellate(&a, 1e-3, tol).map_err(|e| format!("{e:?}")).and_then(|m| mesh::validate::check_mesh(&m).map_err(|e| format!("{e:?}")).map(|_| format!("volume off {:.1e}", (mesh::validate::signed_volume(&m) - whole) / whole))));
            say("step", step_export::step_string(&a, &step_export::StepOptions::default(), tol).map(|s| format!("{} lines", s.lines().count())).map_err(|e| format!("{e:?}")));
            let up = a.faces().map(|(k, _)| k).find(|&k| matches!(a.face_surface(k), Ok(geom::Surface::Plane { frame, .. }) if frame.origin().z > top - 1e-9)).unwrap();
            say("shell open", topo::shell_open(&a, 0.05, &[up], tol, geom_core::WorkAllowance::ONE).map_err(|e| format!("{e:?}")).and_then(|r| vol(&r.body)));
            say("shell shut", topo::shell_open(&a, 0.05, &[], tol, geom_core::WorkAllowance::ONE).map_err(|e| format!("{e:?}")).and_then(|r| vol(&r.body)));
            let rim: Vec<topo::EdgeKey> = a.edges().filter(|(k, _)| a.stored_curve(*k).is_ok_and(|c| { let (p, q) = c.params(); [0.0, 0.3, 1.0].iter().all(|f| (c.carrier().eval(p + (q - p) * f).z - top).abs() < 1e-9) })).map(|(k, _)| k).collect();
            say("fillet top rim", sweep::blend::fillet_edges(&a, &rim, 0.05, tol).map_err(|e| format!("{e:?}")).and_then(|r| vol(&r.body)));
            let bx = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| finished("b", brick::<f64>(x, y, z, tol), tol);
            let get = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| r.map_err(|e| format!("{e:?}")).and_then(|r| r.body().map(|b| b.body.clone()).ok_or("empty".to_string()));
            for (name, tool) in [("across the seam", bx((0.4, 3.0), (-0.3, 0.25), (0.3, 0.6))), ("halves by z", bx((-3.0, 3.0), (-3.0, 3.0), (0.41, 9.0))), ("halves through the seam", bx((-3.0, 3.0), (0.0, 3.0), (-1.0, 9.0))), ("halves by x", bx((0.13, 3.0), (-3.0, 3.0), (-1.0, 9.0)))] {
                let (less, both) = (get(topo::subtract(&a, &tool, tol)), get(topo::intersect(&a, &tool, tol)));
                match (less, both) {
                    (Ok(p), Ok(q)) => {
                        say(&format!("{name}, less"), vol(&p)); say(&format!("{name}, meet"), vol(&q));
                        let (v, w) = (volume(&p, tol).unwrap_or((f64::NAN, 0.0)), volume(&q, tol).unwrap_or((f64::NAN, 0.0)));
                        println!("VERB arcs {arcs} {shape} {name}, sum off {:.1e} of {:.0e}", v.0 + w.0 - whole, v.1 + w.1);
                        say(&format!("{name}, reunited"), get(topo::union(&p, &q, tol)).and_then(|r| vol(&r)));
                        let slot = bx((-3.0, 3.0), (-0.11, 0.09), (0.15, 0.5));
                        say(&format!("{name}, less, cut again"), get(topo::subtract(&p, &slot, tol)).and_then(|r| vol(&r)));
                    }
                    (p, q) => { for (w, r) in [("less", p), ("meet", q)] { if let Err(e) = r { say(&format!("{name}, {w}"), Err(e)) } } }
                }
            }
        }
    }
}

/// A round loft drawn as two arcs (no hole) or a ball's partner: how far down
/// its rim a ball's centre may stand before the operation refuses.
fn balls(tol: Tol) {
    for n in [2usize, 3] { for arcs in [1usize, 2, 3] { for dz in [-0.75, -0.3, -0.018, 0.1, 0.32, 0.6] {
        let rs = [1.0, 1.2, 0.9];
        let a = Loft { sides: rs[..n].iter().map(|&r| vec![circle(r, (0.0, 0.0), 0.2, arcs)]).collect(), zs: (0..n).map(|k| k as f64).collect(), deg: 1, text: String::new() }.build(tol).unwrap().body;
        let r = 1f64.hypot(dz);
        let b = finished("b", revolved(vec![((0.0, -r), 1.0), ((0.0, r), 0.0)], Vec3::unit_z() * dz, Vec3::unit_z(), 0.7, tol), tol);
        let t = std::time::Instant::now();
        let u = topo::union(&a, &b, tol);
        let ms = t.elapsed().as_millis();
        println!("BALL sections {n} arcs {arcs} centre {dz}: {ms}ms {:.150}", match u { Ok(r) => r.body().map_or("empty".into(), |o| format!("builds f {} V {:?}", o.body.faces().count(), volume(&o.body, tol))), Err(e) => format!("ERR {e:?}") });
    } } }
}

/// A side whose arc passes the width at which it is written in two pieces.
fn pieces(tol: Tol) {
    for low in [0.0, 60.0, 170.0] { for by in [-1e-7, 1e-7] {
        let sec = |deg: f64| vec![ring(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], &[0.0, deg.to_radians(), 0.0, 0.0])];
        let a = Loft { sides: vec![sec(low), sec(95.625 + by)], zs: vec![0.0, 1.0], deg: 1, text: String::new() }.build(tol);
        println!("PIECES {low} under 95.625{by:+e}: {:?}", a.map(|a| volume(&a.body, tol)).map_err(|e| format!("{e:.90?}")));
    } }
}

/// Lofts of two outlines with one arc each, below and above the width at which
/// an arc is written in two pieces: which bodies at rest hold an edge that
/// turns with no vertex there (`HIDDEN`, sine past `RV_LEAST`).
fn hidden(from: u64, n: u64, tol: Tol) {
    let least = std::env::var("RV_LEAST").ok().map_or(1e-3, |x| x.parse().unwrap());
    let (mut built, mut found) = ([0, 0], [0, 0]);
    for seed in from..from + n {
        let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
        let narrow = d.of(0.3, 1.6);
        let like = seed % 2;
        let other = if like == 1 { d.of(0.3, 1.6) } else { d.of(1.75, 3.0) };
        let (tilt, turn) = (d.of(0.0, 6.28), d.of(0.0, 0.9));
        let (x, y, z) = (d.of(-0.5, 0.5), d.of(-0.5, 0.5), d.of(0.4, 1.2));
        let r = d.of(0.6, 1.4);
        let sec = |r: f64, a: f64| vec![turn_of(&ring(&[(-r, -r), (r, -r), (r, r), (-r, r)], &[0.0, a, 0.0, 0.0]))];
        let lift = Affine3::translation(Vec3::new(x, y, z)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(tilt.cos(), tilt.sin(), 0.0), turn);
        let places = sweep::test_support::rigid_places(&[Affine3::identity(), lift], tol);
        let l = match loft_body::<f64>(&[sec(1.0, narrow), sec(r, other)], &places, &LoftMatch::InOrder, 1, tol) { Ok(l) => l, Err(e) => { let e = format!("{e:?}"); println!("REFUSED like {like} {seed} {:.110}", e); continue } };
        built[like as usize] += 1;
        let t = turns(&l.body, least);
        if std::env::var_os("RV_SHOW").is_some() {
            println!("tier 3 {:?} volume {:?}", topo::validate_geometric(&l.body, tol), volume(&l.body, tol));
            for (k, e) in l.body.edges() {
                let c = l.body.stored_curve(k).unwrap();
                let (t0, t1) = c.params();
                let row: Vec<String> = (0..=16).map(|i| {
                    let t = t0 + (t1 - t0) * (0.001 + 0.998 * i as f64 / 16.0);
                    let p = c.carrier().eval(t);
                    let h = 1e-6 * (t1 - t0);
                    let tau = (c.carrier().eval(t + h) - c.carrier().eval(t - h)).normalize();
                    let n = [e.he_plus, e.he_minus].map(|he| { let f = l.body.face_of_half_edge(he).unwrap(); geom_brep::OutwardNormal::from_chart(chart_normal(l.body.face_surface(f).unwrap(), p, l.body.pcurve(he).map(|q| q.pcurve().eval(t))).unwrap(), l.body.get_face(f).unwrap().sense).vec() });
                    format!("{:+.3}/{:+.2}", n[0].cross(n[1]).dot(tau), n[0].dot(n[1]))
                }).collect();
                println!("{k:?} sine/cosine {}", row.join(" "));
            }
        }
        if !t.is_empty() { found[like as usize] += 1; println!("HIDDEN {seed} below {:.2} above {:.2} degrees, r {r:.4}, axis at {tilt:.4} turn {turn:.4} shift {x:.4} {y:.4} {z:.4}: {}", narrow.to_degrees(), other.to_degrees(), t[0]) }
    }
    println!("two pieces beside one: {} of {} built hold a turn; one piece each: {} of {}", found[0], built[0], found[1], built[1]);
}
/// Random lofts of 2 to 4 tilted sections, each an outline of 3 to 5 sides,
/// lines and arcs, or a circle of two or three arcs, at any v-degree: the same
/// question of each.
fn hidden_any(from: u64, n: u64, tol: Tol) {
    let least = std::env::var("RV_LEAST").ok().map_or(1e-3, |x| x.parse().unwrap());
    let (mut built, mut found) = (0, 0);
    for seed in from..from + n {
        let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d) ^ 0x77);
        let k = 2 + d.pick(3);
        let v = 1 + d.pick(k - 1);
        let sides = 3 + d.pick(3);
        let round = d.pick(4) == 0;
        let arcs = 2 + d.pick(2);
        let start = d.of(-3.0, 3.0);
        let base: Vec<f64> = (0..sides).map(|_| TAU * d.of(-0.12, 0.12) / sides as f64).collect();
        let (mut z, mut lean) = (0.0, 0.0);
        let (mut secs, mut ms) = (vec![], vec![]);
        for i in 0..k {
            let r = d.of(0.7, 1.4);
            let l = if round { circle(r, (0.0, 0.0), start, arcs) } else {
                let q: Vec<P> = (0..sides).map(|j| { let t = TAU * j as f64 / sides as f64 + base[j] + d.of(-0.08, 0.08); (r * t.cos(), r * t.sin()) }).collect();
                let sw: Vec<f64> = (0..sides).map(|_| [0.0, d.of(0.1, 1.6), d.of(1.7, 3.0), d.of(-0.5, -0.05)][d.pick(4)]).collect();
                ring(&q, &sw)
            };
            secs.push(vec![turn(&l)]);
            let t = d.of(0.0, TAU);
            if i > 0 { z += d.of(0.4, 1.3); lean += d.of(-0.3, 0.5) }
            ms.push(Affine3::translation(Vec3::new(d.of(-0.2, 0.2) * i as f64, d.of(-0.2, 0.2) * i as f64, z)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(t.cos(), t.sin(), 0.0), lean));
        }
        let places = sweep::test_support::rigid_places(&ms, tol);
        let l = match loft_body::<f64>(&secs, &places, &LoftMatch::InOrder, v, tol) { Ok(l) => l, Err(e) => { println!("REFUSED {seed} {:.90}", format!("{e:?}")); continue } };
        built += 1;
        let t = turns(&l.body, least);
        if !t.is_empty() { found += 1; println!("HIDDEN {seed} sections {k} v {v} sides {sides} round {round}: {} edges, {}", t.len(), t[0]) }
    }
    println!("{found} of {built} built hold a turn inside an edge");
}
/// A square over two triangles at v-degree 1: the square's second side comes to
/// one corner, which the two triangles both hold, so the slab between them has
/// no wall there. Straight sides, and with an arc on the square's first side.
fn corners(tol: Tol) {
    use sweep::{Strut, StrutEnd};
    for arc in [0.0, 1.0] {
        let sq = vec![turn(&ring(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], &[arc, 0.0, 0.0, 0.0]))];
        let tri = |r: f64| vec![turn(&ring(&[(-r, -r), (r, 0.0), (-r, r)], &[0.0; 3]))];
        let at = [[0, 0, 0], [1, 1, 1], [2, 1, 1], [3, 2, 2]];
        let m = LoftMatch::Struts(at.iter().map(|e| Strut { loop_index: 0, ends: e.iter().map(|&v| StrutEnd::Vertex(v)).collect() }).collect());
        let l = loft_body::<f64>(&[sq, tri(0.9), tri(0.7)], &sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]), &m, 1, tol);
        println!("CORNERS arc {arc}: {}", match l { Ok(l) => format!("builds f {} V {:?}", l.body.faces().count(), volume(&l.body, tol)), Err(e) => format!("ERR {:.200}", format!("{e:?}")) });
    }
}
fn turn_of(l: &[Side]) -> ProfileLoop<f64> { turn(l) }

/// A brick flush with the flats of a lofted stadium: where its sides end, the
/// brick's plane runs on smoothly into the stadium's round wall.
fn smooth(tol: Tol) {
    for (what, r1, sub) in [("straight, taller brick", 1.0, 0), ("tapered", 0.8, 0), ("straight, slot", 1.0, 1), ("straight, half as tall", 1.0, 2)] {
        let sec = |r: f64| { let w = 0.5; vec![vec![Side::Line((-w, -r), (w, -r)), Side::Arc { c: (w, 0.0), r, t0: -FRAC_PI_2, s: PI }, Side::Line((w, r), (-w, r)), Side::Arc { c: (-w, 0.0), r, t0: FRAC_PI_2, s: PI }]] };
        let a = Loft { sides: vec![sec(1.0), sec(r1)], zs: vec![0.0, 1.0], deg: 1, text: String::new() }.build(tol).unwrap().body;
        let b = |x, y, z| finished("b", brick::<f64>(x, y, z, tol), tol);
        let tool = match sub { 1 => b((-0.5, 0.5), (0.0, 1.0), (0.2, 0.6)), 2 => b((-0.5, 0.5), (-1.0, 1.0), (0.3, 1.5)), _ => b((-0.5, 0.5), (-1.0, 1.0), (-0.5, 1.5)) };
        // A round loft standing on the round wall's own rim, too.
        for (op, r) in [("U", topo::union(&a, &tool, tol)), ("A-B", topo::subtract(&a, &tool, tol)), ("I", topo::intersect(&a, &tool, tol)), ("B-A", topo::subtract(&tool, &a, tol))] {
            println!("SMOOTH {what} {op}: {}", match r { Ok(r) => match r.body() { None => "EMPTY".into(), Some(o) => { rows(0, op, &o.body, tol); format!("builds f {} V {:?} tier3 {:.80}", o.body.faces().count(), volume(&o.body, tol), format!("{:?}", topo::validate_geometric(&o.body, tol))) } }, Err(e) => format!("ERR {:.300}", format!("{e:?}")) });
        }
    }
}

/// A twisted square prism (four spline walls of straight sections) less a
/// brick at the scalar `T`: every stored row's text, hashed.
fn twisted<T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy>(name: &str, tol: Tol) {
    use std::hash::{Hash, Hasher};
    use topo::FinishedBody as _;
    let f = |x: f64| T::from_f64(x);
    let sq = |r: f64, t: f64| vec![bulge_loop((0..4).map(|k| { let a = t + PI / 4.0 + FRAC_PI_2 * k as f64; (Point2::new(f(r * a.cos()), f(r * a.sin())), T::zero()) }).collect())];
    let places = [profile::SketchPlane::xy(), profile::SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::one()))];
    let l = match sweep::test_support::loft_body_construction::<T>(&[sq(1.4, 0.0), sq(1.1, 0.3)], &places, &LoftMatch::InOrder, 1, tol) { Ok(l) => l, Err(e) => return println!("TWISTED {name} noloft {:.160}", format!("{e:?}")) };
    let a = sweep::test_support::at_rest(&l.body, tol);
    for (what, x, y, z) in [("in the wall", (0.5, 3.0), (-0.21, 0.17), (0.31, 0.77)), ("across the rim", (0.5, 3.0), (-0.21, 0.17), (0.6, 1.5)), ("over a strut", (0.2, 3.0), (0.2, 3.0), (0.3, 0.7))] {
        let t = sweep::test_support::at_rest(&brick::<T>(x, y, z, tol), tol);
        println!("TWISTED {name} {what}: {}", match topo::boolean::subtract(&a, &t, tol) {
            Ok(topo::boolean::BooleanResult::Body(b)) => { let b = b.body.into_body(); let mut h = std::hash::DefaultHasher::new(); let mut n = 0; for (he, _) in b.half_edges() { if let Some(r) = b.pcurve(he) { format!("{he:?} {:?} {:?}", r.pcurve(), b.joint(he)).hash(&mut h); n += 1 } } format!("builds f {} rows {n} {:016x}", b.faces().count(), h.finish()) }
            Ok(_) => "empty".into(), Err(e) => format!("ERR {:.200}", format!("{e:?}")) });
    }
}
/// A cut body cut again, twice, and joined to its own piece.
fn again(tol: Tol) {
    for seed in 0..12u64 {
        let mut d = Draw(seed + 77);
        let l = Loft { sides: (0..3).map(|_| vec![circle(d.of(0.8, 1.3), (0.0, 0.0), 0.0, 2)]).collect(), zs: vec![0.0, 1.0, 2.0], deg: 2, text: String::new() };
        let a = l.build(tol).unwrap().body;
        let mut body = a;
        for step in 0..3 {
            let (z, h) = (d.of(0.0, 1.9), d.of(0.1, 0.4));
            let (t, w) = (d.of(-0.6, 0.6), d.of(0.1, 0.5));
            let x = if d.pick(2) == 0 { (d.of(0.2, 0.7), 3.0) } else { (-3.0, -d.of(0.2, 0.7)) };
            let tool = finished("tool", brick::<f64>(x, (t - w, t + w), (z, z + h), tol), tol);
            match topo::subtract(&body, &tool, tol) {
                Ok(r) => { let o = r.body().unwrap().body.clone(); println!("AGAIN {seed} {step}: {:?}", volume(&o, tol)); rows(1000 + seed, &format!("U{step}"), &o, tol); body = o }
                Err(e) => println!("AGAIN {seed} {step}: ERR {:.200}", format!("{e:?}")),
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, n): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let tol = Tol::witness();
    if a[0] == "again" { return again(tol) }
    if a[0] == "twisted" { twisted::<f64>("f64", tol); twisted::<geom_core::Interval>("Interval", tol); twisted::<geom_core::dual::Dual64>("Dual64", tol); return }
    if a[0] == "smooth" { return smooth(tol) }
    if a[0] == "corners" { return corners(tol) }
    if a[0] == "hidden_any" { return hidden_any(a[1].parse().unwrap(), a[2].parse().unwrap(), tol) }
    if a[0] == "hidden" { return hidden(a[1].parse().unwrap(), a[2].parse().unwrap(), tol) }
    if a[0] == "pieces" { return pieces(tol) }
    if a[0] == "balls" { return balls(tol) }
    if a[0] == "verbs" { return verbs(tol) }
    if a[0] == "rings" { return rings(tol) }
    std::panic::set_hook(Box::new(|_| {}));
    for seed in from..from + n {
        let run = std::panic::catch_unwind(|| if a[0] == "wall" { net(seed, tol) } else if a[0] == "near" { near(seed, tol) } else { boolean(seed, tol) });
        if let Err(e) = run { println!("CASE {seed} | PANIC {:.300}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default()) }
    }
}
