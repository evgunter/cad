//! Review probes of the spheroid kind (not for merge).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use geom::Surface;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Interval, Margin, Point3, Real, Sym, Tol, Vec3};

const PI2: f64 = core::f64::consts::FRAC_PI_2;
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}
fn frame(r: &mut Rng, far: f64) -> geom::Frame<f64> {
    let v = |r: &mut Rng| Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.));
    let a = v(r).normalize();
    let mut u = v(r);
    u = (u - a * u.dot(a)).normalize();
    u = (u - a * u.dot(a)).normalize();
    geom::Frame::new(Point3::new(r.r(-far, far), r.r(-far, far), r.r(-far, far)), a, u)
}
fn sph(f: geom::Frame<f64>, a: f64, c: f64) -> Surface<f64> {
    Surface::Spheroid { frame: f, radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()) }
}
/// true signed distance of (rho, h) from the ellipse: my own (Eberly's bisection).
fn dist(a: f64, c: f64, rho: f64, h: f64) -> f64 {
    let (e0, e1, y0, y1) = if a >= c { (a, c, rho.abs(), h.abs()) } else { (c, a, h.abs(), rho.abs()) };
    let d = if y1 > 0.0 {
        if y0 > 0.0 {
            let (z0, z1) = (y0 / e0, y1 / e1);
            let r0 = (e0 / e1).powi(2);
            let g = z0 * z0 + z1 * z1 - 1.0;
            if g == 0.0 { 0.0 } else {
                let n0 = r0 * z0;
                let (mut s0, mut s1) = (z1 - 1.0, if g < 0.0 { 0.0 } else { n0.hypot(z1) - 1.0 });
                let mut s = 0.0;
                for _ in 0..1100 {
                    s = 0.5 * (s0 + s1);
                    if s == s0 || s == s1 { break; }
                    let (q0, q1) = (n0 / (s + r0), z1 / (s + 1.0));
                    let gg = q0 * q0 + q1 * q1 - 1.0;
                    if gg > 0.0 { s0 = s } else if gg < 0.0 { s1 = s } else { break; }
                }
                let (x0, x1) = (r0 * y0 / (s + r0), y1 / (s + 1.0));
                (x0 - y0).hypot(x1 - y1)
            }
        } else { (y1 - e1).abs() }
    } else {
        let (n0, d0) = (e0 * y0, e0 * e0 - e1 * e1);
        if n0 < d0 {
            let q = n0 / d0;
            (e0 * q - y0).hypot(e1 * (1.0 - q * q).sqrt())
        } else { (y0 - e0).abs() }
    };
    if (rho / a).powi(2) + (h / c).powi(2) < 1.0 { -d } else { d }
}
const RADII: [(f64, f64); 16] = [
    (1., 1.), (10., 1.), (1., 10.), (1000., 1.), (1., 1000.), (1e-6, 1e-6), (1e6, 1e6), (1e6, 1e3),
    (1e3, 1e6), (1e-6, 1e-3), (1e-3, 1e-6), (1e-3, 1.), (1., 1e-3), (1.3, 1.3000001), (0.3, 0.7), (100., 1.),
];

