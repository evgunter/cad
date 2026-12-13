//! Review probes for PR 9152 (r1). Scratch.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods, clippy::print_stdout, clippy::print_stderr)]

use crate::shared::tol::band;
use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::{Channel, Pcurve, PcurveCache};
use geom_core::{Point3, Real, Size, Vec3};

fn anchored(a: f64, b: f64) -> Ellipse<f64> {
    Ellipse::anchored(
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(0.552_224_005_079_454_5, 0.311_002_641_842_427_3, 0.773_515_355_362_152_8),
        Vec3::new(0.681_651_412_537_234_2, -0.702_621_773_621_506, -0.204_142_095_166_485_82),
        Size::fixture(a),
        Size::fixture(b),
    )
}

fn plane_of(e: &Ellipse<f64>, lift: f64) -> Surface<f64> {
    let (n, u) = (e.axis(), e.u_ref());
    Surface::Plane { frame: Frame::new(Point3::new(1.3, -0.7, 0.4) + n * lift, n, u) }
}

fn short(s: String) -> String {
    s.chars().take(150).collect()
}

fn v3(v: Vec3<f64>) -> String {
    format!("{:?} {:?} {:?}", v.x, v.y, v.z)
}

#[test]
fn p1_ladder() {
    let eps = band().zero();
    println!("eps = {eps:e}");
    for a in [1e2_f64, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            for lift in [0.0, 0.5, 2.0, 5.0, 12.0, 30.0] {
                let plane = plane_of(&e, lift * eps);
                let carrier = Curve3::Ellipse(e);
                let half = 10.0 / e.semi_axes().1;
                let r = geom_brep::chart_pcurve(&carrier, &plane, band())
                    .map_err(|r| format!("chart_pcurve: {r:?}"))
                    .and_then(|image| {
                        PcurveCache::certify(image, -half, half, &carrier, &plane, band())
                            .map(|c| format!("OK env={:e} maxres={:e}", c.certificate().envelope, c.certificate().max_residual))
                            .map_err(|r| format!("certify: {r:?}"))
                    });
                let s = match r { Ok(s) => s, Err(s) => format!("ERR {}", short(s)) };
                println!("LADDER a={a:e} {shape} lift={lift}eps: {s}");
            }
        }
    }
}

/// Dump for the 60-digit oracle: stored numbers of the carrier, the plane, the
/// image's stored (h, p, q) per channel (anchor phase is (1,0): at(0) = h),
/// the span and the certificate's envelope.
#[test]
fn p2_oracle_dump() {
    let eps = band().zero();
    for a in [1e2_f64, 1e4, 1e6, 1e8, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            for lift in [0.0, 0.3, 0.9] {
                for (sname, half) in [("10m", 10.0 / b), ("1e-3rad", 1e-3), ("0.5rad", 0.5), ("pi", core::f64::consts::PI)] {
                    for mid in [0.0, 0.7 * half] {
                    let plane = plane_of(&e, lift * eps);
                    let Surface::Plane { frame } = plane else { unreachable!() };
                    let carrier = Curve3::Ellipse(e);
                    let Ok(image) = geom_brep::chart_pcurve(&carrier, &plane, band()) else { continue };
                    let Pcurve::Harmonic { u: Channel::Along(fu), v: Channel::Along(fv) } = image.clone() else { panic!("not Along") };
                    let (t0, t1) = (mid - half, mid + half);
                    let r = PcurveCache::certify(image, t0, t1, &carrier, &plane, band());
                    let Ok(c) = r else { continue };
                    let env = c.certificate().envelope;
                    let (pu, qu) = fu.pair();
                    let (pv, qv) = fv.pair();
                    let pl_v = frame.axis().cross(frame.u_ref());
                    println!(
                        "ORACLE a={a:e} shape={shape} lift={lift} span={sname} mid={mid:?} | S 1.3 -0.7 0.4 | U {} | V {} | ab {:?} {:?} | O {} | PU {} | PV {} | FU {:?} {:?} {:?} | FV {:?} {:?} {:?} | T {:?} {:?} | ENV {:?}",
                        v3(e.u_ref()), v3(e.v_ref()), e.semi_axes().0, e.semi_axes().1,
                        v3(frame.origin() - Point3::origin()), v3(frame.u_ref()), v3(pl_v),
                        fu.at(0.0), pu, qu, fv.at(0.0), pv, qv, t0, t1, env
                    );
                    }
                }
            }
        }
    }
}

