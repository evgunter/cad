// Reviewer's scratch oracle, PR 10475.
use super::super::super::*;
use super::super::super::margin_rows::{band, key};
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
struct Leg { phi: f64, kind: u8, bend: f64, l: f64 }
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
            let mut path: Vec<Vec<(f64, f64)>> = vec![(0..=600).map(|k| { let t = cu.t.0 + (cu.t.1 - cu.t.0) * f64::from(k) / 600.0; sp(cu.form.chart().at(at(t)).map(mid)) }).collect()];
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
        if !held { return Some(format!("{:?} m {:e}", f.plane(u), f.m(f.plane(u)))); }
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
    Leg { phi, kind, bend, l }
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

/// Single corners: what is read, against the points.
#[test]
fn r10475_corners_against_points() {
    let mut g = R(seed());
    let (mut turned, mut other, mut un, mut bad) = (0, 0, 0, Vec::new());
    for n in 0..count() {
        let scale = [1.0, 1.0, 1e-3, 1e3][g.k(4) as usize];
        let (ex, ey) = axes(&mut g);
        let far = if g.k(4) == 0 { 1e3 } else { scale };
        let o = [g.r(-far, far), g.r(-far, far), g.r(-far, far)];
        let phi = theta(&mut g);
        let alpha = special(&mut g);
        let (out, inn) = (free(&mut g, phi, scale), free(&mut g, phi + alpha, scale));
        let th = theta(&mut g);
        let so = if g.k(2) == 0 { [0.0; 2] } else { [g.r(-far, far), g.r(-far, far)] };
        let l0 = out.l.min(inn.l);
        let h = l0 * g.lg(1e-4, 0.25);
        let wall = notch(&mut g, alpha, h);
        let f = Face::new(o, ex, ey, (out, 11, 2), (inn, 12, 3), alpha, th, so, wall, g.k(2) == 0);
        if !f.valid(6.0 * h) { continue; }
        let c = cell(&mut g, &f, h);
        let ball = chart_ball(&f.s, c.0, c.1);
        let local = Local::of(&f.b, ball, band());
        let piece = Piece { toward: None, face: FaceKey::default(), surface: &f.s, whole: false, boundary: &f.b, u: c.0, v: c.1, local: &local, ball };
        let (ne, nv): (Vec<usize>, Vec<VertexKey>) = match g.k(3) { 0 => (vec![0], vec![key(1)]), 1 => (vec![1], vec![key(1)]), _ => (vec![], vec![key(1)]) };
        let ne: Vec<usize> = ne.into_iter().filter(|i| local.edges.contains(i)).collect();
        let nv: Vec<VertexKey> = nv.into_iter().filter(|i| local.vertices.contains(i)).collect();
        let got = present_plane(&piece, &ne, &nv, band());
        let t = turned_curve(&got) || matches!(&got, Ok(r) if r.pieces().iter().any(|q| matches!(q.map, Map::Affine{..})) && !matches!(curved_walls(&piece, &in_reach(&piece), [Sheet::Free; 2], &ne, &nv, band()), Some(Ok(_)) | None));
        match &got {
            Ok(r) => { if t { turned += 1 } else { other += 1 }
                if let Some(w) = wrong(&f, c, r, 30.0 * eps() + 1e-12 * far) { for q in r.pieces() { println!("#{n} map {:?}\n  x {:?} y {:?} corner {}", q.map, q.x, q.y, q.corner); if let Zero::Curve(s, cu) = &q.zero { println!("  side {s:?} t {:?} run {}", cu.t, cu.run.is_some()); } } bad.push(format!("#{n} turned {t} a {:.6} {out:?} {inn:?} th {th} h {h:e} near {ne:?} {w}", alpha.to_degrees())); } }
            Err(_) => un += 1,
        }
    }
    println!("turned {turned} other {other} unread {un} bad {}", bad.len());
    for b in bad.iter().take(12) { println!("{b}"); }
    assert!(!bad.iter().any(|b| b.contains("turned true")));
}

