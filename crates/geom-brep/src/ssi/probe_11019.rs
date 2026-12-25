//! REVIEW probes of PR 11019. Run with `--nocapture`.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::*;
use crate::edge_nurbs::analytic_rung3;
use crate::ssi::certify::{CoverBase, CubeEnd, cube_ends};
use core::sync::atomic::Ordering::SeqCst;
use geom::{Frame, HalfAngle, NurbsCurve3, Radius, RingTorus};
use geom_core::test_support::RawEnds as _;
use geom_core::{Tol, Vec3};
use std::sync::Mutex;

static ONE: Mutex<()> = Mutex::new(());
fn mode(v: u8) { PROBE.store(v, SeqCst); }
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn eps() -> f64 { band().zero() }

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn log(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v.normalize(); }
        }
    }
}
#[derive(Clone, Copy)]
struct Pl { c: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>, n: Vec3<f64> }
impl Pl {
    fn flat() -> Self { Self { c: Point3::origin(), u: Vec3::unit_x(), v: Vec3::unit_y(), n: Vec3::unit_z() } }
    fn turned(r: &mut Rng) -> Self {
        let n = r.dir(); let (u, v) = n.orthonormal_basis();
        Self { c: Point3::new(r.r(-2., 2.), r.r(-2., 2.), r.r(-2., 2.)), u, v, n }
    }
    fn at(&self, x: f64, y: f64, z: f64) -> Point3<f64> { self.c + self.u * x + self.v * y + self.n * z }
    fn dir(&self, x: f64, y: f64, z: f64) -> Vec3<f64> { self.u * x + self.v * y + self.n * z }
}
fn fr(c: Point3<f64>, a: Vec3<f64>) -> Frame<f64> { let a = a.normalize(); Frame::new(c, a, a.orthonormal_basis().0) }
fn tor(c: Point3<f64>, a: Vec3<f64>, big: f64, r: f64) -> Surface<f64> {
    Surface::Torus { frame: fr(c, a), ring: RingTorus::fixture(big, r, Tol::witness()) }
}
fn rod(c: Point3<f64>, a: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder { frame: fr(c, a), radius: Radius::fixture(r, Tol::witness()) }
}
fn ball(c: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere { frame: fr(c, Vec3::unit_z()), radius: Radius::fixture(r, Tol::witness()) }
}
fn cone(c: Point3<f64>, a: Vec3<f64>, h: f64) -> Surface<f64> {
    Surface::Cone { frame: fr(c, a), half_angle: HalfAngle::fixture(h) }
}
/// Signed distance, closed form (independent of the polynomial forms).
fn sd(s: &Surface<f64>, p: Point3<f64>) -> f64 {
    let f = |fr: &Frame<f64>| { let w = p - fr.origin(); let h = w.dot(fr.axis()); ((w - fr.axis() * h).norm(), h, w.norm()) };
    match s {
        Surface::Cylinder { frame, radius, .. } => f(frame).0 - radius.get(),
        Surface::Sphere { frame, radius, .. } => f(frame).2 - radius.get(),
        Surface::Torus { frame, ring, .. } => { let (r, h, _) = f(frame); (r - ring.major_radius()).hypot(h) - ring.minor_radius() }
        Surface::Cone { frame, half_angle, .. } => { let (r, h, _) = f(frame); let a = half_angle.get(); r * a.cos() - h.abs() * a.sin() }
        _ => unreachable!(),
    }
}
fn grad(s: &Surface<f64>, p: Point3<f64>) -> Vec3<f64> {
    let h = 1e-5; let d = |e: Vec3<f64>| (sd(s, p + e * h) - sd(s, p - e * h)) / (2. * h);
    Vec3::new(d(Vec3::unit_x()), d(Vec3::unit_y()), d(Vec3::unit_z())).normalize()
}
/// The kind of a tangency by the distances' second differences: det < 0 a node.
fn kind(a: &Surface<f64>, b: &Surface<f64>, p: Point3<f64>, l: f64) -> f64 {
    let (na, nb) = (grad(a, p), grad(b, p));
    let sg = na.dot(nb).signum();
    let (u, v) = na.orthonormal_basis();
    let h = 1e-4 * l;
    let g = |x: f64, y: f64| { let q = p + u * (x * h) + v * (y * h); sd(a, q) - sg * sd(b, q) };
    let c = g(0., 0.);
    let (xx, yy) = (g(1., 0.) + g(-1., 0.) - 2. * c, g(0., 1.) + g(0., -1.) - 2. * c);
    let xy = (g(1., 1.) + g(-1., -1.) - g(1., -1.) - g(-1., 1.)) / 4.;
    (xx * yy - xy * xy) / (h * h * h * h) * l * l
}
fn boxat(p: Point3<f64>, h: f64) -> Box3 { Box3::between(p, p).pad(h) }
fn mids(z: &[Interval; 4]) -> [f64; 4] { midpoint(z) }

/// Point Newton on Φ from `z`.
fn newton(sys: &System, mut z: [f64; 4]) -> Option<[f64; 4]> {
    for _ in 0..40 {
        let zi = z.map(Interval::point);
        let r = sys.residual(&zi).map(|i| 0.5 * (i.lo() + i.hi()));
        let y = inverse(midpoints(&sys.jacobian(&zi)))?;
        let mut m = 0f64;
        for i in 0..4 { let d: f64 = (0..4).map(|c| y[i][c] * r[c]).sum(); z[i] -= d; if i < 3 { m = m.max(d.abs()); } }
        if !z.iter().all(|x| x.is_finite()) { return None; }
        if m < 1e-13 { return Some(z); }
    }
    None
}
/// Distinct zeros of Φ in the cube found by multistart.
fn zeros(sys: &System, cube: Box3, rng: &mut Rng, n: usize, tol: f64) -> Vec<Point3<f64>> {
    let was = PROBE.load(SeqCst); mode(0);
    let mut out: Vec<Point3<f64>> = vec![];
    for _ in 0..n {
        let p = [cube.x, cube.y, cube.z].map(|i| rng.r(i.lo(), i.hi()));
        let pi = p.map(Interval::point);
        let Some(l) = multiplier(&sys.f, &sys.g, &pi) else { continue };
        let l = 0.5 * (l.lo() + l.hi());
        if let Some(z) = newton(sys, [p[0], p[1], p[2], l]) {
            let q = Point3::new(z[0], z[1], z[2]);
            let inside = [cube.x, cube.y, cube.z].iter().zip(z).all(|(i, v)| i.lo() < v && v < i.hi());
            if inside && out.iter().all(|o| o.distance(q) > tol) { out.push(q); }
        }
    }
    mode(was);
    out
}