/// A polynomial of degree two in a conic's channel: `at` reads the first
/// degree only, `jet_at` (check 4) all of it.
#[test]
fn p3_degree_two_in_along() {
    let r = 2.0_f64;
    let c = geom::Circle::new(Frame::new(Point3::new(0.1, 0.2, 0.3), Vec3::unit_z(), Vec3::unit_x()), Size::fixture(r));
    let carrier = Curve3::Circle(c);
    let plane = Surface::Plane { frame: Frame::new(Point3::new(0.1, 0.2, 0.3), Vec3::unit_z(), Vec3::unit_x()) };
    let good = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
    let Pcurve::Harmonic { u: Channel::Along(fu), v } = good.clone() else { panic!("not Along") };
    for delta in [1e-3_f64, 1e-6] {
        // delta*(kappa^2 + sigma^2) - delta: zero as a function on a centre-held circle.
        let ghost = c.position().squared_distance(Point3::new(0.1, 0.2, 0.3), None).scaled(delta / (r * r)).shifted(-delta);
        let fu_bad = fu.sum(&ghost);
        println!("DEG2 delta={delta:e}: degree={} at(0.3): good={:?} bad={:?}  jet value: good={:?} bad={:?}",
            fu_bad.degree(), fu.at(0.3), fu_bad.at(0.3), fu.jet_at(0.3)[0].value, fu_bad.jet_at(0.3)[0].value);
        let bad = Pcurve::Harmonic { u: Channel::Along(fu_bad), v };
        println!("DEG2 eval(0.3): good={:?} bad={:?}", good.eval(0.3), bad.eval(0.3));
        let r64 = PcurveCache::certify(bad.clone(), -1.0, 1.0, &carrier, &plane, band());
        println!("DEG2 f64 certify: {}", short(format!("{:?}", r64.map(|c| (c.certificate().envelope, c.certificate().max_residual)))));
        // Interval: no schedule runs, the envelope is the whole statement.
        let lift = geom_core::lift::Embed;
        let bad_i: Pcurve<geom_core::Interval> = bad.map_scalar(lift);
        let car_i: Curve3<geom_core::Interval> = carrier.map_scalar(geom_core::lift::Embed);
        let pl_i: Surface<geom_core::Interval> = plane.map_scalar(geom_core::lift::Embed);
        let iv = geom_core::Interval::from_f64;
        let ri = PcurveCache::certify(bad_i.clone(), iv(-1.0), iv(1.0), &car_i, &pl_i, band());
        println!("DEG2 interval certify: {}", short(format!("{:?}", ri.map(|c| (c.certificate().envelope, c.certificate().max_residual, c.certificate().samples)))));
        println!("DEG2 interval eval(0.3) = {:?}", bad_i.eval(iv(0.3)));
    }
}

/// A plane row with one conic channel and one free channel, each right.
#[test]
fn p4_mixed_along_free() {
    let e = anchored(1e3, 300.0);
    let plane = plane_of(&e, 0.0);
    let carrier = Curve3::Ellipse(e);
    let image = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
    let Pcurve::Harmonic { u, v } = image else { panic!() };
    let [c, a, b, l] = v.coefficients();
    let mixed = Pcurve::Harmonic { u, v: Channel::Free { c, a, b, l } };
    let half = 10.0 / 300.0;
    let r = std::panic::catch_unwind(|| PcurveCache::certify(mixed, -half, half, &carrier, &plane, band()).map(|_| ()));
    println!("MIXED: {}", short(format!("{r:?}")));
    let [c, a, b, l] = u.coefficients();
    let [c2, a2, b2, l2] = v.coefficients();
    let free = Pcurve::Harmonic { u: Channel::Free { c, a, b, l }, v: Channel::Free { c: c2, a: a2, b: b2, l: l2 } };
    let r = std::panic::catch_unwind(|| PcurveCache::certify(free, -half, half, &carrier, &plane, band()).map(|c| c.certificate().envelope));
    println!("FREE-RESTATED: {}", short(format!("{r:?}")));
}