/// Pairs: planes through one straight edge, or one vertex.
#[test]
fn r10475_no_crossing_pair_is_certified() {
    let mut g = R(seed());
    let (mut cert, mut certt, mut cross, mut crosst, mut free_t, mut bad) = (0, 0, 0, 0, 0, Vec::new());
    for n in 0..count() {
        let scale = [1.0, 1.0, 1e-2, 1e2][g.k(4) as usize];
        let (ex, ey) = axes(&mut g);
        let o = [g.r(-scale, scale), g.r(-scale, scale), g.r(-scale, scale)];
        let shared_edge = g.k(3) != 0;
        let gam = if g.k(4) == 0 { g.s() * g.lg(1e-6, 1e-1) } else { g.r(0.05, PI - 0.05) * g.s() };
        let (alpha, beta) = (special(&mut g), special(&mut g));
        let ez = cr(ex, ey);
        let guess = scale * g.lg(1e-4, 0.05);
        let (wa, wb) = (notch(&mut g, alpha, guess), notch(&mut g, beta, guess));
        let (ra, rb) = (g.k(2) == 0, g.k(2) == 0);
        let (fa, fb, line): (Face, Face, V3);
        let (ta, tb) = (theta(&mut g), theta(&mut g));
        let ls = scale * g.lg(0.1, 1.0);
        if shared_edge {
            let s = Leg { phi: PI, kind: [0u8, 2, 2][g.k(3) as usize], bend: 0.0, l: ls };
            let ey2 = add([ey[0] * gam.cos(), ey[1] * gam.cos(), ey[2] * gam.cos()], ez, gam.sin());
            let outa = free(&mut g, PI - alpha, scale);
            let innb = free(&mut g, PI + beta, scale);
            fa = Face::new(o, ex, ey, (outa, 21, 4), (s, 20, 2), alpha, ta, [0.0; 2], wa, ra);
            fb = Face::new(o, ex, ey2, (s, 20, 2), (innb, 22, 5), beta, tb, [0.0; 2], wb, rb);
            line = ex;
        } else {
            let w = nm(add(add([0.0; 3], ex, g.r(-1.0, 1.0)), ey, g.r(-1.0, 1.0)));
            let p = cr(ez, w);
            let e2y = add([p[0] * gam.cos(), p[1] * gam.cos(), p[2] * gam.cos()], ez, gam.sin());
            let (p1, p2) = (theta(&mut g), theta(&mut g));
            let a = (free(&mut g, p1, scale), free(&mut g, p1 + alpha, scale));
            let b = (free(&mut g, p2, scale), free(&mut g, p2 + beta, scale));
            fa = Face::new(o, ex, ey, (a.0, 21, 4), (a.1, 23, 6), alpha, ta, [0.0; 2], wa, ra);
            fb = Face::new(o, w, e2y, (b.0, 22, 5), (b.1, 24, 7), beta, tb, [0.0; 2], wb, rb);
            line = w;
        }
        let l = [fa.out.l, fa.inn.l, fb.out.l, fb.inn.l].into_iter().fold(f64::INFINITY, f64::min);
        let h = (l * 0.2).min(guess * g.lg(0.3, 2.0));
        if !fa.valid(6.0 * h) || !fb.valid(6.0 * h) { continue; }
        let (ca, cb) = (cell(&mut g, &fa, h), cell(&mut g, &fb, h));
        let (ba, bb) = (chart_ball(&fa.s, ca.0, ca.1), chart_ball(&fb.s, cb.0, cb.1));
        let (la, lb) = (Local::of(&fa.b, ba, band()), Local::of(&fb.b, bb, band()));
        let near = Near::of(&Shared::of(&fa.b, &fb.b, false), &la, &lb);
        if near.is_empty() { continue; }
        let pa = Piece { toward: None, face: key(1), surface: &fa.s, whole: false, boundary: &fa.b, u: ca.0, v: ca.1, local: &la, ball: ba };
        let pb = Piece { toward: None, face: key(2), surface: &fb.s, whole: false, boundary: &fb.b, u: cb.0, v: cb.1, local: &lb, ball: bb };
        let tr = |p: &Piece<'_>, s: bool| turned_curve(&present_plane(p, &near.side(s), &near.vertices, band()));
        let t = tr(&pa, false) || tr(&pb, true);
        let got = certify_pair(&pa, &pb, &near, band());
        // The two planes meet along `line`.
        let mut depth = 0.0f64;
        for i in 0..400 { for sg in [1.0, -1.0] {
            let p = add(o, line, sg * 4.0 * h * 0.97f64.powi(i));
            let (a, b) = (fa.local(p), fb.local(p));
            if !inside(ca, fa.chart(a)) || !inside(cb, fb.chart(b)) { continue; }
            // Off the shared edge.
            if shared_edge && sg < 0.0 { continue; }
            depth = depth.max(fa.m(a).min(fb.m(b)) * gam.sin().abs());
        } }
        let crosses = depth > 4.0 * eps();
        if crosses { cross += 1; crosst += usize::from(t); } else if t { free_t += 1; }
        if matches!(got, Outcome::Certified { .. }) {
            cert += 1; certt += usize::from(t);
            if crosses { bad.push(format!("#{n} t {t} edge {shared_edge} depth {depth:e} h {h:e} gam {gam} al {} be {} A {:?} {:?} B {:?} {:?} ta {ta} tb {tb}", alpha.to_degrees(), beta.to_degrees(), fa.out, fa.inn, fb.out, fb.inn)); }
        }
    }
    println!("cert {cert} ({certt} turned) crossing {cross} ({crosst} turned) clear&turned {free_t} bad {}", bad.len());
    for b in bad.iter().take(12) { println!("{b}"); }
    assert!(bad.is_empty());
}