/// 1. Derivative enclosures against the closed form in the torus's own frame.
#[test]
fn p1_derivatives() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner()); mode(0);
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let (mut n, mut worst, mut bad, mut tight) = (0u64, 0f64, 0u64, 0f64);
    for k in 0..4000 {
        let mut pl = Pl::turned(&mut rng);
        if k % 2 == 1 { pl.n = -pl.n; pl.v = -pl.v; }
        let big = rng.log(1e-2, 1e2);
        let r = match k % 4 { 0 => big * (1. - 1e-6), 1 => big * 0.999, _ => big * rng.r(0.01, 0.99) };
        let t = tor(pl.c, pl.n, big, r);
        let form = Form::of(&t).unwrap();
        let phi = rng.r(0., 6.3);
        let v: f64 = match k % 5 { 0 => core::f64::consts::PI, 1 => core::f64::consts::FRAC_PI_2, 2 => -core::f64::consts::FRAC_PI_2, _ => rng.r(0., 6.3) };
        let rho = big + r * v.cos();
        let c = pl.at(rho * phi.cos(), rho * phi.sin(), r * v.sin());
        let half = r * rng.log(1e-6, 0.8);
        let b = boxat(c, half);
        let w = [b.x, b.y, b.z];
        let (g, h) = (form.half_gradient(&w), form.half_hessian(&w));
        for s in 0..60 {
            let e = |rng: &mut Rng| if s < 20 { if rng.u() < 0.5 { -half } else { half } } else { rng.r(-half, half) };
            let d = Vec3::new(e(&mut rng), e(&mut rng), e(&mut rng));
            let p = c + d;
            let q = p - pl.c;
            let (x, y, z) = (q.dot(pl.u), q.dot(pl.v), q.dot(pl.n));
            let f4 = 4. * big * big;
            let a = x * x + y * y + z * z + big * big - r * r;
            let gl = pl.dir(2. * a * x - f4 * x, 2. * a * y - f4 * y, 2. * a * z);
            let col = |i: usize| match i {
                0 => pl.dir(2. * a + 4. * x * x - f4, 4. * x * y, 4. * x * z),
                1 => pl.dir(4. * x * y, 2. * a + 4. * y * y - f4, 4. * y * z),
                _ => pl.dir(4. * x * z, 4. * y * z, 2. * a + 4. * z * z),
            };
            let cs = [col(0), col(1), col(2)];
            let comp = |v: Vec3<f64>, i: usize| [v.x, v.y, v.z][i];
            let scale = big * big;
            for i in 0..3 {
                let miss = |i: Interval, v: f64| ((i.lo() - v).max(v - i.hi())).max(0.);
                let m = miss(g[i], comp(gl, i)) / (scale * big);
                n += 1; worst = worst.max(m); if m > 1e-12 { bad += 1; }
                for j in 0..3 {
                    // H = Σ_k col_k ⊗ e_k
                    let hv = comp(cs[0], i) * comp(pl.u, j) + comp(cs[1], i) * comp(pl.v, j) + comp(cs[2], i) * comp(pl.n, j);
                    let m = miss(h[i][j], hv) / scale;
                    n += 1; worst = worst.max(m); if m > 1e-12 { bad += 1; }
                    tight = tight.max((h[i][j].hi() - h[i][j].lo()) / scale / (half / big));
                }
            }
        }
    }
    println!("P1 eps {:e}: {n} reads, {bad} outside, worst relative miss {worst:e}, widest hessian/(half) {tight:.2}", eps());
    assert_eq!(bad, 0);
}

/// A pair touching at `p`, one a torus.
fn tangent_pair(rng: &mut Rng, k: usize) -> (Surface<f64>, Surface<f64>, Point3<f64>, f64, &'static str) {
    let pl = Pl::turned(rng);
    let big = 1.0;
    let r = if k % 7 == 0 { 0.999 } else { rng.r(0.05, 0.95) };
    let t = tor(pl.c, pl.n, big, r);
    let v: f64 = match k % 5 { 0 => core::f64::consts::PI, 1 => core::f64::consts::FRAC_PI_2, _ => rng.r(0., 6.283) };
    let ph = rng.r(0., 6.283);
    let rho = big + r * v.cos();
    let p = pl.at(rho * ph.cos(), rho * ph.sin(), r * v.sin());
    let n = pl.dir(v.cos() * ph.cos(), v.cos() * ph.sin(), v.sin());
    let n = if rng.u() < 0.5 { n } else { -n };
    let (a, b) = n.orthonormal_basis();
    let th = rng.r(0., 6.283);
    let ax = a * th.cos() + b * th.sin();
    let (rr, q) = (rng.log(0.03, 5.), rng.u());
    match k % 4 {
        0 => (t, rod(p - n * rr, ax, rr), p, r.min(rr), "rod"),
        1 => (t, ball(p - n * rr, rr), p, r.min(rr), "ball"),
        2 => {
            // Second torus touching at p from its own meridian angle.
            let r2 = rr.min(0.8); let big2 = r2 * (1.05 + 2. * q); let v2 = rng.r(0., 6.283);
            // normal n = cos v2·e + sin v2·axis with e ⟂ axis; pick axis = sin v2·n + cos v2·ax
            let axis = n * v2.sin() + ax * v2.cos();
            let e = n * v2.cos() - ax * v2.sin();
            let c = p - e * (big2 + r2 * v2.cos()) - axis * (r2 * v2.sin());
            (t, tor(c, axis, big2, r2), p, r.min(r2), "torus")
        }
        _ => {
            // Cone with generator ax through p, normal n: apex at distance rr.
            let al = rng.r(0.1, 1.4);
            let axis = ax * al.cos() - n * al.sin();
            (t, cone(p - ax * rr, axis, al), p, r.min(rr * al.sin()), "cone")
        }
    }
}

