//! Review probes, PR 11397: the lever, and the within-band reader between 1 and 3.46 km.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::f64::consts::{PI, TAU};
use geom::cover::{ParamWindow, Site};
use geom::{Curve3, Frame, Surface};
use geom_brep::curve_face::{Pose, PoseRefusal, pose};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn lg(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v.normalize();
            }
        }
    }
    fn sq(&mut self, a: Vec3<f64>) -> Vec3<f64> {
        a.cross(self.dir()).normalize()
    }
}
fn sz(x: f64) -> Size<f64> {
    Size::fixture(x)
}

#[test]
fn lever_is_never_short() {
    let tol = Tol::witness();
    let mut g = R(11397);
    let mut out: BTreeMap<&str, (f64, f64, usize, usize)> = BTreeMap::new();
    for i in 0..60000usize {
        let c = Point3::new(g.r(-1e3, 1e3), g.r(-1e3, 1e3), g.r(-1e3, 1e3));
        let a = g.dir();
        let u = g.sq(a);
        let r = g.lg(1e-2, 2e3);
        let mut w = {
            let t = g.r(-7., 7.);
            (t, t + g.lg(1e-3, TAU))
        };
        if g.u() < 0.2 {
            w = (w.1, w.0);
        }
        let (name, curve, w) = match i % 6 {
            0 => (
                "line",
                Curve3::line(c, UnitVec3::squared(a)),
                (g.r(-2e3, 2e3), g.r(-2e3, 2e3)),
            ),
            1 => ("circle", Curve3::circle(c, a, sz(r), u), w),
            2 => (
                "ellipse",
                Curve3::ellipse(c, a, sz(r), sz(r * g.r(1e-3, 1.)), u).unwrap(),
                w,
            ),
            3 => {
                let p = g.r(0., TAU);
                (
                    "ellipse held",
                    Curve3::ellipse_anchored_at(
                        c,
                        a,
                        u,
                        (sz(r), sz(r * g.r(1e-3, 1.))),
                        (p.cos(), p.sin()),
                    )
                    .unwrap(),
                    w,
                )
            }
            4 => {
                let big = g.lg(0.1, 900.);
                let small = big * g.r(0.05, 0.9);
                let off = (big - small) * g.r(0.02, 0.98);
                match Curve3::spiric(
                    c,
                    a,
                    u,
                    geom::RingTorus::fixture(big, small, tol),
                    off,
                    Band::linear(tol).unwrap(),
                ) {
                    Ok(s) => ("spiric", s, w),
                    Err(_) => continue,
                }
            }
            _ => {
                let n = 8;
                let deg = 3;
                let pts: Vec<_> = (0..n).map(|_| c + g.dir() * g.r(0., 800.)).collect();
                let ws: Vec<f64> = (0..n).map(|_| g.r(0.3, 3.)).collect();
                let mut k = vec![0.0; deg + 1];
                for j in 1..(n - deg) {
                    k.push(j as f64 / (n - deg) as f64);
                }
                k.extend(vec![1.0; deg + 1]);
                let Some(kv) = knots(k, deg) else { continue };
                let (p, q) = (g.u(), g.u());
                (
                    "spline",
                    Curve3::Nurbs(std::sync::Arc::new(
                        geom::NurbsCurve3::new(kv, pts, ws).unwrap(),
                    )),
                    (p.min(q), p.max(q)),
                )
            }
        };
        let e = out.entry(name).or_insert((f64::MAX, 0., 0, 0));
        let pivot = Point3::new(g.r(-1e3, 1e3), g.r(-1e3, 1e3), g.r(-1e3, 1e3));
        // sometimes the carrier's own centre, or close to the curve
        let pivot = match i % 5 {
            0 => c,
            1 => curve.eval(w.0) + a * g.lg(1e-6, 1.),
            _ => pivot,
        };
        let truth = (0..=600)
            .map(|k| (curve.eval(w.0 + (w.1 - w.0) * k as f64 / 600.) - pivot).norm())
            .fold(0., f64::max);
        match curve.cover_over(ParamWindow::new(w.0, w.1)) {
            Ok(cv) => {
                let far = cv.farthest_from(&Site::Point(pivot));
                e.0 = e.0.min(far - truth);
                e.1 = e.1.max(far / truth.max(1e-9));
                e.2 += 1;
                if !(far >= truth - 1e-11) {
                    panic!("SHORT {name} far {far:e} truth {truth:e} w {w:?} r {r}");
                }
            }
            Err(x) => {
                e.3 += 1;
                println!("NOCOVER {name} {x:?}");
            }
        }
    }
    println!("kind: (min far-true m, max far/true, n, no cover)");
    for (k, v) in out {
        println!("LEVER {k:14} {v:?}");
    }
}
fn knots(k: Vec<f64>, deg: usize) -> Option<geom_core::spline::Knots<f64>> {
    geom_core::spline::KnotVector::clamped(k, deg)
        .ok()
        .map(Into::into)
}