/// Corners the stored chart types stuck, asked down: read, still stuck, or never either.
#[test]
fn r10475_stuck_taken_back() {
    let mut g = R(seed());
    let mut tally: BTreeMap<String, (u32, String)> = BTreeMap::new();
    for _ in 0..count() {
        let (phi, alpha) = (theta(&mut g), special(&mut g));
        let (out, inn) = (free(&mut g, phi, 1.0), free(&mut g, phi + alpha, 1.0));
        let f = Face::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], (out, 11, 2), (inn, 12, 3), alpha, 0.0, [0.0; 2], None, false);
        if !f.valid(0.05) { continue; }
        let (ne, nv): (Vec<usize>, Vec<VertexKey>) = match g.k(3) { 0 => (vec![0], vec![]), 1 => (vec![1], vec![]), _ => (vec![], vec![key(1)]) };
        let mut line = Vec::new();
        for h in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
            let c = ((-h, h), (-h, h));
            let ball = chart_ball(&f.s, c.0, c.1);
            let local = Local::of(&f.b, ball, band());
            let piece = Piece { toward: None, face: FaceKey::default(), surface: &f.s, whole: false, boundary: &f.b, u: c.0, v: c.1, local: &local, ball };
            let old = curved_walls(&piece, &in_reach(&piece), [Sheet::Free; 2], &ne, &nv, band());
            let new = present_plane(&piece, &ne, &nv, band());
            let w = |r: &Result<Presentation<'_>, Unpresented>| match r { Ok(_) => 'R', Err(Unpresented::Structural(_)) => 'S', Err(_) => 'l' };
            line.push((old.as_ref().map_or('-', w), w(&new)));
        }
        let olds: String = line.iter().map(|x| x.0).collect();
        let news: String = line.iter().map(|x| x.1).collect();
        if olds.contains('-') || olds.contains('R') { continue; }
        let sig = |s: &str| if s.ends_with('R') { "reads" } else if s.ends_with('S') { "stuck" } else { "local" };
        let k = format!("near {} old {} new {}", if ne.is_empty() { "vertex" } else { "edge" }, sig(&olds), sig(&news));
        let e = tally.entry(k).or_insert((0, String::new()));
        e.0 += 1;
        if e.1.len() < 900 { e.1 += &format!("\n    {olds} {news} a {:.9} ne {ne:?} {out:?} {inn:?}", alpha.to_degrees()); }
    }
    for (k, (n, w)) in tally { println!("{k}: {n}{w}"); }
}