/// 2. Random tangencies in random cubes: uniqueness and kind, as written and
/// with the Hessian read at the middle.
#[test]
fn p2_random_tangencies() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for m in [0u8, 1] {
        let mut rng = Rng(77777);
        let (mut node, mut touch, mut other, mut multi, mut wrong) = (0, 0, 0, 0, 0);
        let mut offc = 0;
        for k in 0..12000 {
            let (a, b, p, l, what) = tangent_pair(&mut rng, k);
            let half = l * rng.log(1e-5, 0.7);
            let c = p + rng.dir() * (half * rng.r(0., 0.9));
            let cube = boxat(c, half);
            let (a, b) = if rng.u() < 0.5 { (a, b) } else { (b, a) };
            mode(m);
            let read = tangency_in(&a, &b, cube, band());
            let is_node = match read { Reading::Node(_) => true, Reading::Touch => false, Reading::Refused(w) => {
                other += 1;
                if matches!(w, CrossingRefusal::NoTangency | CrossingRefusal::OffPartner) { offc += 1; println!("P2 mode {m}: {what} half {half:e} a true tangency read {w:?}"); }
                continue } };
            if is_node { node += 1 } else { touch += 1 }
            let (f, g) = (Form::of(&a).unwrap(), Form::of(&b).unwrap());
            let sys = if multiplier(&f, &g, &[cube.x, cube.y, cube.z]).is_some() { System { f, g } } else { System { f: g, g: f } };
            let z = zeros(&sys, cube, &mut rng, 40, half * 1e-3);
            if z.len() > 1 { multi += 1; if multi < 4 { println!("P2 mode {m}: {what} half/l {:e}: {} criticals, values {:?}", half / l, z.len(), z.iter().map(|p| (sd(&a, *p), sd(&b, *p))).collect::<Vec<_>>()); } }
            mode(0);
            let det = kind(&a, &b, p, l);
            if (det < 0.) != is_node && det.abs() > 1e-3 { wrong += 1; println!("P2 mode {m}: WRONG KIND {what} det {det:e} read node={is_node}"); }
        }
        mode(0);
        println!("P2 eps {:e} mode {m}: node {node} touch {touch} refused {other} (false 'no tangency' {offc}); cubes with >1 critical {multi}; wrong kinds {wrong}", eps());
    }
}

/// The ring and the rod of tube `r`, `r2` whose tops share a plane and cross at x = ±s.
fn twice(pl: &Pl, r: f64, r2: f64, s: f64) -> (Surface<f64>, Surface<f64>) {
    let y0 = -(1. - s * s).sqrt();
    (tor(pl.c, pl.n, 1., r), rod(pl.at(0., y0, r - r2), pl.u, r2))
}

/// 3. Two nodes in one cube about the first.
#[test]
fn p3_two_nodes_in_one_cube() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for m in [0u8, 1] {
        let mut rng = Rng(4242);
        let (mut asked, mut claimed) = (0, 0);
        let mut shown = 0;
        for k in 0..6000 {
            let pl = if k % 2 == 0 { Pl::flat() } else { Pl::turned(&mut rng) };
            let r = rng.r(0.05, 0.9);
            let r2 = if k % 3 == 0 { r } else { rng.r(0.05, 0.9) };
            let s = rng.log(1e-5, 0.2);
            let (t, c) = twice(&pl, r, r2, s);
            let two_rings = k % 5 == 0;
            let c = if two_rings {
                // ring of centre (0,−d) crossing at ±s in the same plane
                let d = 2. * (1. - s * s).sqrt();
                tor(pl.at(0., -d, 0.), pl.n, 1., r)
            } else { c };
            let y0 = -(1. - s * s).sqrt();
            let (na, nb) = (pl.at(s, y0, r), pl.at(-s, y0, r));
            let half = s * rng.r(2.01, 6.);
            let at = if k % 4 < 2 { na } else { na + rng.dir() * (0.01 * s) };
            let cube = boxat(at, half);
            if !boxat(nb, 0.).contained_in(cube) { continue; }
            for (o, (a, b)) in [(&t, &c), (&c, &t)].into_iter().enumerate() {
                asked += 1;
                mode(m);
                let read = tangency_in(a, b, cube, band());
                mode(0);
                if matches!(read, Reading::Node(_) | Reading::Touch) {
                    claimed += 1;
                    if shown < 8 { shown += 1;
                        println!("P3 mode {m}: FALSE order {o} rings {two_rings} r {r:.3} r2 {r2:.3} s {s:e} half {half:e} flat {}: {read:?}; the other node's distances {:e} {:e}", k % 2 == 0, sd(a, nb), sd(b, nb));
                    }
                }
            }
        }
        println!("P3 eps {:e} mode {m}: {asked} cubes hold two nodes, {claimed} read one alone", eps());
    }
}

fn fitted(at: impl Fn(f64) -> Point3<f64>, n: usize, add: &[f64]) -> NurbsCurve3<f64> {
    let params: Vec<f64> = (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
    let pts: Vec<_> = params.iter().map(|&t| at(t)).collect();
    NurbsCurve3::interpolate_with_params(&pts, 5, &params).unwrap().refine_knots(add).unwrap()
}
fn grades() -> Vec<f64> { (1..60).map(|k| 0.75f64.powi(k)).rev().collect() }
fn off(c: &NurbsCurve3<f64>, a: &Surface<f64>, b: &Surface<f64>) -> f64 {
    (0..=2000).map(|i| c.eval(i as f64 / 2000.)).map(|p| sd(a, p).abs().max(sd(b, p).abs())).fold(0., f64::max)
}

/// 4. Carriers from node A through node B and on, both nodes in A's cube.
#[test]
fn p4_through_the_second_node() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let pl = Pl::flat();
    let widest = |ext: f64| crate::ssi::march::node_cube_half(band().escalate(), ext);
    for r in [0.1, 0.4] {
        for f in [0.02, 0.05, 0.1, 0.15, 0.25, 0.4, 0.6, 1.5, 4.] {
            let len = 0.5_f64;
            let s = f * widest(len);
            if s < 20. * eps() || s > 0.2 { continue; }
            let (t, c) = twice(&pl, r, r, s);
            let y0 = -(1. - s * s).sqrt();
            // The arch ρ − R = y − y0 = w: x² = s² + 2w(1 − y0).
            let on = |x: f64| { let w = (x * x - s * s) / (2. * (1. - y0)); pl.at(x, y0 + w, (r * r - w * w).sqrt()) };
            let g = |t: f64| t * (4. * t + 1.) / 5.;
            let through = fitted(|u| on(s - (s + len) * g(u)), 192, &grades());
            let right = fitted(|u| on(s + (len - s) * g(u)), 192, &grades());
            for m in [0u8, 1, 2] {
                let ends = |cv: &NurbsCurve3<f64>, a, b| { cube_ends(&CoverBase::of(cv), (a, b), (band(), len)) };
                mode(m);
                let (th1, th2) = (analytic_rung3(&through, through.domain(), &t, &c, band()), analytic_rung3(&through, through.domain(), &c, &t, band()));
                let ok = (analytic_rung3(&right, right.domain(), &t, &c, band()), analytic_rung3(&right, right.domain(), &c, &t, band()));
                let e = (ends(&through, &t, &c)[0], ends(&through, &c, &t)[0]);
                mode(0);
                println!("P4 eps {:e} r {r} s {s:e} ({f} of the cube) mode {m}: THROUGH both nodes {}/{} (off {:.1e}), RIGHT arc {}/{}; end {e:?} {}", eps(), th1.is_ok(), th2.is_ok(), off(&through, &t, &c), ok.0.is_ok(), ok.1.is_ok(),
                    ok.0.err().map(|e| e.to_string().chars().take(150).collect::<String>()).unwrap_or_default());
            }
        }
    }
}

