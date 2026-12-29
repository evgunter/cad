// Scratch, not for main: a review's oracle for PR 10475, with a gap at the vertex. The
// next edge starts off the vertex, in any direction, by 1e-11 to 0.9 of ε.
//
// `gap_corners`: one plane corner against its own points. `WRONG` is a point of the face
// in the cell, more than 3 ε off its edges, that what is read leaves out. `production` is
// `present_plane`. Each probe ends in a `TOTAL`.
// `gap_pairs`: two such corners through `certify_pair`; a line `#…` is a certified pair
// that crosses more than 2.5 ε deep.
// `R_N` draws, `R_SEED`, `CAD_TOLERANCE_EPS`. `RAIM=1` aims: corners past a straight angle,
// the vertex at the cell's own corner, the gap away from the face (corners); both corners
// past a straight angle (pairs).
#![allow(clippy::all, clippy::pedantic, dead_code, unused)]
use super::*;
use super::margin_rows::{band, key};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use core::f64::consts::{PI, TAU};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn f(&mut self) -> f64 { (self.n() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn k(&mut self, n: u64) -> u64 { self.n() % n }
    fn s(&mut self) -> f64 { if self.k(2) == 0 { 1.0 } else { -1.0 } }
}
type V3 = [f64; 3];
fn add(a: V3, b: V3, k: f64) -> V3 { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
fn cr(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn dt(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn nm(a: V3) -> V3 { let l = dt(a, a).sqrt(); [a[0] / l, a[1] / l, a[2] / l] }
fn pt(a: V3) -> Point3<Interval> { Point3::new(at(a[0]), at(a[1]), at(a[2])) }
fn vc(a: V3) -> Vec3<Interval> { Vec3::new(at(a[0]), at(a[1]), at(a[2])) }

/// A leg out of the vertex: direction, bend, length, kind.
#[derive(Clone, Copy, Debug)]
struct Leg { phi: f64, kind: u8, bend: f64, l: f64, g: [f64; 2] }
impl Leg {
    fn ctrl(&self) -> [[f64; 2]; 4] {
        let u = |a: f64, r: f64| [r * a.cos(), r * a.sin()];
        [[0.0; 2], u(self.phi, self.l / 3.0), u(self.phi + 0.5 * self.bend, self.l * 2.0 / 3.0), u(self.phi + self.bend, self.l)]
    }
    fn at(&self, t: f64) -> [f64; 2] {
        let c = self.ctrl();
        let s = 1.0 - t;
        let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        [0, 1].map(|k| (0..4).map(|i| w[i] * c[i][k]).sum())
    }
    /// Turn off `phi` of the leg's point at radius `r`.
    fn off(&self, r: f64) -> f64 {
        match self.kind {
            0 => 0.0,
            1 => { let rad = self.l / self.bend.abs(); self.bend.signum() * (r / (2.0 * rad)).min(1.0).asin() }
            _ => {
                let (mut a, mut b) = (0.0, 1.0);
                for _ in 0..60 { let m = 0.5 * (a + b); let p = self.at(m); if p[0].hypot(p[1]) < r { a = m } else { b = m } }
                let p = self.at(a.max(1e-18));
                let q = [p[0] * self.phi.cos() + p[1] * self.phi.sin(), p[1] * self.phi.cos() - p[0] * self.phi.sin()];
                q[1].atan2(q[0])
            }
        }
    }
    fn arc(&self, o: V3, ex: V3, ey: V3) -> (Curve3<Interval>, (Interval, Interval), V3) {
        let o = add(add(o, ex, self.g[0]), ey, self.g[1]);
        let w = |p: [f64; 2]| add(add(o, ex, p[0]), ey, p[1]);
        match self.kind {
            0 => { let q = w([self.l * self.phi.cos(), self.l * self.phi.sin()]);
                   let (l, len) = geom::Line::chord(pt(o), pt(q)); (Curve3::Line(l), (at(0.0), len), q) }
            1 => { let s = self.bend.signum(); let rad = self.l / self.bend.abs();
                   let perp = [-self.phi.sin(), self.phi.cos()];
                   let c = w([perp[0] * rad * s, perp[1] * rad * s]);
                   let ez = cr(ex, ey);
                   let ur = add([0.0; 3], add([ex[0] * perp[0], ex[1] * perp[0], ex[2] * perp[0]], ey, perp[1]), -s);
                   let circ = Curve3::circle(pt(c), vc(add([0.0; 3], ez, s)), geom_core::Size::fixture(at(rad)), vc(ur));
                   let e = circ.eval(at(self.bend.abs()));
                   (circ, (at(0.0), at(self.bend.abs())), [mid(e.x), mid(e.y), mid(e.z)]) }
            _ => { let cs = self.ctrl().map(w); let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
                   let n = geom::NurbsCurve3::new(Knots::from(k).fixture_at(Interval::from_f64), cs.map(pt).to_vec(), vec![at(1.0); 4]).unwrap();
                   (Curve3::Nurbs(std::sync::Arc::new(n)), (at(0.0), at(1.0)), cs[3]) }
        }
    }
}
/// A face: leaves along `out`, arrived along `inn`, interior ccw from out to inn.
struct Face { wall: Option<f64>, o: V3, ex: V3, ey: V3, out: Leg, inn: Leg, alpha: f64, b: Boundary, s: Surface<Interval>, th: f64, so: [f64; 2] }
impl Face {
    fn new(o: V3, ex: V3, ey: V3, out: (Leg, u64, u64), inn: (Leg, u64, u64), alpha: f64, th: f64, so: [f64; 2], wall: Option<f64>, rev: bool) -> Self {
        let mut edges = Vec::new();
        let mut vertices = BTreeMap::new();
        vertices.insert(key(1), pt(o));
        for ((leg, e, v), plus) in [(out, true), (inn, false)] {
            let (c, span, far) = leg.arc(o, ex, ey);
            vertices.insert(key(v), pt(far));
            edges.push(Rim { key: key(e), arc: Some(run_edge((c, span))), ends: [key(1), key(v)],
                uses: vec![Use { plus, image: None, iso: None, curve: None }], ..Rim::bare() });
        }
        if let Some(d) = wall {
            // Across the sector off the face, `d` out; the face is beyond it too.
            let mid_a = out.0.phi - (TAU - alpha) * 0.5;
            let half = d * ((TAU - alpha) * 0.5).tan() * 1.6 + 0.02 * d;
            let at2 = |s: f64| [d * mid_a.cos() - s * half * mid_a.sin(), d * mid_a.sin() + s * half * mid_a.cos()];
            let w = |p: [f64; 2]| add(add(o, ex, p[0]), ey, p[1]);
            // The face is beyond: on the left of the walk from +1 to -1 seen outward.
            let (a, b) = (w(at2(1.0)), w(at2(-1.0)));
            let (l, len) = geom::Line::chord(pt(a), pt(b));
            vertices.insert(key(41), pt(a)); vertices.insert(key(42), pt(b));
            edges.push(Rim { key: key(40 + out.1), arc: Some(run_edge((Curve3::Line(l), (at(0.0), len)))), ends: [key(41), key(42)],
                uses: vec![Use { plus: false, image: None, iso: None, curve: None }], ..Rim::bare() });
        }
        if rev { for e in &mut edges { for u in &mut e.uses { u.plus = !u.plus; } } }
        let ez = cr(ex, ey);
        let u = add([ex[0] * th.cos(), ex[1] * th.cos(), ex[2] * th.cos()], ey, th.sin());
        // The chart's origin stands `so` (chart coordinates of the vertex) back from it.
        let v = cr(ez, u);
        let org = add(add(o, u, -so[0]), v, -so[1]);
        let s = Surface::Plane { frame: geom::Frame::new(pt(org), vc(ez), vc(u)) };
        let b = Boundary { sense: if rev { geom_brep::FaceSense::AGAINST } else { geom_brep::FaceSense::ALONG }, edges, vertices, ..Boundary::default() }.with_tier_3_read();
        Self { wall, o, ex, ey, out: out.0, inn: inn.0, alpha, b, s, th, so }
    }
    /// Valid out to `r`.
    fn valid(&self, r: f64) -> bool {
        (0..60).all(|i| { let q = r * 0.75f64.powi(i); let a = self.alpha + self.inn.off(q) - self.out.off(q); a > 0.0 && a < TAU })
    }
    /// Signed margin of plane point: positive on the face.
    fn m(&self, p: [f64; 2]) -> f64 {
        let r = p[0].hypot(p[1]);
        if r == 0.0 { return 0.0; }
        let a = self.alpha + self.inn.off(r) - self.out.off(r);
        let t = (p[1].atan2(p[0]) - self.out.phi - self.out.off(r)).rem_euclid(TAU);
        let d = |x: f64| r * x.min(PI / 2.0).sin();
        if t < a { d(t.min(a - t)) } else {
            let off = -d((t - a).min(TAU - t));
            if let Some(w) = self.wall { let m = self.out.phi - (TAU - self.alpha) * 0.5; let x = p[0] * m.cos() + p[1] * m.sin() - w;
                if x > 0.0 { return x; } return off.max(x); }
            off }
    }
    fn chart(&self, p: [f64; 2]) -> [f64; 2] {
        let (c, s) = (self.th.cos(), self.th.sin());
        [p[0] * c + p[1] * s + self.so[0], p[1] * c - p[0] * s + self.so[1]]
    }
    fn plane(&self, [u, v]: [f64; 2]) -> [f64; 2] {
        let (c, s) = (self.th.cos(), self.th.sin());
        let (x, y) = (u - self.so[0], v - self.so[1]);
        [x * c - y * s, x * s + y * c]
    }
    fn local(&self, p: V3) -> [f64; 2] { let d = add(p, self.o, -1.0); [dt(d, self.ex), dt(d, self.ey)] }
}
type Cell = ((f64, f64), (f64, f64));
fn cell(g: &mut R, f: &Face, h: f64) -> Cell {
    let o = if g.k(2) == 0 { [0.0, 0.0] } else { [g.r(-1.3, 1.3), g.r(-1.3, 1.3)] };
    let (a, b) = (h, h * g.lg(0.2, 1.0));
    let c = [f.so[0] + o[0] * a, f.so[1] + o[1] * b];
    ((c[0] - a, c[0] + a), (c[1] - b, c[1] + b))
}
fn inside(c: Cell, p: [f64; 2]) -> bool { c.0.0 < p[0] && p[0] < c.0.1 && c.1.0 < p[1] && p[1] < c.1.1 }
fn turned_curve(p: &Result<Presentation<'_>, Unpresented>) -> bool {
    matches!(p, Ok(r) if r.pieces().iter().any(|q| matches!(q.map, Map::Affine{..}) && matches!(q.zero, Zero::Curve(..))))
}
/// Whether `q` is in a chart turned from the stored one (PR 10475).
fn is_a_turn(q: &Presented<'_>) -> bool {
    let Map::Affine { a, b, .. } = q.map else { return false };
    let (a, b) = (a.map(mid), b.map(mid));
    [a[0] * b[0] + a[1] * b[1], a[0] * b[1] - a[1] * b[0] - 1.0, a[0].hypot(a[1]) - 1.0].iter().all(|x| x.abs() < 1e-12)
}
fn framed(q: &Presented<'_>) -> bool { matches!(q.map, Map::Affine { .. }) && !is_a_turn(q) }
/// What of the face's points `p` leaves out or puts across its zero.
fn wrong(f: &Face, c: Cell, r: &Presentation<'_>, tol: f64) -> Option<String> {
    let back = |q: &Presented<'_>, u: [f64; 2]| -> [f64; 2] {
        let (o, a, b) = match q.map { Map::Chart => ([0.0; 2], [1.0, 0.0], [0.0, 1.0]), Map::Affine { o, a, b } => (o.map(mid), a.map(mid), b.map(mid)) };
        let d = a[0] * b[1] - a[1] * b[0]; let w = [u[0] - o[0], u[1] - o[1]];
        [(w[0] * b[1] - w[1] * b[0]) / d, (a[0] * w[1] - a[1] * w[0]) / d]
    };
    let ps = r.pieces();
    let paths: Vec<Vec<Vec<(f64, f64)>>> = ps.iter().map(|q| {
            let Zero::Curve(s, cu) = &q.zero else { return Vec::new() };
            let ax = s.axis();
            let sp = |p: [f64; 2]| match ax { Axis::U => (p[1], p[0]), Axis::V => (p[0], p[1]) };
            // The zero: the curve, and where it runs on, the other leg as drawn.
            let mut path: Vec<Vec<(f64, f64)>> = vec![(0..=600).map(|k| { let t = cu.t.0 + (cu.t.1 - cu.t.0) * f64::from(k) / 600.0; let w = cu.form.chart().at(at(t)).map(mid); sp(if framed(q) { back(q, w) } else { w }) }).collect()];
            if cu.run.is_some() { for leg in [f.out, f.inn] { path.push((0..=600).map(|k| {
                let r = 8.0 * (c.0.1 - c.0.0) * f64::from(k) / 600.0; let a = leg.phi + leg.off(r); sp(back(q, f.chart([r * a.cos(), r * a.sin()]))) }).collect());
                // A leg's graph ends where it first turns back in the column.
                let l = path.last_mut().unwrap(); let d = (l[1].0 - l[0].0).signum();
                if let Some(k) = l.windows(2).position(|e| (e[1].0 - e[0].0) * d <= 0.0) { l.truncate(k + 1); } } }
            path
    }).collect();
    for i in 0..=24 { for j in 0..=24 {
        let u = [c.0.0 + (c.0.1 - c.0.0) * f64::from(i) / 24.0, c.1.0 + (c.1.1 - c.1.0) * f64::from(j) / 24.0];
        if f.m(f.plane(u)) <= tol { continue; }
        let held = ps.iter().enumerate().any(|(qi, q)| { let w = back(q, u);
            if !(q.x.0 - tol <= w[0] && w[0] <= q.x.1 + tol && q.y.0 - tol <= w[1] && w[1] <= q.y.1 + tol) { return false; }
            let Zero::Curve(s, _) = &q.zero else { return true };
            let ax = s.axis();
            let (col, alg) = match ax { Axis::U => (w[1], w[0]), Axis::V => (w[0], w[1]) };
            let path = &paths[qi];
            let into: f64 = (*s).into();
            // Across the zero in its column, by any part of it.
            !path.iter().any(|p| p.windows(2).any(|e| { let ((a0, g0), (a1, g1)) = (e[0], e[1]);
                if !((a0 <= col && col <= a1) || (a1 <= col && col <= a0)) || a0 == a1 { return false; }
                (alg - (g0 + (g1 - g0) * (col - a0) / (a1 - a0))) * into < -tol }))
        });
        if !held { return Some(format!("{:?} m {:.2} eps", f.plane(u), f.m(f.plane(u)) / eps())); }
    } }
    None
}
fn special(g: &mut R) -> f64 {
    let base = [90.0, 270.0, 180.0, 0.0, 360.0, 225.0, 315.0][g.k(7) as usize] * PI / 180.0;
    match g.k(4) { 0 => base, 1 => base + g.s() * g.lg(1e-12, 1e-2), _ => g.r(0.02, TAU - 0.02) }.clamp(1e-9, TAU - 1e-9)
}
fn free(g: &mut R, phi: f64, scale: f64) -> Leg {
    let kind = g.k(3) as u8;
    let l = scale * g.lg(0.1, 1.0);
    let bend = if kind == 0 { 0.0 } else { g.s() * g.lg(0.05, 1.0) };
    Leg { phi, kind, bend, l, g: [0.0; 2] }
}
fn theta(g: &mut R) -> f64 { let q = f64::from(g.k(4) as u32) * PI / 2.0; match g.k(3) { 0 => q, 1 => q + g.s() * g.lg(1e-10, 1e-2), _ => g.r(0.0, TAU) } }
fn axes(g: &mut R) -> (V3, V3) {
    if g.k(3) == 0 { return ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]); }
    let ex = nm([g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]);
    let t = nm(cr(ex, [g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]));
    (ex, t)
}
fn notch(g: &mut R, alpha: f64, h: f64) -> Option<f64> { (g.k(3) == 0 && alpha > PI * 1.2 && alpha < TAU - 0.02).then(|| h * g.lg(0.3, 6.0)) }
fn eps() -> f64 { band().zero() }
fn seed() -> u64 { std::env::var("R_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }
fn count() -> u32 { std::env::var("R_N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000) }


/// A gap in any direction, log-uniform from 1e-11 ε to 0.9 ε.
fn gap(g: &mut R) -> [f64; 2] { let r = eps() * g.lg(1e-11, 0.9); let a = g.r(0.0, TAU); [r * a.cos(), r * a.sin()] }
/// A cell about the vertex, which is on or by its edge as often as not.
fn by_edge(g: &mut R, f: &Face, h: f64) -> Cell {
    let mut side = |h: f64| match g.k(5) { 0 | 1 => 0.0, 2 => eps() * g.lg(1e-11, 1.0), 3 => h * g.lg(1e-4, 0.1), _ => h };
    let (a, b, c, d) = (side(h), side(h), side(h), side(h));
    let (a, b) = if a + b < 0.3 * h { if g.k(2) == 0 { (h, b) } else { (a, h) } } else { (a, b) };
    let k = h * g.lg(0.2, 1.0) / h;
    let (c, d) = if c + d < 0.3 * h { if g.k(2) == 0 { (h, d) } else { (c, h) } } else { (c, d) };
    ((f.so[0] - a, f.so[0] + b), (f.so[1] - c * k, f.so[1] + d * k))
}
/// A leg of the length asked.
fn legged(g: &mut R, phi: f64, scale: f64, short: bool) -> Leg {
    let l = if short { eps() * g.lg(5.0, 3000.0) } else { scale };
    let mut leg = free(g, phi, l);
    if short { leg.l = l; }
    if leg.kind != 0 && g.k(3) == 0 { leg.bend *= 1e-3; }
    leg
}
fn name(q: &Presented<'_>) -> String {
    let m = match q.map { Map::Chart => "chart", _ if is_a_turn(q) => "turned", _ => "frame" };
    let z = match &q.zero { Zero::Curve(_, c) if c.run.is_some() => "run", Zero::Curve(_, c) if c.past.is_some() => "past", Zero::Curve(..) => "alone", _ => "lines" };
    format!("{m} {z}")
}

/// Single corners with a gap at the vertex: what is read, against the points.
#[test]
fn gap_corners() {
    let mut g = R(seed());
    let mut tally = BTreeMap::<String, (u64, u64)>::new();
    let mut shown = BTreeMap::<String, u32>::new();
    for n in 0..count() {
        let phi = theta(&mut g);
        let aim = std::env::var_os("RAIM").is_some();
        let alpha = if aim { g.r(181.0, 357.0).to_radians() } else { special(&mut g) };
        let (s1, s2) = (g.k(2) == 0, g.k(2) == 0);
        let (mut out, mut inn) = (legged(&mut g, phi, 1.0, s1), legged(&mut g, phi + alpha, 1.0, s2));
        match g.k(5) { 0 => {} 1 | 2 => out.g = gap(&mut g), 3 => inn.g = gap(&mut g), _ => { out.g = gap(&mut g); let k = eps() * 0.9; let d = gap(&mut g); inn.g = d; if (out.g[0] - d[0]).hypot(out.g[1] - d[1]) > k { inn.g = [0.0; 2]; } } }
        // Aimed: the next edge starts away from the face, off a vertex that is the
        // cell's own corner, the cell on the face.
        if aim { let m = phi + alpha / 2.0 + PI + g.r(-1.2, 1.2); let r = eps() * g.lg(1e-11, 0.9); let d = [r * m.cos(), r * m.sin()];
            if g.k(2) == 0 { out.g = d; inn.g = [0.0; 2]; } else { inn.g = d; out.g = [0.0; 2]; } }
        let th = if aim { phi + alpha / 2.0 - PI / 4.0 + g.r(-0.7, 0.7) } else { theta(&mut g) };
        let l0 = out.l.min(inn.l);
        let h = (1.5 * eps()).max(l0 * g.lg((2.0 * eps() / l0).min(0.1), 0.25));
        let wall = if aim { None } else { notch(&mut g, alpha, h) };
        let f = Face::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], (out, 11, 2), (inn, 12, 3), alpha, th, [0.0; 2], wall, g.k(2) == 0);
        if !f.valid(4.0 * h) { continue; }
        let c = if aim { let k = g.lg(0.2, 1.0); let mut s = || if g.k(3) == 0 { eps() * g.lg(1e-11, 1.0) } else { 0.0 }; ((-s(), h), (-s(), h * k)) } else { by_edge(&mut g, &f, h) };
        let ball = chart_ball(&f.s, c.0, c.1);
        let local = Local::of(&f.b, ball, band());
        let piece = Piece { toward: None, face: FaceKey::default(), surface: &f.s, whole: false, boundary: &f.b, u: c.0, v: c.1, local: &local, ball };
        let (ne, nv): (Vec<usize>, Vec<VertexKey>) = match g.k(5) { 0 | 1 => (vec![0], vec![key(1)]), 2 | 3 => (vec![1], vec![key(1)]), _ => (vec![], vec![key(1)]) };
        let ne: Vec<usize> = ne.into_iter().filter(|i| local.edges.contains(i)).collect();
        let nv: Vec<VertexKey> = nv.into_iter().filter(|i| local.vertices.contains(i)).collect();
        let any = g.r(0.0, TAU);
        let mut tell = |who: &str, got: Result<Presentation<'_>, Unpresented>| {
            let r = match got { Ok(r) => r, Err(_) => { tally.entry(format!("{who} unread")).or_default().0 += 1; return; } };
            let k = r.pieces().first().map_or("vacuous".into(), |q| name(q));
            let k = format!("{who} {k}");
            let e = tally.entry(k.clone()).or_default();
            e.0 += 1;
            if let Some(w) = wrong(&f, c, &r, 3.0 * eps()) {
                e.1 += 1;
                let s = shown.entry(k.clone()).or_default(); *s += 1;
                { println!("WRONG #{n} {k} a {:.4} {out:?} {inn:?} th {th:.6} h {:.2} eps near {ne:?} {w}", alpha.to_degrees(), h / eps()); }
            }
        };
        tell("production", present_plane(&piece, &ne, &nv, band()));
        let _ = any;
    }
    for (k, (n, b)) in &tally { println!("COUNT {k}: {n} wrong {b}"); }
    println!("TOTAL {} wrong of {} read", tally.values().map(|t| t.1).sum::<u64>(), tally.iter().filter(|t| !t.0.contains("unread")).map(|t| t.1.0).sum::<u64>());
}
/// Pairs: planes through one straight edge, or one vertex.
#[test]
fn gap_pairs() {
    let mut tally = BTreeMap::<String, u64>::new();
    let mut g = R(seed());
    let (mut cert, mut certt, mut cross, mut crosst, mut free_t, mut bad) = (0, 0, 0, 0, 0, Vec::new());
    let started = std::time::Instant::now();
    let limit = std::env::var("R_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(1e9);
    let mut asked = 0;
    for n in 0..count() {
        if started.elapsed().as_secs_f64() > limit { break; }
        asked = n + 1;
        let scale = [1.0, 1.0, 1e-2, 1e2][g.k(4) as usize];
        let (ex, ey) = axes(&mut g);
        let o = [g.r(-scale, scale), g.r(-scale, scale), g.r(-scale, scale)];
        let aim = std::env::var_os("RAIM").is_some();
        let shared_edge = aim || g.k(3) != 0;
        let gam = if aim { g.r(0.3, PI - 0.3) * g.s() } else if g.k(4) == 0 { g.s() * g.lg(1e-6, 1e-1) } else { g.r(0.05, PI - 0.05) * g.s() };
        let ends = std::env::var_os("RENDS").is_some();
        let (alpha, beta) = if ends { (g.r(272.0, 350.0).to_radians(), g.r(182.0, 356.0).to_radians()) } else if aim { (g.r(182.0, 356.0).to_radians(), g.r(182.0, 356.0).to_radians()) } else { (special(&mut g), special(&mut g)) };
        let ez = cr(ex, ey);
        let guess = scale * g.lg(1e-4, 0.05);
        let (wa, wb) = (notch(&mut g, alpha, guess), notch(&mut g, beta, guess));
        let (ra, rb) = (g.k(2) == 0, g.k(2) == 0);
        let (mut fa, fb, line): (Face, Face, V3);
        let (ta, tb) = (theta(&mut g), theta(&mut g));
        let ls = scale * g.lg(0.1, 1.0);
        if shared_edge {
            let s = Leg { phi: PI, kind: [0u8, 2, 2][g.k(3) as usize], bend: 0.0, l: ls, g: [0.0; 2] };
            let (sa, sb) = (g.k(2) == 0, g.k(2) == 0);
            let ey2 = add([ey[0] * gam.cos(), ey[1] * gam.cos(), ey[2] * gam.cos()], ez, gam.sin());
            let mut outa = legged(&mut g, PI - alpha, scale, sa);
            let mut innb = legged(&mut g, PI + beta, scale, sb);
            if g.k(4) != 0 { outa.g = gap(&mut g); }
            if g.k(4) != 0 { innb.g = gap(&mut g); }
            fa = Face::new(o, ex, ey, (outa, 21, 4), (s, 20, 2), alpha, ta, [0.0; 2], wa, ra);
            fb = Face::new(o, ex, ey2, (s, 20, 2), (innb, 22, 5), beta, tb, [0.0; 2], wb, rb);
            line = ex;
        } else {
            let w = nm(add(add([0.0; 3], ex, g.r(-1.0, 1.0)), ey, g.r(-1.0, 1.0)));
            let p = cr(ez, w);
            let e2y = add([p[0] * gam.cos(), p[1] * gam.cos(), p[2] * gam.cos()], ez, gam.sin());
            let (p1, p2) = (theta(&mut g), theta(&mut g));
            let mut a = (free(&mut g, p1, scale), free(&mut g, p1 + alpha, scale));
            let mut b = (free(&mut g, p2, scale), free(&mut g, p2 + beta, scale));
            if g.k(2) == 0 { a.0.g = gap(&mut g); } else { a.1.g = gap(&mut g); }
            if g.k(2) == 0 { b.0.g = gap(&mut g); } else { b.1.g = gap(&mut g); }
            fa = Face::new(o, ex, ey, (a.0, 21, 4), (a.1, 23, 6), alpha, ta, [0.0; 2], wa, ra);
            fb = Face::new(o, w, e2y, (b.0, 22, 5), (b.1, 24, 7), beta, tb, [0.0; 2], wb, rb);
            line = w;
        }
        let l = [fa.out.l, fa.inn.l, fb.out.l, fb.inn.l].into_iter().fold(f64::INFINITY, f64::min);
        let h = (1.5 * eps()).max(l * g.lg((2.0 * eps() / l).min(0.1), 0.25));
        if !fa.valid(4.0 * h) || !fb.valid(4.0 * h) { continue; }
        // `RENDS`: the first face ends across the crossing, `d` past the vertex, on an edge
        // whose own ends are far out of the cell.
        let (d, tilt) = (h * g.lg(0.02, 0.9), g.r(-0.4, 0.4));
        if ends {
            let along = [-tilt.sin(), tilt.cos()];
            let w = |s: f64| add(add(o, ex, d + s * along[0]), ey, s * along[1]);
            let (a, b) = (w(-40.0 * h), w(40.0 * h));
            let (l, len) = geom::Line::chord(pt(a), pt(b));
            fa.b.vertices.insert(key(51), pt(a)); fa.b.vertices.insert(key(52), pt(b));
            fa.b.edges.push(Rim { key: key(50), arc: Some(run_edge((Curve3::Line(l), (at(0.0), len)))), ends: [key(51), key(52)],
                uses: vec![Use { plus: !ra, image: None, iso: None, curve: None }], ..Rim::bare() });
            fa.b = fa.b.clone().with_tier_3_read();
        }
        let cut = |p: [f64; 2]| if ends { (d - p[0]) * tilt.cos() - p[1] * tilt.sin() } else { f64::INFINITY };
        let (ca, cb) = (by_edge(&mut g, &fa, h), by_edge(&mut g, &fb, h));
        let (ba, bb) = (chart_ball(&fa.s, ca.0, ca.1), chart_ball(&fb.s, cb.0, cb.1));
        let (la, lb) = (Local::of(&fa.b, ba, band()), Local::of(&fb.b, bb, band()));
        let near = Near::of(&Shared::of(&fa.b, &fb.b, false), &la, &lb);
        if near.is_empty() { continue; }
        let pa = Piece { toward: None, face: key(1), surface: &fa.s, whole: false, boundary: &fa.b, u: ca.0, v: ca.1, local: &la, ball: ba };
        let pb = Piece { toward: None, face: key(2), surface: &fb.s, whole: false, boundary: &fb.b, u: cb.0, v: cb.1, local: &lb, ball: bb };
        let tr = |p: &Piece<'_>, s: bool| turned_curve(&present_plane(p, &near.side(s), &near.vertices, band()));
        let t = tr(&pa, false) || tr(&pb, true);
        let got = certify_pair(&pa, &pb, &near, band());
        let kind = |p: &Piece<'_>, s: bool| present_plane(p, &near.side(s), &near.vertices, band()).map_or("unread".into(), |r| r.pieces().first().map_or("vacuous".into(), |q| name(q)));
        // The two planes meet along `line`.
        let mut depth = 0.0f64;
        for i in 0..400 { for sg in [1.0, -1.0] {
            let p = add(o, line, sg * 4.0 * h * 0.97f64.powi(i));
            let (a, b) = (fa.local(p), fb.local(p));
            if !inside(ca, fa.chart(a)) || !inside(cb, fb.chart(b)) { continue; }
            // Off the shared edge.
            if shared_edge && sg < 0.0 { continue; }
            depth = depth.max(fa.m(a).min(cut(a)).min(fb.m(b)) * gam.sin().abs());
        } }
        // Whether the whole of the crossing is in these two cells.
        let confined = ends && (0..=50).all(|i| { let p = add(o, line, d * f64::from(i) / 50.0); let (a, b) = (fa.local(p), fb.local(p));
            let tol = 1e-3 * eps(); let near = |c: Cell, p: [f64; 2]| c.0.0 - tol <= p[0] && p[0] <= c.0.1 + tol && c.1.0 - tol <= p[1] && p[1] <= c.1.1 + tol;
            near(ca, fa.chart(a)) && near(cb, fb.chart(b)) });
        let crosses = depth > 2.5 * eps();
        if ends && crosses { *tally.entry(format!("crosses, {} | {} | {}, certified {}", if confined { "ALL OF IT IN THE CELLS" } else { "and on out of a cell" }, kind(&pa, false), kind(&pb, true), matches!(got, Outcome::Certified { .. }))).or_default() += 1; }
        *tally.entry(format!("{} | {} | {}", kind(&pa, false), kind(&pb, true), match (crosses, matches!(got, Outcome::Certified { .. })) { (true, true) => "CROSSES, CERTIFIED", (true, false) => "crosses, not certified", (false, true) => "clear, certified", _ => "clear, not" })).or_default() += 1;
        if crosses { cross += 1; crosst += usize::from(t); } else if t { free_t += 1; }
        if matches!(got, Outcome::Certified { .. }) {
            cert += 1; certt += usize::from(t);
            if crosses && ends { let e = eps(); let rel = |f: &Face, c: Cell| [(c.0.0, c.1.0), (c.0.1, c.1.0), (c.0.1, c.1.1), (c.0.0, c.1.1)].map(|(u, v)| f.plane([u, v]).map(|x| x / e));
                println!("CELLS #{n} confined {confined} d {:.1} tilt {tilt:.2}\n  A {:.1?}\n  B {:.1?}", d / e, rel(&fa, ca), rel(&fb, cb));
                if let Ok(r) = present_plane(&pb, &near.side(true), &near.vertices, band()) { for q in r.pieces() { println!("  B read {:?} x {:.1?} y {:.1?} zero {}", q.map, (q.x.0 / e, q.x.1 / e), (q.y.0 / e, q.y.1 / e), format!("{:?}", q.zero).chars().take(260).collect::<String>()); } }
                println!("  {got:?}"); }
            if crosses { println!("CERTIFIED CROSSING #{n} seed {}", std::env::var("R_SEED").unwrap_or_default()); bad.push(format!("#{n} t {t} edge {shared_edge} {} | {} depth {:.2} eps h {:.2} eps gam {gam} al {} be {} A {:?} {:?} B {:?} {:?} ta {ta} tb {tb}", kind(&pa, false), kind(&pb, true), depth / eps(), h / eps(), alpha.to_degrees(), beta.to_degrees(), fa.out, fa.inn, fb.out, fb.inn)); }
        }
    }
    println!("draws {asked}");
    println!("cert {cert} ({certt} turned) crossing {cross} ({crosst} turned) clear&turned {free_t} bad {}", bad.len());
    for b in bad.iter().take(12) { println!("{b}"); }
    for (k, n) in &tally { if k.contains("rosses") || k.contains("CROSSES") || k.contains("turned") { println!("COUNT {k}: {n}"); } }
    println!("TOTAL {} certified of {cross} crossing, {asked} draws", bad.len());
}