#[test]
fn v1_chart_inverse_normal_jet_f64() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(0x1234567);
    for (a, c) in RADII {
        let big = f64::max(a, c);
        let (mut inv, mut res, mut nrm, mut jet, mut seam, mut pole): (f64, f64, f64, f64, f64, f64) = Default::default();
        for k in 0..4000 {
            let f = frame(&mut r, big);
            let s = sph(f, a, c);
            let u = match k % 4 { 0 => core::f64::consts::PI * (1.0 - 1e-15 * r.f()), 1 => -core::f64::consts::PI * (1.0 - 1e-12 * r.f()), _ => r.r(-3.14, 3.14) };
            let v = match k % 5 { 0 => PI2 - 10f64.powf(r.r(-12., -1.)), 1 => -PI2 + 10f64.powf(r.r(-12., -1.)), 2 => 0.0, _ => r.r(-PI2, PI2) };
            let p = s.eval(u, v);
            let ch = s.chart_point(p, band).unwrap();
            let e = s.eval(ch.uv.x, ch.uv.y).distance(p) / big;
            inv = inv.max(e);
            assert!(ch.uv.y.abs() <= PI2 + 1e-15);
            res = res.max(crate::implicit_residual(&s, p).abs() / big);
            let n = s.normal(u, v);
            if v.abs() < PI2 - 1e-6 {
                nrm = nrm.max((crate::implicit_gradient(&s, p) - n).norm());
            }
            assert!(n.dot(p - f.origin()) > 0.0, "outward");
            let sd: Surface<Dual<f64>> = s.fixture_at(geom_core::lift::Embed);
            let j = s.jet(u, v);
            let du = sd.eval(Dual::variable(u), Dual::constant(v));
            let dv = sd.eval(Dual::constant(u), Dual::variable(v));
            let gap = |q: geom_core::Point3<Dual<f64>>, w: Vec3<f64>| Vec3::new(q.x.deriv - w.x, q.y.deriv - w.y, q.z.deriv - w.z).norm() / big;
            jet = jet.max(gap(du, j.du)).max(gap(dv, j.dv));
            let j2 = sd.jet(Dual::constant(u), Dual::variable(v));
            let g2 = |q: Vec3<Dual<f64>>, w: Vec3<f64>| Vec3::new(q.x.deriv - w.x, q.y.deriv - w.y, q.z.deriv - w.z).norm() / big;
            jet = jet.max(g2(j2.dv, j.dvv)).max(g2(j2.du, j.duv));
            let j3 = sd.jet(Dual::variable(u), Dual::constant(v));
            jet = jet.max(g2(j3.du, j.duu)).max(g2(j3.dv, j.duv));
            let pp = s.chart_point(s.eval(u, if k % 2 == 0 { PI2 } else { -PI2 }), band).unwrap();
            assert!(pp.singular);
            pole = pole.max((pp.uv.y.abs() - PI2).abs());
            seam = seam.max(s.eval(u, v).distance(s.eval(u + core::f64::consts::TAU, v)) / big);
        }
        println!("C4 a={a:e} c={c:e} inverse={inv:.1e} residual={res:.1e} normal-grad={nrm:.1e} jet={jet:.1e} seam={seam:.1e} pole={pole:.1e}");
        assert!(inv < 4e-16 * (a / c + c / a) + 4e-15 && jet < 1e-13 && nrm < 1e-5, "({a},{c})");
    }
}

fn lanes<T: geom_core::Bounds + Decide>(plain: bool) {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(99);
    for (a, c) in RADII {
        let mut worst: f64 = 0.0;
        for k in 0..60 {
            let f = frame(&mut r, 1.0);
            let s: Surface<T> = if plain {
                Surface::Spheroid { frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), radii: geom::SpheroidRadii::new(T::from_f64(a), T::from_f64(c), band).unwrap() }
            } else { sph(f, a, c).fixture_at(geom_core::lift::Embed) };
            let (u, v) = (r.r(-3.1, 3.1), [r.r(-1.5, 1.5), 0.0, 1.57, -1.57][k % 4]);
            let p = s.eval(T::from_f64(u), T::from_f64(v));
            let ch = s.chart_point(p, band).unwrap();
            let q = s.eval(ch.uv.x, ch.uv.y);
            for x in [(q - p).norm(), crate::implicit_residual(&s, p)] {
                let e = x.ends().unwrap_or_else(|| panic!("{} ({a},{c}) at {u},{v}: no ends", T::NAME));
                worst = worst.max(e.lo().max(-e.hi()).max(0.0));
                worst = worst.max((e.hi() - e.lo()) / (1.0 + f64::max(a, c)));
            }
        }
        println!("C4 {} a={a:e} c={c:e} worst miss or relative width {worst:.1e}", T::NAME);
    }
}
#[test]
fn v1_lanes() {
    lanes::<f64>(false);
    lanes::<Interval>(false);
    lanes::<Dual<f64>>(false);
    lanes::<Dual<Interval>>(true);
    lanes::<Sym<f64>>(true);
    lanes::<Sym<Interval>>(true);
}