/// 4b. A carrier that leaves the node the wrong way inside the cube and doubles back.
#[test]
fn p4b_doubles_back_inside_the_cube() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let pl = Pl::flat();
    let (r, y0) = (0.1, r_const());
    fn r_const() -> f64 { 0.1 }
    let t = tor(pl.c, pl.n, 0.9, r);
    let c = rod(pl.at(0., y0, 0.), pl.u, r);
    let ring = |th: f64| { let w = r * th.sin(); let rho = 0.9 + w; let y = y0 - w; pl.at(((rho - y) * (rho + y)).sqrt(), y, r * th.cos()) };
    // The quadric's own: 45° cone and the grazing rod.
    let k = cone(Point3::origin(), Vec3::unit_z(), core::f64::consts::FRAC_PI_4);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let g = rod(Point3::new(0., 0., 1.), Vec3::unit_x(), h);
    let quad = |x: f64| { let z = 0.5 + x * h; Point3::new(x, (z * z - x * x).sqrt(), z) };
    for a in [0.0, 0.01, 0.03, 0.05, 0.08, 0.12, 0.2, 0.4] {
        let len = 0.5;
        let u = |t: f64| len * t * (t - a) / (1. - a);
        let c1 = fitted(|t| ring(u(t)), 192, &grades());
        let c2 = fitted(|t| quad(u(t)), 192, &grades());
        let dip = len * a * a / 4. / (1. - a);
        let one = analytic_rung3(&c1, c1.domain(), &t, &c, band());
        let two = analytic_rung3(&c2, c2.domain(), &k, &g, band());
        println!("P4b eps {:e} dip {dip:e}: torus pair ok={} (off {:.1e}), cone pair ok={} (off {:.1e}) {:?}", eps(), one.is_ok(), off(&c1, &t, &c), two.is_ok(), off(&c2, &k, &g),
            one.err().map(|e| e.to_string().chars().take(140).collect::<String>()));
    }
}

/// The partner of a parallel axis `d` off, its radius at height z.
#[derive(Clone, Copy, Debug)]
enum Other { Cyl(f64), Ball(f64, f64), Cone(f64, f64), Tor(f64, f64, f64, f64) }
impl Other {
    fn rho(self, z: f64) -> f64 { match self {
        Self::Cyl(q) => q, Self::Ball(h, q) => (q * q - (z - h).powi(2)).sqrt(),
        Self::Cone(h, a) => (z - h).abs() * a.tan(),
        Self::Tor(h, b, q, sg) => b + sg * (q * q - (z - h).powi(2)).sqrt() } }
    fn surface(self, pl: &Pl, d: f64) -> Surface<f64> { match self {
        Self::Cyl(q) => rod(pl.at(d, 0., 0.), pl.n, q), Self::Ball(h, q) => ball(pl.at(d, 0., h), q),
        Self::Cone(h, a) => cone(pl.at(d, 0., h), pl.n, a), Self::Tor(h, b, q, _) => tor(pl.at(d, 0., h), pl.n, b, q) } }
}

/// 3b. Open edges: main's reading against this PR's. Offset partners and coaxial circles.
#[test]
fn p5_main_against_here() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut rng = Rng(31337);
    let (mut n, mut both, mut lost, mut won, mut un, mut nd) = (0, 0, 0, 0, 0, 0);
    let mut shown = 0;
    for k in 0..700 {
        let pl = if k % 2 == 0 { Pl::flat() } else { Pl::turned(&mut rng) };
        let r = rng.r(0.05, 0.9);
        let t = tor(pl.c, pl.n, 1., r);
        let coax = k % 3 == 0;
        let v0 = rng.r(0., 6.28);
        let z0 = r * v0.sin(); let rho0 = 1. + r * v0.cos();
        let d = if coax { 0. } else if k % 3 == 1 { rng.log(1e-5, 0.1) } else { rng.r(0.1, 1.) };
        let near = if coax { rho0 } else { rho0 * rng.r(0.7, 1.3) };
        let o = match k % 4 {
            0 => Other::Cyl(near),
            1 => { let h = rng.r(-1., 1.); Other::Ball(h, near.hypot(z0 - h)) }
            2 => { let a = rng.r(0.2, 1.3); Other::Cone(z0 - near / a.tan() * if rng.u() < 0.5 { 1. } else { -1. }, a) }
            _ => { let q = rng.r(0.1, 0.5) * near; let v2: f64 = rng.r(0., 6.28); if near - q * v2.cos() <= q * 1.05 { continue; }
                   Other::Tor(z0 - q * v2.sin(), near - q * v2.cos(), q, v2.cos().signum()) }
        };
        let s = o.surface(&pl, d);
        let at = |v: f64| {
            if coax { return Some(pl.at(rho0 * v.cos(), rho0 * v.sin(), z0)); }
            let (rho, z) = (1. + r * v.cos(), r * v.sin());
            let rr = o.rho(z);
            let x = (rho * rho + d * d - rr * rr) / (2. * d);
            let y2 = rho * rho - x * x;
            (y2 > 0.02 && rr.is_finite()).then(|| pl.at(x, y2.sqrt(), z))
        };
        // A stretch of the parameter where the section is read.
        let mut w = if coax { if k % 6 == 0 { (0., 1.3) } else { (rng.r(0., 3.), 4.) } } else { (rng.r(0., 6.28), 0.) };
        if !coax {
            let mut found = false;
            for _ in 0..200 { let a = rng.r(0., 6.28); let l = rng.r(0.02, 0.4);
                if (0..=40).all(|i| at(a + l * i as f64 / 40.).is_some()) { w = (a, a + l); found = true; break; } }
            if !found { continue; }
        }
        let c = fitted(|u| at(w.0 + (w.1 - w.0) * u).unwrap(), 64, &[]);
        if off(&c, &t, &s) > 0.3 * eps() { continue; }
        for (a, b) in [(&t, &s), (&s, &t)] {
            n += 1;
            mode(2); let main = analytic_rung3(&c, c.domain(), a, b, band());
            mode(0); let here = analytic_rung3(&c, c.domain(), a, b, band());
            let e = cube_ends(&CoverBase::of(&c), (a, b), (band(), 1.));
            if e.iter().any(|e| matches!(e, CubeEnd::Unclaimed(..))) { un += 1; }
            if e.iter().any(|e| matches!(e, CubeEnd::Node(..))) { nd += 1; }
            match (main.is_ok(), here.is_ok()) { (true, true) => both += 1, (false, true) => won += 1, (true, false) => {
                lost += 1;
                if shown < 12 { shown += 1; println!("P5 LOST coax {coax} d {d:e} r {r:.3} {o:?} flat {}: {e:?} {}", k % 2 == 0, here.unwrap_err()); }
            } _ => {} }
        }
    }
    println!("P5 eps {:e}: {n} edges: certified both {both}, main only {lost}, here only {won}; ends unclaimed {un}, node {nd}", eps());
}