/// A horn no axis reads beside a corner a turned one reads, in one cell.
#[test]
fn r10475_two_stuck_vertices() {
    let (o, ex, ey) = ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let leg = |phi: f64, kind, bend| Leg { phi, kind, bend, l: 0.5 };
    // The horn as the stuck tally found one, and an arc at 45 with a line at 100 off it.
    let horn = Face::new(o, ex, ey, (leg(5.496051381151268, 2, 0.9386), 11, 2), (leg(5.496051381151268 + TAU - 1e-9, 2, 0.05701), 12, 3), TAU - 1e-9, 0.0, [0.0; 2], None, false);
    let q = PI / 4.0;
    let read = Face::new([0.0, 0.02, 0.0], ex, ey, (leg(3.0 * q, 1, 0.5), 13, 5), (leg(100.0f64.to_radians() + TAU, 0, 0.0), 14, 6), 100.0f64.to_radians() + TAU - 3.0 * q, 0.0, [0.0; 2], None, false);
    let mut b = horn.b.clone();
    for mut e in read.b.edges.iter().cloned() { for v in &mut e.ends { if *v == key(1) { *v = key(7); } } b.edges.push(e); }
    for (k, p) in &read.b.vertices { b.vertices.insert(if *k == key(1) { key(7) } else { *k }, *p); }
    for (what, c) in [("both", ((-0.03, 0.03), (-0.01, 0.04))), ("the horn", ((-0.005, 0.005), (-0.005, 0.005))), ("the other", ((-0.003, 0.003), (0.017, 0.023)))] {
        let ball = chart_ball(&horn.s, c.0, c.1);
        let local = Local::of(&b, ball, band());
        let piece = Piece { toward: None, face: FaceKey::default(), surface: &horn.s, whole: false, boundary: &b, u: c.0, v: c.1, local: &local, ball };
        let old = curved_walls(&piece, &in_reach(&piece), [Sheet::Free; 2], &[0, 2], &[], band()).map(|r| r.err());
        let new = present_plane(&piece, &[0, 2], &[], band()).err();
        println!("{what}: holds {:?}\n   the chart {old:?}\n   now {new:?}", local.vertices);
    }
}

/// A near-hairpin the stored axes type stuck, asked as a pair down the cells.
#[test]
fn r10475_stuck_then_split() {
    let gam = 1.0f64;
    let (o, ex) = ([0.0; 3], [1.0, 0.0, 0.0]);
    for dev in [0.0024487f64, 0.02, 0.3] {
    let alpha = TAU - dev;
    let s = Leg { phi: PI, kind: 0, bend: 0.0, l: 0.119 };
    for beta in [PI / 2.0, 200.0f64.to_radians(), alpha] {
        let phi = theta_of();
        let fa = Face::new(o, ex, [0.0, 1.0, 0.0], (Leg { phi: PI - alpha, kind: 1, bend: 0.0613, l: 0.109 }, 21, 4), (s, 20, 2), alpha, phi, [0.0; 2], None, false);
        let fb = Face::new(o, ex, [0.0, gam.cos(), gam.sin()], (s, 20, 2), (Leg { phi: PI + beta, kind: 1, bend: -0.0613, l: 0.109 }, 22, 5), beta, phi, [0.0; 2], None, false);
        let mut line = String::new();
        for h in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
            let c = ((-h, h), (-h, h));
            let (ba, bb) = (chart_ball(&fa.s, c.0, c.1), chart_ball(&fb.s, c.0, c.1));
            let (la, lb) = (Local::of(&fa.b, ba, band()), Local::of(&fb.b, bb, band()));
            let near = Near::of(&Shared::of(&fa.b, &fb.b, false), &la, &lb);
            let pa = Piece { toward: None, face: key(1), surface: &fa.s, whole: false, boundary: &fa.b, u: c.0, v: c.1, local: &la, ball: ba };
            let pb = Piece { toward: None, face: key(2), surface: &fb.s, whole: false, boundary: &fb.b, u: c.0, v: c.1, local: &lb, ball: bb };
            let w = |r: &Result<Presentation<'_>, Unpresented>| match r { Ok(_) => 'R', Err(Unpresented::Structural(_)) => 'S', Err(_) => 'l' };
            line += &format!(" {}{}{}", w(&present_plane(&pa, &near.side(false), &near.vertices, band())), w(&present_plane(&pb, &near.side(true), &near.vertices, band())),
                match certify_pair(&pa, &pb, &near, band()) { Outcome::Certified{..} => "+cert", Outcome::Split{..} => "+split", Outcome::Refuse(_) => "+REFUSE", Outcome::Crosses(_) => "+cross", Outcome::Cusp{..} => "+cusp" });
        }
        println!("dev {dev} rad beta {:.2}:{line}", beta.to_degrees());
    } }
}
fn theta_of() -> f64 { std::env::var("R_TH").ok().and_then(|s| s.parse().ok()).unwrap_or(2.7f64) }
