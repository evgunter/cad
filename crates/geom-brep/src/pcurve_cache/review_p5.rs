//! Review probe: a spheroid's metric facts, chart, residual and inverse
//! against a truth computed here, from the ellipse alone.
use super::{chart_stretch_sup, frame_defect, azimuth_lever, azimuth_lever_inf, Placement};
use geom::{Curve3, Surface, SpheroidRadii};
use geom_core::{Interval, Point3, Tol, Vec3, Bounds as _, Real as _};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::new(0.2, -0.1, 0.3), Vec3::new(0.3, 0.4, 0.7), Vec3::new(0.4, -0.3, 0.0))
}
fn sph(a: f64, c: f64) -> Surface<f64> {
    Surface::Spheroid { frame: frame(), radii: SpheroidRadii::fixture(a, c, Tol::witness()) }
}
fn plain(a: f64, c: f64) -> Surface<f64> {
    Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}
const RADII: [(f64, f64); 8] = [(10.0, 1.0), (1.0, 10.0), (1000.0, 1.0), (1.0, 1000.0), (0.1, 1.0), (1.0, 0.001), (0.001, 1.0), (1.5, 1.5)];

/// Distance of the half-plane point `(rho, h)` to the ellipse, by a dense
/// scan and golden-section refinement of the parameter: no spheroid code.
fn dist(a: f64, c: f64, rho: f64, h: f64) -> f64 {
    let f = |t: f64| ((a * t.cos() - rho).powi(2) + (c * t.sin() - h).powi(2)).sqrt();
    let n = 20000;
    let mut best = (f64::MAX, 0.0);
    for k in 0..=n {
        // stations clustered toward both ends, where a stretched ellipse bends
        let x = k as f64 / n as f64;
        let t = FRAC_PI_2 * (3.0 * x * x - 2.0 * x * x * x) * if h < 0.0 { -1.0 } else { 1.0 };
        let d = f(t);
        if d < best.0 { best = (d, t); }
    }
    let w = 4e-4;
    let (mut lo, mut hi) = (best.1 - w, best.1 + w);
    for _ in 0..200 {
        let (m1, m2) = (lo + (hi - lo) * 0.381966, lo + (hi - lo) * 0.618034);
        if f(m1) < f(m2) { hi = m2 } else { lo = m1 }
    }
    f(0.5 * (lo + hi)).min(best.0)
}