/// 3c. The seed cube at transverse points of a section: what is not read `NoTangency`.
#[test]
fn p6_seed_at_transverse_points() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner()); mode(0);
    let mut rng = Rng(99);
    let seed = crate::ssi::node::NODE_END_SEED * band().escalate();
    let mut tally: std::collections::BTreeMap<String, (u32, f64)> = Default::default();
    for k in 0..60000 {
        let pl = if k % 2 == 0 { Pl::flat() } else { Pl::turned(&mut rng) };
        let r = rng.r(0.05, 0.95);
        let t = tor(pl.c, pl.n, 1., r);
        let coax = k % 3 == 0;
        let v: f64 = rng.r(0., 6.28); let ph = if k % 9 == 0 { 0. } else { rng.r(0., 6.28) };
        let (rho, z) = (1. + r * v.cos(), r * v.sin());
        let p = pl.at(rho * ph.cos(), rho * ph.sin(), z);
        let ang = rng.log(1e-7, 1.5);
        let s = if coax {
            match k % 4 { 0 => rod(pl.c, pl.n, rho), 1 => { let h = rng.r(-1., 1.); ball(pl.at(0., 0., h), rho.hypot(z - h)) }
                _ => { let a = rng.r(0.2, 1.3); cone(pl.at(0., 0., z - rho / a.tan()), pl.n, a) } }
        } else {
            // touching at an angle `ang`: a rod or ball through p.
            let n = pl.dir(v.cos() * ph.cos(), v.cos() * ph.sin(), v.sin());
            let (a, b) = n.orthonormal_basis(); let th = rng.r(0., 6.28);
            let e = a * th.cos() + b * th.sin(); let e2 = n.cross(e);
            let m = n * ang.cos() + e2 * ang.sin(); let q = rng.log(0.05, 3.);
            if k % 2 == 0 { rod(p - m * q, e, q) } else { ball(p - m * q, q) }
        };
        let (na, nb) = (grad(&t, p), grad(&s, p));
        let sin = na.cross(nb).norm();
        for (o, (a, b)) in [(&t, &s), (&s, &t)].into_iter().enumerate() {
            let what = match tangency_in(a, b, boxat(p, seed), band()) { Reading::Node(_) => "Node".into(), Reading::Touch => "Touch".into(), Reading::Refused(w) => format!("{w:?}") };
            let kd = if coax { ["coax rod", "coax ball", "coax cone", "coax cone"][k % 4] } else { "crossing" };
            let e = tally.entry(format!("{kd} order {o} {what}")).or_insert((0, 0.));
            e.0 += 1; e.1 = e.1.max(sin);
        }
    }
    println!("P6 eps {:e} (seed half {seed:e}): reading -> (count, largest sine of the crossing angle)", eps());
    for (k, v) in tally { println!("  {k}: {} , {:.3e}", v.0, v.1); }
}

/// The torus's distance Hessian etc in closed form; the tangency's kind from them.
fn hess(s: &Surface<f64>, p: Point3<f64>, a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    let parts = |fr: &Frame<f64>| { let w = p - fr.origin(); let h = w.dot(fr.axis()); let q = w - fr.axis() * h; (q.normalize(), q.norm(), h, w) };
    match s {
        Surface::Cylinder { frame, .. } => { let (e, r, _, _) = parts(frame); let f = frame.axis().cross(e); a.dot(f) * b.dot(f) / r }
        Surface::Sphere { frame, .. } => { let (_, _, _, w) = parts(frame); let n = w.normalize(); (a.dot(b) - a.dot(n) * b.dot(n)) / w.norm() }
        Surface::Cone { frame, half_angle, .. } => { let (e, r, _, _) = parts(frame); let f = frame.axis().cross(e); a.dot(f) * b.dot(f) * half_angle.get().cos() / r }
        Surface::Torus { frame, ring, .. } => { let (e, r, h, _) = parts(frame); let f = frame.axis().cross(e); let d = (r - ring.major_radius()).hypot(h);
            let n = e * ((r - ring.major_radius()) / d) + frame.axis() * (h / d); let t = f.cross(n);
            a.dot(f) * b.dot(f) * ((r - ring.major_radius()) / d) / r + a.dot(t) * b.dot(t) / d }
        _ => unreachable!(),
    }
}
#[test]
fn p7_kinds_in_closed_form() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for m in [0u8, 1] {
        let mut rng = Rng(555);
        let (mut read, mut wrong, mut least) = (0, 0, f64::MAX);
        for k in 0..60000 {
            let (a, b, p, l, what) = tangent_pair(&mut rng, k);
            let half = l * rng.log(1e-6, 0.7);
            let cube = boxat(p + rng.dir() * (half * rng.r(0., 0.9)), half);
            mode(m);
            let node = match tangency_in(&a, &b, cube, band()) { Reading::Node(_) => true, Reading::Touch => false, _ => continue };
            mode(0);
            let n = { let g = grad(&a, p); g }; let sg = n.dot(grad(&b, p)).signum();
            let (u, v) = n.orthonormal_basis();
            let h = |x, y| hess(&a, p, x, y) - sg * hess(&b, p, x, y);
            let (xx, xy, yy) = (h(u, u), h(u, v), h(v, v));
            let (det, scale) = (xx * yy - xy * xy, xx * xx + yy * yy + 2. * xy * xy);
            read += 1;
            if (det < 0.) != node { if det.abs() > 1e-7 * scale { wrong += 1; println!("P7 mode {m} WRONG {what} det/scale {:e} node={node} k%7={} k%5={}", det / scale, k % 7, k % 5); } }
            else { least = least.min(det.abs() / scale); }
        }
        mode(0);
        println!("P7 eps {:e} mode {m}: {read} read a kind, {wrong} wrong; least |det|/|H|² read right {least:e}", eps());
    }
}