/// Curves on a surface to a rounding, or a stated `d` off it all along.
#[test]
fn reader_between_one_and_three_km() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let mut g = R(4711);
    let mut out: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut slow: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    let n: usize = std::env::var("PROBE_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(48000);
    for i in 0..n {
        let a = g.dir();
        let u = g.sq(a);
        let v = a.cross(u);
        let far = g.r(1000., 3300.);
        let b = Point3::new(g.r(-900., 900.), g.r(-900., 900.), g.r(-900., 900.)); // near the span
        let ds = [0.0, 0.5 * eps, 20. * eps, -20. * eps, 1e3 * eps];
        let di = i / 12 % 5;
        let d = ds[di];
        let az = g.r(0., TAU);
        let rad = u * az.cos() + v * az.sin();
        let len = g.lg(1e-1, 300.);
        let (name, s, c, w) = match i % 12 {
            0 => {
                let o = b - rad * far;
                let l = (u * g.r(-1., 1.) + v * g.r(-1., 1.)).normalize();
                (
                    "line/plane",
                    Surface::Plane {
                        frame: Frame::new(o, a, u),
                    },
                    Curve3::line(b + a * d, UnitVec3::squared(l)),
                    (0., len),
                )
            }
            1 => {
                let o = b - rad * far;
                let r = g.lg(1., 400.);
                (
                    "circle/plane",
                    Surface::Plane {
                        frame: Frame::new(o, a, u),
                    },
                    Curve3::circle(b + a * d, a, sz(r), u),
                    (0., g.r(0.1, TAU)),
                )
            }
            2 => {
                let r = g.lg(1., 700.);
                (
                    "ruling/wall",
                    Surface::Cylinder {
                        frame: Frame::new(b - a * far, a, u),
                        radius: geom::Radius::fixture(r, tol),
                    },
                    Curve3::line(b + rad * (r + d), UnitVec3::squared(a)),
                    (0., len.min(100.)),
                )
            }
            3 => {
                let r = g.lg(1., 700.);
                (
                    "rim/wall",
                    Surface::Cylinder {
                        frame: Frame::new(b - a * far, a, u),
                        radius: geom::Radius::fixture(r, tol),
                    },
                    Curve3::circle(b, a, sz(r + d), rad),
                    (0., g.r(0.1, TAU)),
                )
            }
            4 | 5 => {
                let k: f64 = g.lg(0.01, 3.);
                let t = k.atan();
                let (st, ct) = t.sin_cos();
                let apex = b - (a * ct + rad * st) * far;
                let n = rad * ct - a * st;
                let surf = Surface::Cone {
                    frame: Frame::new(apex, a, u),
                    slope: geom::ConeSlope::fixture(k),
                };
                if i % 12 == 4 {
                    (
                        "ruling/cone",
                        surf,
                        Curve3::line(b + n * d, UnitVec3::squared(a * ct + rad * st)),
                        (0., len.min(100.)),
                    )
                } else {
                    let h = far * ct;
                    (
                        "rim/cone",
                        surf,
                        Curve3::circle(apex + a * h, a, sz(h * k + d / ct), rad),
                        (0., g.r(0.1, TAU)),
                    )
                }
            }
            6 => {
                let r = g.r(1000., 1700.);
                let o = b - rad * r;
                (
                    "great/sphere",
                    Surface::Sphere {
                        frame: Frame::new(o, a, u),
                        radius: geom::Radius::fixture(r, tol),
                    },
                    Curve3::circle(o, g.sq(rad), sz(r + d), rad),
                    (0., g.r(0.01, 1.0)),
                )
            }
            7 => {
                let r = g.r(1000., 1700.);
                let la: f64 = g.r(-1.3, 1.3);
                let ax = g.dir();
                let uu = g.sq(ax);
                let o = b;
                (
                    "small/sphere",
                    Surface::Sphere {
                        frame: Frame::new(o, a, u),
                        radius: geom::Radius::fixture(r, tol),
                    },
                    Curve3::circle(
                        o + ax * ((r + d) * la.sin()),
                        ax,
                        sz((r + d) * la.cos()),
                        uu,
                    ),
                    (0., g.r(0.01, 1.0)),
                )
            }
            8 | 9 => {
                let big = g.r(900., 1500.);
                let r = big * g.r(0.05, 0.6);
                let surf = Surface::Torus {
                    frame: Frame::new(b, a, u),
                    ring: geom::RingTorus::fixture(big, r, tol),
                };
                if i % 12 == 8 {
                    (
                        "merid/torus",
                        surf,
                        Curve3::circle(b + rad * big, a.cross(rad), sz(r + d), rad),
                        (0., g.r(0.1, TAU)),
                    )
                } else {
                    let p = g.r(0., TAU);
                    (
                        "lat/torus",
                        surf,
                        Curve3::circle(
                            b + a * ((r + d) * p.sin()),
                            a,
                            sz(big + (r + d) * p.cos()),
                            rad,
                        ),
                        (0., g.r(0.1, TAU)),
                    )
                }
            }
            10 => {
                // an ellipse on a wall
                let r = g.lg(1., 300.);
                let ph: f64 = g.r(0.05, 1.2);
                let n = (a * ph.cos() + rad * ph.sin()).normalize();
                let minor = a.cross(rad);
                let major = minor.cross(n).normalize();
                (
                    "ellipse/wall",
                    Surface::Cylinder {
                        frame: Frame::new(b - a * far, a, u),
                        radius: geom::Radius::fixture(r, tol),
                    },
                    match Curve3::ellipse(b, n, sz((r + d) / ph.cos()), sz(r + d), major) {
                        Ok(e) => e,
                        Err(_) => continue,
                    },
                    (0., g.r(0.1, TAU)),
                )
            }
            _ => {
                let big = g.r(100., 600.);
                let r = big * g.r(0.05, 0.6);
                let off = (big - r) * g.r(0.1, 0.9);
                // spiric in the plane through c + rad*off with normal rad
                let s = match Curve3::spiric(
                    b,
                    a,
                    rad,
                    geom::RingTorus::fixture(big, r, tol),
                    off,
                    band,
                ) {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let q = b + rad * (off - d) + a.cross(rad) * far;
                (
                    "spiric/plane",
                    Surface::Plane {
                        frame: Frame::new(q, rad, a),
                    },
                    s,
                    (0., g.r(0.1, TAU)),
                )
            }
        };
        let span = Span::new(&c, w);
        let lever = (0..=64)
            .map(|k| {
                (c.eval(w.0 + (w.1 - w.0) * k as f64 / 64.) - s.frame().unwrap().origin()).norm()
            })
            .fold(0., f64::max);
        let zone = if lever < 3464. { "in " } else { "out" };
        let clock = std::time::Instant::now();
        let got = match pose(&span, &s, band).map_err(|u| u.why) {
            Ok(Pose::Lies(_)) => "Lies".to_string(),
            Ok(Pose::Apart) => "Apart".into(),
            Ok(Pose::Isolated(_)) => "Isolated".into(),
            Ok(_) => "Tangent/Through".into(),
            Err(PoseRefusal::KernelLimit(k)) => format!(
                "LIMIT {}",
                format!("{k:?}").split([' ', '{', '(']).next().unwrap()
            ),
            Err(PoseRefusal::Fault(f)) => format!("FAULT {f}"),
            Err(e) => format!("{e:?}").split(['{', '(']).next().unwrap().into(),
        };
        let ms = clock.elapsed().as_secs_f64() * 1e3;
        let e = slow
            .entry(format!("{name:13} {zone} {got}"))
            .or_insert((0usize, 0f64, 0f64));
        e.0 += 1;
        e.1 += ms;
        e.2 = e.2.max(ms);
        let wrong = (di >= 2 && got == "Lies") || (di < 2 && (got == "Apart" || got == "Isolated"));
        if wrong && zone == "in " {
            panic!(
                "WRONG {name} d/eps {} lever {lever} got {got} c {c:?} s {s:?} w {w:?}",
                d / eps
            );
        }
        *out.entry(format!(
            "{name:13} {zone} d={:>5}ε",
            (d / eps).round_ties_even() + if di == 1 { 0.5 } else { 0. }
        ))
        .or_default()
        .entry(got)
        .or_default() += 1;
    }
    for (k, (n, sum, max)) in &slow {
        println!(
            "TIME {k:40} n {n} mean {:.3} ms max {max:.1} ms",
            sum / *n as f64
        );
    }
    println!("eps {eps:e}");
    for (k, v) in out {
        println!("POSE {k} {v:?}");
    }
}

/// A spline in the box against a plane stored `far` away in it, lying in it
/// and crossing it: whether a spline's answers move, and what they are.
#[test]
fn splines_against_a_far_stored_plane() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for far in [100., 700., 990., 1100., 1700., 2600.] {
        for hull in [0., 500., 2500., 5000.] {
            for (what, h) in [("lies", 0.0), ("crosses", 300.0)] {
                // degree 2 in the plane z = 0, from x = 900-far.. ; inner control point `hull` out, light weight
                let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
                let kv = knots(vec![0., 0., 0., 1., 1., 1.], 2).unwrap();
                let c = Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        kv,
                        vec![p(900., -400., -h), p(900. + hull, 0., 0.), p(900., 400., h)],
                        vec![1., 1e-3, 1.],
                    )
                    .unwrap(),
                ));
                let s = Surface::Plane {
                    frame: Frame::new(
                        p(900. - far, 0., 0.),
                        Vec3::new(0., 0., 1.),
                        Vec3::new(1., 0., 0.),
                    ),
                };
                let span = Span::new(&c, (0., 1.));
                let q = match pose(&span, &s, band).map_err(|u| u.why) {
                    Ok(Pose::Lies(_)) => "Lies".into(),
                    Ok(Pose::Isolated(_)) => "Isolated".into(),
                    o => format!("{o:?}"),
                };
                let x = match geom_brep::curve_face::cross(&span, &s, band) {
                    Ok(m) => format!("ok, {} meetings", m.meetings.len()),
                    Err(e) => format!(
                        "REFUSED {}",
                        format!("{e:?}").chars().take(260).collect::<String>()
                    ),
                };
                println!("SPLINE far {far} hull {hull} {what}: pose {q}; cross {x}");
            }
        }
    }
}