/// Free restated image of a far arc-held ellipse: does the old spelling still certify, and what?
#[test]
fn p5_free_spelling_far() {
    for a in [1e6_f64, 1e9] {
        let e = anchored(a, 0.3 * a);
        let plane = plane_of(&e, 0.0);
        let carrier = Curve3::Ellipse(e);
        let image = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
        let Pcurve::Harmonic { u, v } = image.clone() else { panic!() };
        let [c, a_, b, l] = u.coefficients();
        let [c2, a2, b2, l2] = v.coefficients();
        let free = Pcurve::Harmonic { u: Channel::Free { c, a: a_, b, l }, v: Channel::Free { c: c2, a: a2, b: b2, l: l2 } };
        let half = 10.0 / (0.3 * a);
        println!("FREEFAR a={a:e}: eval(0) along={:?} free={:?}", image.eval(0.0), free.eval(0.0));
        let r = PcurveCache::certify(free, -half, half, &carrier, &plane, band());
        println!("FREEFAR a={a:e}: {}", short(format!("{:?}", r.map(|c| (c.certificate().envelope, c.certificate().max_residual)))));
    }
}

/// mesh::memo keys an Along channel by jet_at(0)[..3].value: two images that differ near the anchor.
#[test]
fn p6_memo_key_jets() {
    let a = 1e9_f64;
    let e0 = anchored(a, 0.3 * a);
    for turn in [0.0_f64, 1.0, 2.5] {
        let e = if turn == 0.0 { e0 } else { e0.seamed_near(turn) };
        let carrier = Curve3::Ellipse(e);
        let key = |lift_u: f64| {
            let (n, u) = (e.axis(), e.u_ref());
            let plane = Surface::Plane { frame: Frame::new(Point3::new(1.3, -0.7, 0.4) - u * lift_u, n, u) };
            let Pcurve::Harmonic { u: Channel::Along(fu), .. } = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap() else { panic!() };
            let j = fu.jet_at(0.0);
            ([j[0].value.to_bits(), j[1].value.to_bits(), j[2].value.to_bits()], fu)
        };
        let (k0, f0) = key(0.0);
        let (k1, f1) = key(1e-8);
        // where is the anchor? scan for the parameter of min |point - anchor|
        let t_anchor = e.param_in(Point3::new(1.3, -0.7, 0.4), (-3.2, 3.2));
        println!("MEMO turn={turn}: keys equal = {}, at(anchor t={t_anchor:?}): {:?} vs {:?} (diff {:e})", k0 == k1, f0.at(t_anchor), f1.at(t_anchor), f1.at(t_anchor) - f0.at(t_anchor));
    }
}

/// Along channels with a line carrier (a row its carrier never had).
#[test]
fn p7_along_on_line_carrier() {
    let e = anchored(1e3, 300.0);
    let plane = plane_of(&e, 0.0);
    let carrier = Curve3::Ellipse(e);
    let image = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
    let line = Curve3::line(Point3::new(1.3, -0.7, 0.4), geom_core::UnitVec3::new(e.derivative_at(0.0), "probe", band()).unwrap());
    let r = std::panic::catch_unwind(|| PcurveCache::certify(image.clone(), -1e-6, 1e-6, &line, &plane, band()).map(|_| ()));
    println!("ALONG-ON-LINE f64: {}", short(format!("{r:?}")));
    let iv = geom_core::Interval::from_f64;
    let img_i: Pcurve<geom_core::Interval> = image.map_scalar(geom_core::lift::Embed);
    let line_i: Curve3<geom_core::Interval> = line.map_scalar(geom_core::lift::Embed);
    let pl_i: Surface<geom_core::Interval> = plane.map_scalar(geom_core::lift::Embed);
    let r = std::panic::catch_unwind(|| PcurveCache::certify(img_i, iv(-1e-6), iv(1e-6), &line_i, &pl_i, band()).map(|_| ()));
    println!("ALONG-ON-LINE interval: {}", short(format!("{r:?}")));
}