/// 3d. A right-angled coaxial rod and ring: the end's reading and the certificate, main and here.
#[test]
fn p8_coaxial_rod() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut rng = Rng(2024);
    let (mut n, mut lost, mut un) = (0, 0, 0);
    let mut shown = 0;
    for k in 0..160 {
        let pl = if k % 2 == 0 { Pl::flat() } else { Pl::turned(&mut rng) };
        let r = rng.r(0.1, 0.9); let v = rng.r(0., 6.28);
        let (rho, z) = (1. + r * v.cos(), r * v.sin());
        let t = tor(pl.c, pl.n, 1., r); let c = rod(pl.c, pl.n, rho);
        let a0 = if k % 4 == 0 { 0. } else { rng.r(0., 6.) };
        let cv = fitted(|u| pl.at(rho * (a0 + 0.4 * u).cos(), rho * (a0 + 0.4 * u).sin(), z), 40, &[]);
        if off(&cv, &t, &c) > 0.3 * eps() { continue; }
        for (o, (a, b)) in [(&t, &c), (&c, &t)].into_iter().enumerate() {
            n += 1;
            mode(2); let main = analytic_rung3(&cv, cv.domain(), a, b, band()).is_ok();
            mode(0); let here = analytic_rung3(&cv, cv.domain(), a, b, band());
            let e = cube_ends(&CoverBase::of(&cv), (a, b), (band(), 0.4 * rho));
            let bad = e.iter().any(|e| matches!(e, CubeEnd::Unclaimed(..))); if bad { un += 1; }
            if main && here.is_err() { lost += 1; if shown < 4 { shown += 1; println!("P8 LOST order {o} flat {} R 1 r {r:.6} rod {rho:.6} (sine of the angle {:.3}) from azimuth {a0:.3}: {e:?}: {}", k % 2 == 0, v.sin().abs(), here.unwrap_err()); } }
        }
    }
    println!("P8 eps {:e}: {n} edges, unclaimed ends {un}, certified on main and refused here {lost}", eps());
}

/// 4 again, unequal tubes and finer spans, looking for a false certificate under the fault.
#[test]
fn p9_through_the_second_node_finer() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let pl = Pl::flat();
    let len = 0.3_f64;
    let widest = crate::ssi::march::node_cube_half(band().escalate(), len);
    let mut tally = [[0u32; 2]; 3]; let mut n = 0;
    let mut why = String::new();
    for (r, r2) in [(0.1, 0.1), (0.1, 0.3), (0.3, 0.1), (0.5, 0.5), (0.8, 0.8)] {
        for f in [0.1, 0.2, 0.3, 0.35, 0.4, 0.45, 0.48] {
            let s = f * widest;
            if s < 20. * eps() { continue; }
            let (t, c) = twice(&pl, r, r2, s);
            let y0 = -(1. - s * s).sqrt();
            let w2 = |w1: f64| { let d = w1 * w1 / (r + (r * r - w1 * w1).sqrt()); w1 * ((2. * r2 - d) / (r + (r * r - w1 * w1).sqrt())).sqrt() };
            let x2 = |w: f64| { let q = w2(w); s * s + 2. * w + w * w - 2. * y0 * q - q * q };
            let on = |x: f64| { let (mut lo, mut hi) = (-0.05f64, 0.09f64);
                for _ in 0..200 { let m = 0.5 * (lo + hi); if x2(m) < x * x { lo = m } else { hi = m } }
                let w = 0.5 * (lo + hi); pl.at(x, y0 + w2(w), (r * r - w * w).sqrt()) };
            let g = |t: f64| t * (8. * t + 1.) / 9.;
            let fine: Vec<f64> = (1..160).map(|k| 0.9f64.powi(k)).rev().collect();
            let cv = fitted(|u| on(s - (s + len) * g(u)), 220, &fine);
            if off(&cv, &t, &c) > 0.4 * eps() { println!("P9 r {r} r2 {r2} s {s:e} FIXTURE off {:e}", off(&cv, &t, &c)); continue; }
            n += 1;
            for (o, (a, b)) in [(&t, &c), (&c, &t)].into_iter().enumerate() { for m in [0u8, 1, 2] {
                mode(m); let e = cube_ends(&CoverBase::of(&cv), (a, b), (band(), len))[0]; let ok = analytic_rung3(&cv, cv.domain(), a, b, band()); mode(0);
                if ok.is_ok() { tally[m as usize][o] += 1; println!("P9 mode {m} FALSE CERTIFICATE order {o} r {r} r2 {r2}, nodes at x = ±{s:e}, the cube {e:?}; carrier from +s through −s to −{len}"); }
                else if m == 1 { why = format!("{e:?} {}", ok.unwrap_err()); }
            } }
        }
    }
    println!("P9 eps {:e}: {n} carriers through both nodes; certified [ring first, rod first]: as written {:?}, Hessian at the middle {:?}, main {:?}; last fault refusal {}", eps(), tally[0], tally[1], tally[2], why.chars().take(250).collect::<String>());
}