#[test]
fn metric_bounds() {
    for (a, c) in RADII {
        let s = sph(a, c);
        let (su, sv) = chart_stretch_sup(&s).unwrap();
        let (mut mu, mut mv, mut lv) = (0.0f64, 0.0f64, f64::MAX);
        for k in 0..=20000 {
            let v = -FRAC_PI_2 + PI * k as f64 / 20000.0;
            let j = s.jet(0.9, v);
            mu = mu.max(j.du.norm());
            mv = mv.max(j.dv.norm());
            lv = lv.min(j.dv.norm());
        }
        println!("@@ ({a},{c}) sup {su:?} {sv:?} true max {mu} {mv} true min dv {lv}");
        // inf lever on windows, plain and Interval, some touching the poles
        let si = Surface::<Interval>::Spheroid {
            frame: geom::Frame::new(Point3::new(Interval::from_f64(0.2), Interval::from_f64(-0.1), Interval::from_f64(0.3)),
                Vec3::new(Interval::from_f64(0.3), Interval::from_f64(0.4), Interval::from_f64(0.7)),
                Vec3::new(Interval::from_f64(0.4), Interval::from_f64(-0.3), Interval::from_f64(0.0))),
            radii: SpheroidRadii::fixture_at(a, c, Tol::witness()),
        };
        let mut worst: f64 = f64::MIN;
        for i in 0..40 { for j in i..=40 {
            let v = |k: usize| -FRAC_PI_2 + PI * k as f64 / 40.0;
            let (lo, hi) = (v(i), v(j));
            let inf = format!("{:?}", azimuth_lever_inf(&s, lo, hi));
            let inf: f64 = inf.trim_start_matches("InfSpeed(").trim_end_matches(')').parse().unwrap();
            let mut true_min = f64::MAX;
            for k in 0..=200 {
                let v = lo + (hi - lo) * k as f64 / 200.0;
                true_min = true_min.min(s.jet(0.9, v).du.norm());
            }
            worst = worst.max((inf - true_min) / a);
            assert!(inf <= true_min + 1e-12 * a, "({a},{c}) [{lo},{hi}] {inf} {true_min}");
            let ii = azimuth_lever_inf(&si, Interval::from_f64(lo), Interval::from_f64(hi));
            let text = format!("{ii:?}");
            if i == 0 && j == 3 { println!("@@   inf at Interval {text}"); }
        }}
        println!("@@   worst inf overshoot/a {worst}");
        let sup = azimuth_lever(&s, 0.0);
        assert!(sup >= mu * (1.0 - 1e-12) && (sup / mu - 1.0).abs() < 1e-9);
        // frame defect
        for u_ref in [Vec3::new(0.4, -0.3, 0.0), Vec3::new(0.7, 0.0, -0.3)] {
            let f = geom::Frame::new(Point3::new(0.2, -0.1, 0.3), Vec3::new(0.3, 0.4, 0.7), u_ref);
            let s = Surface::Spheroid { frame: f, radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
            let claim = frame_defect(&s, 0.0);
            // the truth in double-double of the polar rotation is below what f64 shows: bound by the
            // measured axis/seam rounding instead
            let (dw, du) = f.rounding();
            let mut need = 0.0f64;
            for k in 0..=2000 {
                let v = -FRAC_PI_2 + PI * k as f64 / 2000.0;
                need = need.max(dw * c * v.sin().abs() + du * a * v.cos());
            }
            println!("@@   frame_defect {claim:e} axis {dw:e} seam {du:e} l1-need {need:e} ratio {}", claim / need);
        }
        // placement's latitude lever against dv on spans touching a pole
        let carrier = Curve3::Circle(geom::Circle::new(f_circle(&s, a), geom_core::Size::fixture(a)));
        let _ = Placement::over((0.0, 1.0), &carrier, &s);
    }
}
fn f_circle(s: &Surface<f64>, _a: f64) -> geom::Frame<f64> {
    match s { Surface::Spheroid { frame, .. } => *frame, _ => unreachable!() }
}

#[test]
fn residual_against_true_distance() {
    use crate::implicit::{implicit_residual, implicit_gradient};
    for (a, c) in RADII {
        let s = plain(a, c);
        let kappa = a.max(c) / a.min(c).powi(2);
        let q = a / c + c / a;
        let (mut lo_out, mut hi_out, mut lo_in, mut hi_in) = (f64::MAX, 0.0f64, f64::MAX, 0.0f64);
        let mut near_bad = 0;
        let mut near_worst = 0.0f64;
        for i in 0..60 {
            let v = -FRAC_PI_2 + PI * i as f64 / 59.0;
            let (p0, n0) = (s.eval(0.3, v), s.normal(0.3, v));
            // near: +- x of radius of curvature
            for x in [1e-4, 1e-2, 0.1, 0.5, 0.9] {
                for sg in [1.0, -1.0] {
                    let d = sg * x / kappa;
                    let p = p0 + n0 * d;
                    let r = implicit_residual(&s, p);
                    let off = (r / d - 1.0).abs();
                    near_worst = near_worst.max(off / x);
                    if off > x + 1e-7 { near_bad += 1; }
                }
            }
        }
        // a polar grid of the half plane, on and off the axis
        let big = a.max(c);
        for i in 0..=40 { for j in 0..=60 {
            let (rho, h) = if j < 30 {
                // rays scaled in the pulled-back sphere, inside to far outside
                let th = FRAC_PI_2 * i as f64 / 40.0; let m = 10f64.powf((j as f64 - 18.0) / 4.0);
                (a * m * th.cos(), c * m * th.sin())
            } else {
                let th = FRAC_PI_2 * i as f64 / 40.0; let m = big * 10f64.powf((j as f64 - 50.0) / 5.0);
                (m * th.cos(), -m * th.sin())
            };
            let p = Point3::new(rho * 0.6, rho * 0.8, h);
            let r = implicit_residual(&s, p);
            let d = dist(a, c, rho, h);
            let outside = (rho / a).powi(2) + (h / c).powi(2) > 1.0;
            if d < 1e-7 * a.min(c) { continue; }
            assert_eq!(r > 0.0, outside, "({a},{c}) ({rho},{h}) sign {r}");
            let k = r.abs() / d;
            if outside { lo_out = lo_out.min(k * q); hi_out = hi_out.max(k); }
            else { lo_in = lo_in.min(k); hi_in = hi_in.max(k); }
        }}
        println!("@@ res ({a},{c}): outside ratio*q min {lo_out} (needs >=1), ratio max {hi_out} (needs <=1); inside min {lo_in} (needs >=1) max {hi_in:e}; near: worst |r/d-1|/(kd) {near_worst} bad {near_bad}");
        for p in [Point3::origin(), Point3::new(1e-300, 0.0, 0.0), Point3::new(1e-12 * a, 0.0, 0.0), Point3::new(0.0, 0.0, 1e-9 * c)] {
            println!("@@   centre-ish {p:?}: r {} g {:?}", implicit_residual(&s, p), implicit_gradient(&s, p));
        }
    }
}

#[test]
fn chart_inverse_and_scales() {
    use crate::implicit::implicit_residual;
    let mut n = 0;
    for m in [1e-6, 1e-3, 1.0, 1e3, 1e6] {
        for q in [1.0, 10.0, 1000.0, 0.1, 0.001] {
            let (a, c) = (m, m * q);
            if a.min(c) < 1e-6 || a.max(c) > 1.1e6 { continue; }
            let s = plain(a, c);
            for i in 0..=80 {
                let v = -FRAC_PI_2 + PI * i as f64 / 80.0;
                for u in [0.0, 1e-9, PI, -PI, 2.0, -3.0, TAU - 1e-9] {
                    n += 1;
                    let p = s.eval(u, v);
                    let r = implicit_residual(&s, p);
                    assert!(r.abs() <= 8.0 * f64::EPSILON * a.max(c) * (a/c).max(c/a).max(1.0), "({a},{c}) {u} {v} r {r}");
                    let g = crate::implicit::implicit_gradient(&s, p);
                    let j = s.jet(u, v);
                    let t = g.dot(j.dv) / j.dv.norm();
                    assert!(t.abs() < 1e-10, "tangent {t} ({a},{c}) {u} {v}");
                    assert!((g.norm() - 1.0).abs() < 1e-10);
                    let nn = s.normal(u, v);
                    if i != 0 && i != 80 { assert!((nn - g).norm() < 1e-9 , "normal ({a},{c}) {u} {v} {:?} {:?}", nn, g); }
                    else if !((nn - g).norm() < 1e-6) { println!("@@ pole normal ({a},{c}) u={u} v={v}: {nn:?} vs gradient {g:?}"); }
                }
            }
        }
    }
    println!("@@ chart points {n}");
}

#[test]
fn inverse_round_trip_and_off_surface_factor() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let mut worst_rt = 0.0f64;
    for m in [1e-3, 1.0, 1e3, 1e6] {
        for q in [1.0, 10.0, 1000.0, 0.1, 0.001] {
            let (a, c) = (m, m * q);
            if a.min(c) < 1e-5 { continue; }
            let s = plain(a, c);
            for i in 0..=60 { for u in [0.0, 1e-9, -1e-9, PI, -PI, 2.0, -3.0] {
                let v = -FRAC_PI_2 + PI * i as f64 / 60.0;
                let p = s.eval(u, v);
                let r = s.chart_point(p, band).unwrap();
                let back = s.eval(r.uv.x, r.uv.y).distance(p) / a.max(c);
                worst_rt = worst_rt.max(back);
            }}
        }
    }
    println!("@@ round trip worst relative {worst_rt:e}");
    assert!(worst_rt < 1e-13);
    for (a, c) in [(10.0, 1.0), (1.0, 10.0), (1000.0, 1.0), (1.0, 1000.0), (3.0, 1.0)] {
        let s = plain(a, c);
        let kappa = a.max(c) / a.min(c).powi(2);
        let mut worst = 0.0f64; let mut far = 0.0f64;
        for i in 0..=2000 { let x = i as f64 / 2000.0; let v = FRAC_PI_2 * (3.0*x*x - 2.0*x*x*x);
            for sg in [1.0, -1.0] {
                let d = sg * 1e-5 / kappa;
                let p = s.eval(0.7, v) + s.normal(0.7, v) * d;
                let uv = s.chart_point(p, band).unwrap().uv;
                worst = worst.max(s.eval(uv.x, uv.y).distance(p) / d.abs());
            }
            for d in [0.1, 1.0, 10.0, 1e4] {
                let p = s.eval(0.7, v) + s.normal(0.7, v) * d;
                let uv = s.chart_point(p, band).unwrap().uv;
                far = far.max(s.eval(uv.x, uv.y).distance(p) / d);
            }
        }
        println!("@@ off factor ({a},{c}): near {worst} far {far} claimed {}", (a / c + c / a) / 2.0);
    }
}