#[test]
fn v1_residual_against_true_distance() {
    let mut r = Rng(5);
    let f = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, c) in RADII {
        let s = sph(f, a, c);
        let kappa = f64::max(a, c) / f64::min(a, c).powi(2);
        let hi = a / c + c / a;
        let (mut near, mut lo_out, mut hi_out, mut in_min): (f64, f64, f64, f64) = (0.0, f64::INFINITY, 0.0, f64::INFINITY);
        for _ in 0..60000 {
            let t = r.r(0.0, 0.01) * 10f64.powf(r.r(0., 6.));
            let (rho, h) = (a * t * r.f(), c * t * r.r(-1., 1.));
            let d = dist(a, c, rho, h);
            let big = f64::max(a, c);
            if d.abs() < 1e-9 * big { continue; }
            let x = crate::implicit_residual(&s, Point3::new(rho, 0.0, h));
            assert!(x.signum() == d.signum() || x.abs() < 1e-14 * big, "sign ({a},{c}) at {rho},{h}: {x} {d}");
            if d > 0.0 { lo_out = lo_out.min(x / d * hi); hi_out = hi_out.max(x / d); } else { in_min = in_min.min(x / d); }
        }
        for _ in 0..20000 {
            let psi = if r.f() < 0.5 { r.r(-PI2, PI2) } else { PI2 - 10f64.powf(r.r(-7., 0.)) };
            let v = (c * psi.sin()).atan2(a * psi.cos());
            let (p, n) = (s.eval(0.0, v), s.normal(0.0, v));
            let d = 10f64.powf(r.r(-5., -0.5)) / kappa * if r.f() < 0.5 { 1. } else { -1. };
            if d.abs() < 1e-9 * f64::max(a, c) { continue; }
            let q = p + n * d;
            let x = crate::implicit_residual(&s, q);
            near = near.max(((x / d - 1.0).abs() - 1e-6) / (kappa * d.abs()));
        }
        println!("C5 a={a:e} c={c:e}: near |r/d-1|/(kd) max {near:.3} (claim <=1); outside r*(a/c+c/a)/d min {lo_out:.3} (>1), r/d max {hi_out:.6} (<=1); inside r/d min {in_min:.6} (>=1)");
        assert!(near <= 1.0 && lo_out > 1.0 - 1e-6 && hi_out < 1.0 + 1e-6 && in_min > 1.0 - 1e-6);
        for p in [Point3::origin(), Point3::new(0., 0., c * 1e-9), Point3::new(0., 0., c * 2.), Point3::new(a * 1e-9, 0., 0.), Point3::new(0., 0., -c * 0.5)] {
            println!("   at {p:?}: {:e}", crate::implicit_residual(&s, p));
        }
    }
}

/// The band's reading where the spheroid's curvature radius is not far above eps.
#[test]
fn v1_band_reads_off_points_as_on() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let f = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let e = tol.eps();
    for (a, c) in [(1.0, 1e-3), (1e-3, 1.0), (1.0, 1e-4), (1.0, 3e-5), (1.0, 1e-5), (1.0, 1e-6), (0.1, 1e-5), (0.1, 1e-3), (0.01, 1e-4), (1.0, 0.01), (1.0, 20.0 * e), (1e3, 1.0)] {
        if c <= 10.0 * e || a <= 10.0 * e { continue; }
        let s = sph(f, a, c);
        let mut worst_zero: f64 = 0.0;
        let mut worst_zero_in: f64 = 0.0;
        for i in 0..2000 {
            let g = 10f64.powf(-6.0 * f64::from(i) / 2000.0) * PI2;
            let psi = if (a > c) == (i % 2 == 0) { g } else { PI2 - g };
            let v = (c * psi.sin()).atan2(a * psi.cos());
            let (p, n) = (s.eval(0.3, v), s.normal(0.3, v));
            for k in 0..200 {
                let d = e * 10f64.powf(9.0 * f64::from(k) / 200.0);
                if implicit_zero(&s, p + n * d, band) { worst_zero = worst_zero.max(d / e); }
                if d < f64::min(a, c).powi(2) / f64::max(a, c) && implicit_zero(&s, p - n * d, band) { worst_zero_in = worst_zero_in.max(d / e); }
            }
        }
        println!("C5b eps={e:e} a={a:e} c={c:e} kappa*eps={:.1e}: farthest outside point read ZERO stands {worst_zero:.3e} eps off, inside {worst_zero_in:.3e} eps", f64::max(a, c) / f64::min(a, c).powi(2) * e);
    }
}
fn implicit_zero(s: &Surface<f64>, p: Point3<f64>, band: Band) -> bool {
    matches!(geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, Margin::of(crate::implicit_residual(s, p)), band), Ok(geom_core::Sign::Zero))
}

