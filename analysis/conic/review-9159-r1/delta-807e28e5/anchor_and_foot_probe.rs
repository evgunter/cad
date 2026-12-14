//! review-9159-r1 probe (not part of the PR): the cylinder's anchored mint.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::disallowed_methods)]
use geom::Surface;
use geom_core::{Band, Bounds, Point3, Vec3};
use geom_brep::{PlaneCylinderSection, Reach, plane_cylinder_section};
use geom_brep::carrier_resolution::resolution;
fn band() -> Band { Band::new(1e-9, 1e-8).unwrap() }

// ===== review-9159-r1 probe (not part of the PR): the cylinder's anchored mint =====
fn r9159_h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn r9159_surfaces<T: geom_core::Decide>(q: Point3<f64>, n: Vec3<f64>, o: Point3<f64>, a: Vec3<f64>, r: f64) -> (Surface<T>, Surface<T>) {
    let l = |x: f64| T::from_f64(x);
    let lp = |p: Point3<f64>| Point3::new(l(p.x), l(p.y), l(p.z));
    let lv = |p: Vec3<f64>| Vec3::new(l(p.x), l(p.y), l(p.z));
    let uref = |n: Vec3<f64>| { let u = if n.x.abs() < 0.9 { Vec3::unit_x() } else { Vec3::unit_y() }; (u - n * u.dot(n)).normalize() };
    (
        Surface::Plane { frame: geom::Frame::new(lp(q), lv(n), lv(uref(n))) },
        Surface::Cylinder { frame: geom::Frame::new(lp(o), lv(a), lv(uref(a))), radius: geom::Radius::<T>::fixture_at(r, geom_core::Tol::witness()) },
    )
}
#[test]
fn review_9159_r1_anchor_dump() {
    use std::fmt::Write as _;
    use geom_core::Interval;
    let mut out = String::new();
    let h = r9159_h;
    let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
    let side0 = { let s = Vec3::new(0.3, -0.5, 0.2); (s - axis * s.dot(axis)).normalize() };
    let mut id = 0;
    let mut refused = std::collections::BTreeMap::<String, usize>::new();
    for r in [1e-2, 1.0, 1.7, 1e3, 1e6] {
        for tilt in [1e-1, 1e-2, 1e-3, 1e-5, 1e-7, 1e-9] {
            for csign in [1.0, -1.0] {
                for off in [0.0, 0.4, 0.93] {
                    // plane nearly along the axis: normal = side + axis*tilt
                    let n = (side0 + axis * (csign * tilt)).normalize();
                    let o = Point3::new(0.3, -0.2, 0.1);
                    let q = o + side0 * (off * r);
                    let c = axis.dot(n);
                    let s = axis.cross(n).norm();
                    // the axis meets the plane at o + axis*lam0
                    let lam0 = (q - o).dot(n) / c;
                    for xi in [0.0, 0.3, -0.3, 0.9, -0.9, 1.0 - 0.5 * c.abs(), -(1.0 - 0.5 * c.abs()), (1.0 - 0.5 * c.abs()) * (1.0 + 1e-12), 1.0, -1.0, 1.5, -1.5, 50.0] {
                        let pivot = o + axis * (lam0 + xi * r * s / c);
                        for lane in ["f64", "iv"] {
                            id += 1;
                            let tag = format!("S{id}");
                            if lane == "f64" {
                                let (pl, cy) = r9159_surfaces::<f64>(q, n, o, axis, r);
                                let reach = Reach::of_frame(pivot, &cy);
                                match plane_cylinder_section(&pl, &cy, &reach, band()) {
                                    Ok(PlaneCylinderSection::TiltedEllipse(cv)) => {
                                        let (Surface::Plane { frame: pf }, Surface::Cylinder { frame: cf, radius }) = (&pl, &cy) else { panic!() };
                                        let e = cv.as_ellipse().unwrap();
                                        let k = cv.conic().unwrap();
                                        let d = |x| cv.data().named(x);
                                        let (Some(geom::DatumValue::Point(an)), Some(geom::DatumValue::Direction(ph))) = (d(geom::CurveDatum::Anchor), d(geom::CurveDatum::Phase)) else { panic!("not anchored {cv:?}") };
                                        let (bu, bv) = k.plane_basis();
                                        let (sa, sb) = k.semi_axes();
                                        let v3 = |v: Vec3<f64>| format!("{} {} {}", h(v.x), h(v.y), h(v.z));
                                        let p3 = |v: Point3<f64>| format!("{} {} {}", h(v.x), h(v.y), h(v.z));
                                        writeln!(out, "{tag} POSE {} {} {} {} {} {} {} {} {} {}", h(r), h(tilt), h(csign), h(off), h(xi), p3(pf.origin()), v3(pf.axis()), p3(cf.origin()), v3(cf.axis()), h(radius.get())).unwrap();
                                        writeln!(out, "{tag} PIVOT {}", p3(pivot)).unwrap();
                                        writeln!(out, "{tag} STORED {} {} {} {} {} {} {} {}", p3(an), v3(e.axis()), v3(bu), v3(bv), h(sa), h(sb), h(ph.x), h(ph.y)).unwrap();
                                        let th0 = ph.y.atan2(ph.x);
                                        for t in [0.0, 1e-9, -1e-9, 1e-6, -1e-6, 1e-3, -1e-3, 0.1, -0.1, -2.0 * th0, -2.0 * th0 + 1e-6, -2.0 * th0 - 1e-3] {
                                            writeln!(out, "{tag} PT {} {}", h(t), p3(k.point_at(t))).unwrap();
                                        }
                                        let m = -2.0 * th0;
                                        let lo = k.speed_lo(); let hi = k.speed_hi();
                                        let w = 10.0 / hi; // ±10 m of arc at the fast end
                                        writeln!(out, "{tag} RES {} {} {} {} {}", h(resolution(&cv, -w, w).unwrap()), h(resolution(&cv, m - w, m + w).unwrap()), h(lo), h(hi), h(m)).unwrap();
                                        // the same section read at another reach: one locus, two statements?
                                        let other = Reach::of_frame(pivot + axis * (0.37 * r), &cy);
                                        if let Ok(PlaneCylinderSection::TiltedEllipse(c2)) = plane_cylinder_section(&pl, &cy, &other, band()) {
                                            writeln!(out, "{tag} SAME {}", cv.same_content(&c2)).unwrap();
                                        }
                                    }
                                    Ok(other) => { *refused.entry(format!("f64 other {:?}", core::mem::discriminant(&other))).or_default() += 1; }
                                    Err(e) => { *refused.entry(format!("f64 {}", format!("{e:?}").chars().take(60).collect::<String>())).or_default() += 1; }
                                }
                            } else {
                                let (pl, cy) = r9159_surfaces::<Interval>(q, n, o, axis, r);
                                let l = |x: f64| Interval::from_bounds(x, x);
                                let reach = Reach::of_frame(Point3::new(l(pivot.x), l(pivot.y), l(pivot.z)), &cy);
                                match plane_cylinder_section(&pl, &cy, &reach, band()) {
                                    Ok(PlaneCylinderSection::TiltedEllipse(cv)) => {
                                        let d = |x| cv.data().named(x);
                                        let (Some(geom::DatumValue::Point(an)), Some(geom::DatumValue::Direction(ph))) = (d(geom::CurveDatum::Anchor), d(geom::CurveDatum::Phase)) else { panic!("not anchored {cv:?}") };
                                        let wd = |x: Interval| x.hi() - x.lo();
                                        writeln!(out, "{tag} IV {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", h(r), h(tilt), h(xi),
                                            h(an.x.lo()), h(an.x.hi()), h(an.y.lo()), h(an.y.hi()), h(an.z.lo()), h(an.z.hi()),
                                            h(ph.x.lo()), h(ph.x.hi()), h(ph.y.lo()), h(ph.y.hi()), h(wd(an.x).max(wd(an.y)).max(wd(an.z))), h(wd(ph.x).max(wd(ph.y)))).unwrap();
                                    }
                                    Ok(_) => { *refused.entry("iv other".into()).or_default() += 1; }
                                    Err(e) => { *refused.entry(format!("iv {}", format!("{e:?}").chars().take(60).collect::<String>())).or_default() += 1; }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, v) in refused { writeln!(out, "REFUSED {v} {k}").unwrap(); }
    std::fs::write(std::env::var("R9159_ANCHOR").unwrap(), out).unwrap();
}

/// review-9159-r1: `chord_join::section_end_rows::far_held` (anchor at the
/// origin) resolves at every size; the same arc held on itself with the
/// part moved off the origin does not.
#[test]
fn review_9159_r1_held_resolution_moves_with_the_part() {
    let (s0, c0) = 0.45_f64.sin_cos();
    let eps_over_k = 1e-9 / 10.0;
    println!("ε/K = {eps_over_k:e}; window ±1e-6 rad about the anchor");
    for x in [1e4, 3e4, 1e5, 1e6] {
        for at in [Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0), Point3::new(10.0, 0.0, 0.0), Point3::new(0.0, 0.0, 100.0), Point3::new(900.0, 0.0, 0.0)] {
            let held = geom::Curve3::ellipse_anchored_at(at, Vec3::unit_z(), Vec3::unit_x(), (geom_core::Size::fixture(x), geom_core::Size::fixture(1.0)), (c0, s0)).unwrap();
            let k = held.conic().unwrap();
            let centre = geom::Curve3::ellipse(k.center(), Vec3::unit_z(), geom_core::Size::fixture(x), geom_core::Size::fixture(1.0), Vec3::unit_x()).unwrap();
            let rho = resolution(&held, -1e-6, 1e-6).unwrap();
            let rho_c = resolution(&centre, 0.45 - 1e-6, 0.45 + 1e-6).unwrap();
            println!("x {x:e} anchor {:?}: held ρ {rho:.3e} ({}) | the same arc centre-held ρ {rho_c:.3e} ({})", (at.x, at.y, at.z),
                if rho > eps_over_k { "UNRESOLVED" } else { "resolved" }, if rho_c > eps_over_k { "UNRESOLVED" } else { "resolved" });
        }
    }
}

/// review-9159-r1 delta: the foot read (`Ellipse::param_in`, arc-held) on
/// points a distance δ across the arc: how far the point at the read
/// parameter stands from the point, over δ (1 = the foot), at f64; and the
/// Interval read's width and whether it holds the f64 read.
#[test]
fn review_9159_r1_foot_read() {
    use geom_core::Interval;
    let u = geom_core::UNIT_ROUNDOFF;
    println!("a b th0 t delta | f64: miss/δ (radial miss/δ) | Interval: width*speed/δ holds_f64");
    let mut worst = std::collections::BTreeMap::<String, (f64, String)>::new();
    for (a, b) in [(1.0, 0.37), (1e2, 1.0), (1e4, 1.0), (1e6, 1.0), (1e4, 1e-2), (2.5, 1.0), (1.0, 1.0 - 1e-9), (1e3, 999.0)] {
        for th0 in [0.0f64, 0.45, 0.9273, 1.5607963, 1.5707963267948966, 1.85, 3.1415, -2.6, 1e-6] {
            for at in [Point3::new(0.0, 0.0, 0.0), Point3::new(30.0, -40.0, 100.0)] {
                let (s0, c0) = th0.sin_cos();
                let semi = (geom_core::Size::fixture(a), geom_core::Size::fixture(b));
                let n = Vec3::new(2.0, 2.0, 1.0);
                let toward = Vec3::new(1.0, -2.0, 2.0);
                let c = geom::Curve3::ellipse_anchored_at(at, n, toward, semi, (c0, s0)).unwrap();
                let k = c.conic().unwrap();
                let li = |x: f64| Interval::from_bounds(x, x);
                let ci = geom::Curve3::<Interval>::ellipse_anchored_at(
                    Point3::new(li(at.x), li(at.y), li(at.z)), Vec3::new(li(n.x), li(n.y), li(n.z)), Vec3::new(li(toward.x), li(toward.y), li(toward.z)),
                    (geom_core::Size::fixture(li(a)), geom_core::Size::fixture(li(b))), (li(c0), li(s0))).unwrap();
                let ki = ci.conic().unwrap();
                for t in [0.0, 1e-6, -1e-3, 0.03, -0.2, 0.5, 0.9, -1.4, 2.0, -2.0 * th0] {
                    let p0 = k.point_at(t);
                    let d1 = k.derivative_at(t);
                    let nrm = d1.cross(k.axis()).normalize();
                    let own = (p0 - Point3::origin()).norm().max(b.min(a));
                    for delta in [4.0 * u * own, 1e-12, 1e-9, 1e-8, -1e-8, 1e-6, 1e-3 * b.min(a)] {
                        let p = p0 + nrm * delta;
                        let span = (t - 0.3, t + 0.3);
                        let got = k.param_in(p, span);
                        let miss = (k.point_at(got) - p).norm() / delta.abs();
                        let radial = k.azimuth(p).near(t);
                        let rmiss = (k.point_at(radial) - p).norm() / delta.abs();
                        let pi = Point3::new(li(p.x), li(p.y), li(p.z));
                        let gi = ki.param_in(pi, (li(span.0), li(span.1)));
                        use geom_core::Bounds;
                        let width = (gi.hi() - gi.lo()) * k.speed_at(t) / delta.abs();
                        let holds = gi.lo() <= got && got <= gi.hi();
                        let class = format!("{} a/b {:.0e} δ {}", if t.abs() <= 0.5 { "near" } else { "far " }, a / b, if delta.abs() <= 5.0 * u * own { "4u|P|".into() } else { format!("{:.0e}", delta.abs()) });
                        let e = worst.entry(class).or_insert((0.0, String::new()));
                        if miss > e.0 { *e = (miss, format!("a {a:e} b {b:e} th0 {th0} t {t} at {:?} radial {rmiss:.3e} iv width·speed/δ {width:.3e} holds {holds}", at.x)); }
                        if !holds { println!("INTERVAL DOES NOT HOLD f64: a {a:e} b {b:e} th0 {th0} t {t} δ {delta:e}: {got} not in [{}, {}]", gi.lo(), gi.hi()); }
                    }
                }
            }
        }
    }
    for (k, (m, w)) in worst { println!("{k}: worst miss/δ {m:.4e} @ {w}"); }
}