#[test]
fn centre_and_poison_consumers() {
    use crate::implicit::{implicit_residual, implicit_gradient, min_radius_of_curvature};
    use geom_core::Decide as _;
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let s = plain(1.0, 0.5);
    let r = implicit_residual(&s, Point3::origin());
    println!("@@ centre f64: {r} poison {} decided {:?}", geom_core::Real::is_poison(r), geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, geom_core::Margin::of(r), band));
    let si: Surface<Interval> = Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: SpheroidRadii::fixture_at(1.0, 0.5, tol),
    };
    let r = implicit_residual(&si, Point3::origin());
    println!("@@ centre Interval: {r:?} poison {} decided {:?}", geom_core::Real::is_poison(r), geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, geom_core::Margin::of(r), band));
    let p = s.eval(0.3, 0.4);
    println!("@@ bend {:?} arm {:?}", min_radius_of_curvature(&s, p), crate::curvature_arm::uniform_curvature_arm(&s));
    let n = crate::OutwardNormal::from_chart(s.normal(0.3, 0.4), crate::FaceSense::ALONG);
    println!("@@ wall bend {:?}", crate::bends_into_material(&s, p, n, geom_core::Lever::curvature_radius(0.5), band));
    // the edge certificate over the equator, at each door
    let c = Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), geom_core::Size::fixture(1.0)));
    let plane = Surface::Plane { frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
    println!("@@ limbs {:?}", crate::analytic_edge_limbs(&c, (0.0, 1.0), &s, &plane, band).map_err(|e| e.to_string()));
}