#[test]
fn v1_metric_bounds() {
    let mut r = Rng(77);
    let iv = Interval::from_bounds;
    for (a, c) in RADII {
        let f = frame(&mut r, 1.0);
        let s = sph(f, a, c);
        let si: Surface<Interval> = s.fixture_at(geom_core::lift::Embed);
        let (su, sv) = match crate::chart_stretch_sup(&s) { Ok((u, v)) => (u.get(), v.get()), Err(_) => panic!() };
        let (iu, ivv) = match crate::chart_stretch_sup(&si) { Ok((u, v)) => (u.get(), v.get()), Err(_) => panic!() };
        let carrier = geom::Curve3::Circle(geom::Circle::new(f, geom_core::Size::fixture(a)));
        let lat = super::Placement::over((0.0, 1.0), &carrier, &s).levers.latitude;
        assert!(lat == sv);
        for _ in 0..400 {
            let (mut lo, mut hi) = (r.r(-PI2, PI2), r.r(-PI2, PI2));
            if lo > hi { core::mem::swap(&mut lo, &mut hi) }
            if r.f() < 0.3 { hi = PI2 }
            if r.f() < 0.3 { lo = -PI2 }
            let inf = super::azimuth_lever_inf(&s, lo, hi).get();
            let infi = super::azimuth_lever_inf(&si, iv(lo, lo), iv(hi, hi)).get();
            for i in 0..=50 {
                let v = lo + (hi - lo) * f64::from(i) / 50.0;
                let (du, dv) = (s.deriv_u(0.4, v).norm(), s.deriv_v(0.4, v).norm());
                assert!(du <= su * (1. + 1e-14) && dv <= sv * (1. + 1e-14) && inf <= du + 1e-15 * a.max(c), "({a},{c}) {v} {inf} {du}");
                assert!(du <= iu.hi() * (1. + 1e-14) && dv <= ivv.hi() * (1. + 1e-14) && infi.lo() <= du + 1e-15 * a.max(c));
            }
        }
        // wide Interval radii
        let wide = Surface::Spheroid { frame: si.frame().unwrap(), radii: geom::SpheroidRadii::new(iv(a, a * 1.5), iv(c, c * 1.2), Band::linear(Tol::witness()).unwrap()).unwrap() };
        let (wu, wv) = match crate::chart_stretch_sup(&wide) { Ok((u, v)) => (u.get(), v.get()), Err(_) => panic!() };
        assert!(wu.hi() >= a * 1.5 && wv.hi() >= f64::max(a * 1.5, c * 1.2));
        // the frame's defect: against a frame squared in double-double by the sampled chart
        let mut worst: f64 = 0.0;
        let mut ctl: f64 = 0.0;
        for q in 0..100 {
            let fr = frame(&mut r, 0.0);
            // the control: a sphere of the greater radius, by the same measure
            let control = q % 2 == 0;
            let s = if control { Surface::Sphere { frame: fr, radius: geom::Radius::fixture(a.max(c), Tol::witness()) } } else { sph(fr, a, c) };
            let (a, c) = if control { (a.max(c), a.max(c)) } else { (a, c) };
            let bound = super::frame_defect(&s, 0.0);
            let twin = super::orthonormal_chart(&s);
            for i in 0..40 {
                let (u, v) = (f64::from(i) * 0.7, -PI2 + PI2 * f64::from(i) / 20.0);
                // difference of the two charts by their frames, not by rounding eval
                let (t, w) = (twin.frame().unwrap(), fr);
                let d = (w.u_ref() - t.u_ref()) * (u.cos() * a * v.cos()) + (w.v_ref() - t.v_ref()) * (u.sin() * a * v.cos()) + (w.axis() - t.axis()) * (c * v.sin());
                if control { ctl = ctl.max(d.norm() / bound); } else { worst = worst.max(d.norm() / bound); }
            }
        }
        println!("C3 a={a:e} c={c:e}: bounds hold; frame defect/bound worst {worst:.3}, the sphere's {ctl:.3}");
        // The two charts' measured gap carries its own rounding; the axis's
        // share is held without it: |‖axis‖ − 1|, error-free to second order.
        for _ in 0..4000 {
            let fr = frame(&mut r, 0.0);
            let w = fr.axis();
            let (mut hi, mut lo) = (-1.0_f64, 0.0_f64);
            for x in [w.x, w.y, w.z] {
                let sq = x * x;
                let e = x.mul_add(x, -sq);
                let t = hi + sq;
                let z = t - hi;
                lo += (hi - (t - z)) + (sq - z) + e;
                hi = t;
            }
            let miss = 0.5 * (hi + lo).abs();
            let bound = super::frame_defect(&sph(fr, a, c), 0.0);
            assert!(c * miss <= bound, "({a},{c}): the axis alone misses {} past {bound}", c * miss);
        }
    }
}

