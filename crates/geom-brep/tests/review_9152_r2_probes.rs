//! Reviewer probes for PR 9152 (review lane r2): the plane image of an
//! arc-held ellipse and its check-4 envelope, the cone-ellipse bound.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]

use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::props::curved_face_loops;
use geom_brep::{Channel, Pcurve, PcurveCache};
use geom_core::{Band, Point3, Size, Tol, Vec3};

fn band_at(eps: f64) -> Band {
    Band::linear_at(Tol::witness(), eps).unwrap()
}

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

fn short<E: std::fmt::Debug>(r: &Result<(), E>) -> String {
    match r {
        Ok(()) => "OK".into(),
        Err(e) => {
            let s = format!("{e:?}");
            s.chars().take(260).collect()
        }
    }
}

fn certify_img(image: Pcurve<f64>, e: Ellipse<f64>, plane: &Surface<f64>, band: Band) -> Result<(), String> {
    let carrier = Curve3::Ellipse(e);
    let half = 10.0 / e.semi_v();
    PcurveCache::certify(image, -half, half, &carrier, plane, band)
        .map(|c| { let k = c.certificate(); eprintln!("      cert residual {:e} envelope {:e}", k.max_residual, k.envelope) })
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn r2_ladder_lift() {
    for eps in [1e-9, 1e-12] {
        let band = band_at(eps);
        for k in 2..=9 {
            let a = 10f64.powi(k);
            for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
                let e = anchored(a, b);
                for lift in [0.0, 5.0, 30.0] {
                    let plane = plane_of(&e, lift * eps);
                    let r = geom_brep::chart_pcurve(&Curve3::Ellipse(e), &plane, band)
                        .map_err(|r| format!("{r:?}"))
                        .and_then(|img| certify_img(img, e, &plane, band));
                    eprintln!("LIFT eps={eps:e} a={a:e} {shape} lift={lift}eps: {}", short(&r));
                }
            }
        }
    }
}

/// The image translated in the chart by `d` (true distance d everywhere).
#[test]
fn r2_ladder_inplane_offset() {
    for eps in [1e-9, 1e-12] {
        let band = band_at(eps);
        for k in [2, 3, 6, 9] {
            let a = 10f64.powi(k);
            for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
                let e = anchored(a, b);
                let plane = plane_of(&e, 0.0);
                let img = geom_brep::chart_pcurve(&Curve3::Ellipse(e), &plane, band).unwrap();
                for d in [0.3, 0.9, 2.0, 5.0, 30.0] {
                    let moved = img.translate(d * eps * 0.6, d * eps * 0.8);
                    let r = certify_img(moved, e, &plane, band);
                    eprintln!("OFFS eps={eps:e} a={a:e} {shape} d={d}eps: {}", short(&r));
                }
            }
        }
    }
}

/// The image of one ellipse certified against a slightly different one
/// (semi-axis b + d): distance ~ d·|sin t| along the span.
#[test]
fn r2_other_ellipse() {
    for eps in [1e-9, 1e-12] {
        let band = band_at(eps);
        for k in [2, 6, 9] {
            let a = 10f64.powi(k);
            let b = 0.3 * a;
            let e = anchored(a, b);
            let plane = plane_of(&e, 0.0);
            let half = 10.0 / b;
            for d in [0.5, 5.0, 30.0] {
                // stretch b so the far end moves by d·eps
                let db = d * eps / half.sin();
                let other = anchored(a, b + db);
                let img = geom_brep::chart_pcurve(&Curve3::Ellipse(other), &plane, band).unwrap();
                let r = certify_img(img, e, &plane, band);
                eprintln!("OTHER eps={eps:e} a={a:e} d={d}eps: {}", short(&r));
            }
        }
    }
}

/// A mixed image on a plane: one conic channel, one free one restated
/// from it (the same function), certified against its own ellipse.
#[test]
fn r2_mixed_channels() {
    let band = band_at(1e-9);
    let e = anchored(10.0, 3.0);
    let plane = plane_of(&e, 0.0);
    let img = geom_brep::chart_pcurve(&Curve3::Ellipse(e), &plane, band).unwrap();
    let Pcurve::Harmonic { u, v } = img else { panic!() };
    let [c, a, b, l] = v.coefficients();
    let mixed = Pcurve::Harmonic { u, v: Channel::Free { c, a, b, l } };
    let r = std::panic::catch_unwind(|| certify_img(mixed, e, &plane, band));
    eprintln!("MIXED: {:?}", r.as_ref().map(short).map_err(|_| "PANIC"));
    // the conic image offered for a line in the same plane
    let line = Curve3::line(Point3::new(1.3, -0.7, 0.4), geom_core::UnitVec3::new(e.u_ref(), "probe", band).unwrap());
    let r2 = std::panic::catch_unwind(|| {
        PcurveCache::certify(img, -0.1, 0.1, &line, &plane, band).map(|_| ()).map_err(|r| format!("{r:?}"))
    });
    eprintln!("ALONG-ON-LINE: {:?}", r2.as_ref().map(short).map_err(|_| "PANIC"));
    assert!(r.is_ok() && r2.is_ok(), "a certification door panicked");
}