/// 4c. The overrun in metres and in ε, with controls, and at Interval.
#[test]
fn p10_overrun_and_back() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    use geom_core::scalar_map::Included;
    let pl = Pl::flat();
    let (big, r) = (0.9, 0.1);
    let t = tor(pl.c, pl.n, big, r);
    let c = rod(pl.at(0., 0.1, 0.), pl.u, r);
    let ring = |th: f64| { let w = r * th.sin(); let rho = big + w; let y = 0.1 - w; pl.at(((rho - y) * (rho + y)).sqrt(), y, r * th.cos()) };
    let len = core::f64::consts::FRAC_PI_2;
    for a in [0.0, 0.002, 0.01, 0.03, 0.06, 0.1, 0.15, 0.2, 0.3] {
        let u = |t: f64| len * t * (t - a) / (1. - a);
        let cv = fitted(|t| ring(u(t)), 192, &grades());
        let far = (0..=4000).map(|i| cv.eval(a * i as f64 / 4000.).distance(ring(0.))).fold(0., f64::max);
        let from = fitted(|t| ring(0.3 + u(t) * 0.7), 192, &grades());
        let ask = |m, cv: &NurbsCurve3<f64>| { mode(m); let x = analytic_rung3(cv, cv.domain(), &t, &c, band()); mode(0); x };
        let here = ask(0, &cv);
        let i = { let ci: NurbsCurve3<Interval> = cv.included(); let (ti, ki): (Surface<Interval>, Surface<Interval>) = (t.included(), c.included());
            analytic_rung3(&ci, (Interval::point(0.), Interval::point(1.)), &ti, &ki, band()).is_ok() };
        println!("P10 eps {:e}: overruns the node by {far:e} m = {:.0} eps and returns (off both surfaces {:.1e}): here ok={} main ok={} Interval ok={i}; the same dip from θ = 0.3 ok={}", eps(), far / eps(), off(&cv, &t, &c), here.is_ok(), ask(2, &cv).is_ok(), ask(0, &from).is_ok());
    }
    // Radii known to ±1e-7 only.
    let cv = fitted(|t| ring(len * t), 192, &grades());
    let ci: NurbsCurve3<Interval> = cv.included();
    for w in [0., 0.1 * eps(), 2. * eps(), 100. * eps()] {
        let near = |x: f64| Interval::from_bounds(x - w, x + w);
        let ti = Surface::Torus { frame: Included::included::<Interval>(&fr(pl.c, pl.n)), ring: RingTorus::fixture(near(big), near(r), Tol::witness()) };
        let ki: Surface<Interval> = c.included();
        println!("P10 eps {:e}: radii to ±{w:e} at Interval: ok={}", eps(), analytic_rung3(&ci, (Interval::point(0.), Interval::point(1.)), &ti, &ki, band()).is_ok());
    }
}

/// The edge's door at rest ([`crate::EdgeCurve::certify`]).
fn door(c: &NurbsCurve3<f64>, a: &Surface<f64>, b: &Surface<f64>) -> Result<(), crate::CertifyError> {
    use crate::*;
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(c.clone()));
    let mut arena: slotmap::SlotMap<SurfaceKey, Surface<f64>> = slotmap::SlotMap::with_key();
    let (k1, k2) = (arena.insert(a.clone()), arena.insert(b.clone()));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection { pair: SurfacePair::new(k1, k2), selector: CurveSelector::Witness(carrier.eval(0.5)) },
        carrier: carrier.clone(), param_start: 0.0, param_end: 1.0,
    };
    EdgeCurve::certify(spec, carrier.eval(0.0), carrier.eval(1.0), |k| arena.get(k).cloned().ok_or(SurfaceMiss::Stale),
        ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)), band(), NurbsLane::certified()).map(|_| ())
}

/// 3e. A coaxial section's arc from azimuth 0, a rational quadratic, its start exactly on the frame's axis.
#[test]
fn p11_coaxial_arcs_from_azimuth_zero() {
    use geom_core::spline::KnotVector;
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut rng = Rng(11);
    let arc = |rho: f64, z: f64, turn: f64, n: usize| {
        let h = turn / n as f64 / 2.;
        let (mut ctl, mut w, mut k) = (vec![Point3::new(rho, 0., z)], vec![1.0], vec![0.0; 3]);
        for i in 0..n { let m = h * (2 * i + 1) as f64; let b = h * (2 * i + 2) as f64;
            ctl.push(Point3::new(rho * m.cos() / h.cos(), rho * m.sin() / h.cos(), z)); w.push(h.cos());
            ctl.push(Point3::new(rho * b.cos(), rho * b.sin(), z)); w.push(1.0);
            let t = (i + 1) as f64 / n as f64; k.extend([t, t]); }
        k.push(1.0);
        NurbsCurve3::new(KnotVector::clamped(k, 2).unwrap(), ctl, w).unwrap()
    };
    let mut tally: std::collections::BTreeMap<String, [u32; 5]> = Default::default();
    let mut shown = 0;
    for k in 0..240 {
        let r = if k < 4 { [0.25, 0.5, 0.2, 0.4][k] } else { rng.r(0.1, 0.9) }; let v = if k < 4 { core::f64::consts::FRAC_PI_2 } else { rng.r(0.05, 6.2) };
        let (rho, z) = if k < 4 { (1., r) } else { (1. + r * v.cos(), r * v.sin()) };
        if k < 4 { // the top circle is a tangency of a plane, not of a rod: transverse at a right angle.
        }
        let t = tor(Point3::origin(), Vec3::unit_z(), 1., r);
        let (what, s) = match k % 4 {
            0 | 1 => ("rod", rod(Point3::origin(), Vec3::unit_z(), rho)),
            2 => ("ball", { let h = rng.r(-1., 1.); ball(Point3::new(0., 0., h), rho.hypot(z - h)) }),
            _ => ("cone", { let a = rng.r(0.2, 1.3); cone(Point3::new(0., 0., z - rho / a.tan()), Vec3::unit_z(), a) }),
        };
        let cv = arc(rho, z, 1.2, 8);
        let cv = if k % 8 < 4 { cv } else { cv.refine_knots(&(3..24).map(|i| 0.3 * 0.5f64.powi(i)).rev().collect::<Vec<_>>()).unwrap() };
        let on = off(&cv, &t, &s) < 0.3 * eps();
        for (o, (a, b)) in [("ring first", (&t, &s)), ("ring second", (&s, &t))] {
            mode(2); let (m, md) = (analytic_rung3(&cv, cv.domain(), a, b, band()).is_ok(), door(&cv, a, b).is_ok());
            mode(0); let h = analytic_rung3(&cv, cv.domain(), a, b, band()); let hd = door(&cv, a, b).is_ok();
            let e = tally.entry(format!("{what} {o} {}", if k % 8 < 4 { "coarse" } else { "fine at its start" })).or_default();
            e[0] += 1; e[1] += m as u32; e[2] += h.is_ok() as u32; e[3] += md as u32; e[4] += hd as u32;
            if m && h.is_err() && shown < 5 { shown += 1; println!("P11 LOST {what} {o} R 1 r {r:.17} rho {rho:.17} z {z:.17} on {on}: {}", h.unwrap_err()); }
        }
    }
    println!("P11 eps {:e}: [edges, rung3 main, rung3 here, door main, door here] {tally:?}", eps());
}