/// The fixture of `pcurve_cache::tests::conic_in_a_plane_chart_is_exact`, and centre-held circles by size.
#[test]
fn p8_centre_held_envelope() {
    let plane = Surface::Plane { frame: Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()) };
    let carrier = Curve3::Ellipse(Ellipse::new(Frame::new(Point3::new(0.1, -0.2, 0.5), Vec3::unit_z(), Vec3::unit_x()), Size::fixture(0.7), Size::fixture(0.3)));
    let p = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
    let c = PcurveCache::certify(p, 0.2, 2.0, &carrier, &plane, band()).unwrap();
    println!("EXACTROW env={:e} maxres={:e}", c.certificate().envelope, c.certificate().max_residual);
    for r in [1.0_f64, 1e3, 1e6, 1e7, 1e8, 1e9] {
        let centre = Point3::new(0.1 + 0.3 * r, -0.2, 0.5);
        let circ = geom::Circle::new(Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()), Size::fixture(r));
        let carrier = Curve3::Circle(circ);
        let p = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
        let Pcurve::Harmonic { u, v } = p.clone() else { panic!() };
        let cu = u.coefficients()[0];
        let cv = v.coefficients()[0];
        let half = 10.0 / r;
        let res = PcurveCache::certify(p, -half, half, &carrier, &plane, band());
        let s: String = format!("{:?}", res.map(|c| (c.certificate().envelope, c.certificate().max_residual))).chars().take(120).collect();
        println!("CENTREHELD r={r:e}: coefficients c_u={cu:?} (stored centre u = {:?}, err {:e}) c_v={cv:?} (stored -0.2, err {:e}) | certify ±10m: {s}", centre.x, cu - centre.x, cv + 0.2);
    }
}

/// Delta: arc-held slice of table 3 (span ±10/b), a = 1..1e9.
#[test]
fn d1_arc_held_slice() {
    for a in [1.0_f64, 1e2, 1e4, 1e6, 1e7, 1e8, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            let plane = plane_of(&e, 0.0);
            let carrier = Curve3::Ellipse(e);
            let half = 10.0 / b;
            let image = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
            let r = PcurveCache::certify(image, -half, half, &carrier, &plane, band());
            println!("ARCHELD a={a:e} {shape}: {}", short(format!("{:?}", r.map(|c| (c.certificate().envelope, c.certificate().max_residual)))));
        }
    }
}

/// Delta: the frame-rounding charge. A plane whose frame is the ellipse's own, and one in general position
/// far from the carrier (large |w|).
#[test]
fn d2_far_origin_plane() {
    let eps = band().zero();
    for a in [1e2_f64, 1e6] {
        let e = anchored(a, 0.3 * a);
        let (n, u) = (e.axis(), e.u_ref());
        for far in [0.0_f64, 1e3, 1e6, 1e9] {
            for lift in [0.0, 0.5, 5.0] {
                let o = Point3::new(1.3, -0.7, 0.4) + u * far + n.cross(u) * (0.37 * far) + n * (lift * eps);
                let plane = Surface::Plane { frame: Frame::new(o, n, u) };
                let Surface::Plane { frame } = plane else { unreachable!() };
                let carrier = Curve3::Ellipse(e);
                let half = 10.0 / (0.3 * a);
                let r = geom_brep::chart_pcurve(&carrier, &plane, band()).map_err(|e| format!("{e:?}")).and_then(|image| {
                    let Pcurve::Harmonic { u: Channel::Along(fu), v: Channel::Along(fv) } = image.clone() else { panic!() };
                    let (pu, qu) = fu.pair(); let (pv, qv) = fv.pair();
                    let pl_v = frame.axis().cross(frame.u_ref());
                    PcurveCache::certify(image, -half, half, &carrier, &plane, band()).map(|c| {
                        println!(
                            "ORACLE a={a:e} shape=far{far:e} lift={lift} span=10m mid=0.0 | S 1.3 -0.7 0.4 | U {} | V {} | ab {:?} {:?} | O {} | PU {} | PV {} | FU {:?} {:?} {:?} | FV {:?} {:?} {:?} | T {:?} {:?} | ENV {:?}",
                            v3(e.u_ref()), v3(e.v_ref()), e.semi_axes().0, e.semi_axes().1,
                            v3(frame.origin() - Point3::origin()), v3(frame.u_ref()), v3(pl_v),
                            fu.at(0.0), pu, qu, fv.at(0.0), pv, qv, -half, half, c.certificate().envelope);
                        format!("OK env={:e}", c.certificate().envelope)
                    }).map_err(|e| format!("{e:?}"))
                });
                println!("FAR a={a:e} far={far:e} lift={lift}: {}", short(match r { Ok(s) => s, Err(s) => s }));
            }
        }
    }
}