fn near_parabola(delta: f64, band: Band) -> Option<(Surface<f64>, Curve3<f64>, Point3<f64>)> {
    let alpha = 0.5_f64;
    let cone = Surface::Cone {
        frame: Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos());
    let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
    let plane = Surface::Plane { frame: Frame::new(q, n, Vec3::unit_y()) };
    let reach = geom_brep::Reach::fixture(q, 4.0);
    match plane_cone_section(&plane, &cone, &reach, band) {
        Ok(PlaneConeSection::TiltedEllipse(section)) => Some((cone, section, q)),
        other => {
            eprintln!("  section at delta={delta:e}: {:?}", other.map(|_| "not TiltedEllipse"));
            None
        }
    }
}

#[test]
fn r2_cone_ellipse_ladder() {
    for eps in [1e-9, 1e-12] {
        let band = band_at(eps);
        for k in 0..=8 {
            let delta = 10f64.powi(-k);
            let Some((cone, section, q)) = near_parabola(delta, band) else { continue };
            let Curve3::Ellipse(e) = section else { panic!() };
            let (a, b) = e.semi_axes();
            let t = e.param_in(q, (-3.0, 3.0));
            let half = 0.5 / b.min(a);
            let edge = crate::shared::topo::edge(section, t - half, t + half, 0, 1);
            let r = curved_face_loops(&cone, &[&[edge]], true, band);
            eprintln!("CONE eps={eps:e} delta={delta:e} a={a:.3e}: {:?}", r.map(|_| "ok").map_err(|e| format!("{e:?}").chars().take(200).collect::<String>()));
        }
    }
}

/// The same ladder at an enclosure scalar, where check 3 does not run
/// and check 4's envelope is the whole statement.
#[test]
fn r2_interval_offsets() {
    use geom_core::Interval;
    use geom_core::lift::Embed;
    for eps in [1e-9, 1e-12] {
        let band = band_at(eps);
        for k in [2, 6, 9] {
            let a = 10f64.powi(k);
            for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
                let e = anchored(a, b);
                let plane = plane_of(&e, 0.0);
                let img = geom_brep::chart_pcurve(&Curve3::Ellipse(e), &plane, band).unwrap();
                let carrier: Curve3<Interval> = Curve3::Ellipse(e).map_scalar(Embed);
                let plane_i: Surface<Interval> = plane.map_scalar(Embed);
                let half = 10.0 / b;
                for d in [0.0, 0.3, 5.0, 30.0] {
                    let moved = img.translate(d * eps * 0.6, d * eps * 0.8).map_scalar(Embed);
                    let r = PcurveCache::certify(
                        moved,
                        <Interval as geom_core::Real>::from_f64(-half),
                        <Interval as geom_core::Real>::from_f64(half),
                        &carrier,
                        &plane_i,
                        band,
                    )
                    .map(|c| {
                        let k = c.certificate();
                        eprintln!("      env {:?}", k.envelope);
                    })
                    .map_err(|r| format!("{r:?}"));
                    eprintln!("IV eps={eps:e} a={a:e} {shape} d={d}eps: {}", short(&r));
                }
            }
        }
    }
}

/// The gated door's constant for a centre-held circle: its stored
/// centre's height before; `F(0) − p` now.
#[test]
fn r2_centre_held_constant() {
    let band = band_at(1e-9);
    for r in [1.0, 1e3, 1e6] {
        let c = geom::Circle::new(
            Frame::new(Point3::new(0.1, 0.2, 0.0), Vec3::unit_z(), Vec3::new(0.6, 0.8, 0.0)),
            Size::fixture(r),
        );
        let plane = Surface::Plane { frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()) };
        let img = geom_brep::chart_pcurve(&Curve3::Circle(c), &plane, band).unwrap();
        let Pcurve::Harmonic { u, v } = img else { panic!() };
        let (cu, cv) = (u.coefficients()[0], v.coefficients()[0]);
        eprintln!("CONST r={r:e}: c_u-0.1={:e} c_v-0.2={:e}  eval(0)-(0.1+0.6r)={:e}", cu - 0.1, cv - 0.2, img.eval(0.0).x - (0.1 + 0.6 * r));
    }
}