/// 4d. The overrun through the edge's own door, and the cone pair's.
#[test]
fn p12_overrun_at_the_edges_door() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let pl = Pl::flat();
    let t = tor(pl.c, pl.n, 0.9, 0.1);
    let c = rod(pl.at(0., 0.1, 0.), pl.u, 0.1);
    let ring = |th: f64| { let w = 0.1 * th.sin(); let rho = 0.9 + w; let y = 0.1 - w; pl.at(((rho - y) * (rho + y)).sqrt(), y, 0.1 * th.cos()) };
    let k = cone(Point3::origin(), Vec3::unit_z(), core::f64::consts::FRAC_PI_4);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let g = rod(Point3::new(0., 0., 1.), Vec3::unit_x(), h);
    let quad = |x: f64| { let z = 0.5 + x * h; Point3::new(x, (z * z - x * x).sqrt(), z) };
    for a in [0.0, 0.01, 0.03, 0.06, 0.1, 0.2] {
        let u = |len: f64, t: f64| len * t * (t - a) / (1. - a);
        let c1 = fitted(|s| ring(u(1.5, s)), 192, &grades());
        let c2 = fitted(|s| quad(u(0.5, s)), 192, &grades());
        let c3 = fitted(|s| ring(0.3 + u(1., s)), 192, &grades());
        let far = |cv: &NurbsCurve3<f64>| (0..=4000).map(|i| cv.eval(a * i as f64 / 4000.).distance(cv.eval(0.))).fold(0., f64::max) / eps();
        if a == 0.0 || a == 0.06 { for (w, r) in [("torus", door(&c1, &t, &c)), ("cone", door(&c2, &k, &g)), ("no node", door(&c3, &t, &c))] { if let Err(e) = r { println!("P12 {w}: {e} / {}", format!("{e:?}").chars().take(300).collect::<String>()); } } }
        println!("P12 eps {:e}: torus pair overrun {:.0} eps door ok={}; cone pair {:.0} eps door ok={}; torus pair, no node, {:.0} eps door ok={}", eps(), far(&c1), door(&c1, &t, &c).is_ok(), far(&c2), door(&c2, &k, &g).is_ok(), far(&c3), door(&c3, &t, &c).is_ok());
    }
}

/// Degree-5 Bezier pieces of `at` over the breaks `s`, the parameter its length in `s`:
/// a reversal between two pieces keeps the speed off zero.
fn pieces(at: &dyn Fn(f64) -> Point3<f64>, s: &[f64]) -> NurbsCurve3<f64> {
    use geom_core::spline::KnotVector;
    let total: f64 = s.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
    let (mut ctl, mut k, mut run) = (vec![at(s[0])], vec![0.0; 6], 0.0);
    let us: Vec<f64> = (0..6).map(|i| i as f64 / 5.).collect();
    for (i, w) in s.windows(2).enumerate() {
        let pts: Vec<_> = us.iter().map(|u| at(w[0] + (w[1] - w[0]) * u)).collect();
        let b = NurbsCurve3::interpolate_with_params(&pts, 5, &us).unwrap();
        ctl.extend(b.control().iter().skip(1).copied());
        run += (w[1] - w[0]).abs();
        if i + 2 < s.len() { k.extend([run / total; 5]); }
    }
    k.extend([1.0; 6]);
    let n = ctl.len();
    NurbsCurve3::new(KnotVector::clamped(k, 5).unwrap(), ctl, vec![1.0; n]).unwrap()
}

/// 4e. The overrun with a corner at its turn, through both doors.
#[test]
fn p13_overrun_with_a_corner() {
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let pl = Pl::flat();
    let t = tor(pl.c, pl.n, 0.9, 0.1);
    let c = rod(pl.at(0., 0.1, 0.), pl.u, 0.1);
    let ring = |s: f64| { let th = s / 0.1; let w = 0.1 * th.sin(); let rho = 0.9 + w; let y = 0.1 - w; pl.at(((rho - y) * (rho + y)).sqrt(), y, 0.1 * th.cos()) };
    let k = cone(Point3::origin(), Vec3::unit_z(), core::f64::consts::FRAC_PI_4);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let g = rod(Point3::new(0., 0., 1.), Vec3::unit_x(), h);
    let quad = |x: f64| { let z = 0.5 + x * h; Point3::new(x, (z * z - x * x).sqrt(), z) };
    for over in [0., 1.5, 20., 100., 1000., 10000., 100000.] {
        let d = over * eps(); if d > 0.02 { continue; }
        let mut s = vec![0.0]; if d > 0. { s.extend([-d, 0.]); }
        s.extend((0..34).rev().map(|i| 0.12 * 0.7f64.powi(i)));
        let mut line = String::new();
        for (what, cv, a, b) in [("torus pair", pieces(&ring, &s), &t, &c), ("cone pair", pieces(&quad, &s), &k, &g),
            ("torus pair, no node", pieces(&|x| ring(0.02 + x), &s), &t, &c)] {
            let r = analytic_rung3(&cv, cv.domain(), a, b, band()); mode(2); let m = analytic_rung3(&cv, cv.domain(), a, b, band()).is_ok(); let md = door(&cv, a, b).is_ok(); mode(0);
            let e = door(&cv, a, b);
            line += &format!("| {what}: rung3 {} (main {m}) door {} (main {md}) {} off {:.0e} ", r.is_ok(), e.is_ok(), e.err().map(|e| format!("{e:?}").chars().take(90).collect::<String>()).unwrap_or_default(), off(&cv, a, b));
        }
        println!("P13 eps {:e} overrun {over} eps {line}", eps());
    }
}