/// Claim 6: how far the inverse's place stands from a point off the surface, over the factor.
#[test]
fn v1_inverse_off_the_surface() {
    let band = Band::linear(Tol::witness()).unwrap();
    let f = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, c) in RADII {
        let s = sph(f, a, c);
        let factor = 0.5 * (a / c + c / a);
        let kappa = f64::max(a, c) / f64::min(a, c).powi(2);
        let mut worst: f64 = 0.0;
        for i in 0..=4000 {
            let t = PI2 * f64::from(i) / 4000.0;
            for v in [t, (c * t.sin()).atan2(a * t.cos()), (a * t.sin()).atan2(c * t.cos())] {
                let d = 1e-4 / kappa;
                if d < 1e-10 * a.max(c) { continue; }
                for d in [d, -d] {
                    let p = s.eval(0.7, v) + s.normal(0.7, v) * d;
                    let at = s.chart_point(p, band).unwrap();
                    worst = worst.max(s.eval(at.uv.x, at.uv.y).distance(p) / d.abs());
                    if v < 1.57 { assert!((at.uv.x - 0.7).abs() < 1e-6); }
                }
            }
        }
        println!("C6 a={a:e} c={c:e}: place off by at most {worst:.4} d, factor {factor:.4}");
        assert!(worst <= factor * (1.0 + 1e-3) + 1e-6);
    }
}

/// Claim 8: across equal radii, against the sphere.
#[test]
fn v1_across_equal_radii() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(31);
    for a in [1e-3, 1.0, 1e3] {
        for d in [0.0, 1e-16, 1e-13, 1e-10, 1e-9, 5e-9, 1e-7, 1e-5] {
            for d in [a * d, -a * d] {
                let f = frame(&mut r, a);
                let (s, o) = (sph(f, a, a + d), Surface::Sphere { frame: f, radius: geom::Radius::fixture(a, Tol::witness()) });
                let tol = 3.0 * d.abs() + 4e-15 * a;
                for _ in 0..500 {
                    let (u, v) = (r.r(-3.1, 3.1), r.r(-PI2, PI2));
                    let p = o.eval(u, v) + o.normal(u, v) * a * r.r(-0.4, 0.8);
                    let q = (p - o.frame().unwrap().origin()).norm();
                    assert!((crate::implicit_residual(&s, p) - crate::implicit_residual(&o, p) * a / q).abs() <= 3.0 * tol, "{a} {d}");
                    assert!((crate::implicit_gradient(&s, p).normalize() - crate::implicit_gradient(&o, p).normalize()).norm() <= 4.0 * tol / a);
                    assert!(s.eval(u, v).distance(o.eval(u, v)) <= tol);
                    let (x, y) = (s.chart_point(p, band).unwrap(), o.chart_point(p, band).unwrap());
                    assert!((x.uv.y - y.uv.y).abs() <= 2.0 * tol / a, "{a} {d}");
                }
            }
        }
    }
}
