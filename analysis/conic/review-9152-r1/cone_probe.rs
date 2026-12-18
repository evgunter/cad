//! Cone-section ladder (shared by head and base probes).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::print_stdout
)]
use crate::shared::tol::band;
use geom::{Conic, Curve3, Frame, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::props::curved_face_loops;
use geom_core::{Point3, Vec3};

#[test]
fn c1_cone_ladder() {
    let alpha = 0.5_f64;
    for delta in [1e-1_f64, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8] {
        let cone = Surface::Cone {
            frame: Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos());
        let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
        let plane = Surface::Plane {
            frame: Frame::new(q, n, Vec3::unit_y()),
        };
        let reach = geom_brep::Reach::fixture(q, 4.0);
        let Ok(PlaneConeSection::TiltedEllipse(section)) =
            plane_cone_section(&plane, &cone, &reach, band())
        else {
            println!("CONE delta={delta:e}: no ellipse");
            continue;
        };
        let Curve3::Ellipse(e) = section.clone() else {
            panic!()
        };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let half = 0.5 / b.min(a);
        let edge = crate::shared::topo::edge(section.clone(), t - half, t + half, 0, 1);
        let r = curved_face_loops(&cone, &[&[edge]], true, band());
        let s: String = format!("{r:?}").chars().take(170).collect();
        println!("CONE delta={delta:e} a={a:e} b={b:e} t={t:?} half={half:e}: {s}");
        println!(
            "CONEDATA delta={delta:e} | T {:?} {:?} | {:?}",
            t - half,
            t + half,
            section.data()
        );
    }
}

/// Negative control: the same sections against a cone whose apex is slid
/// along the axis so the surface stands `k·ε` off the arc.
#[test]
fn c2_cone_off_ladder() {
    let alpha = 0.5_f64;
    let eps = band().zero();
    for delta in [1e-2_f64, 1e-4, 1e-6, 1e-8] {
        let mk = |dz: f64| Surface::Cone {
            frame: Frame::new(
                Point3::new(0.0, 0.0, 1.0 + dz),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let cone = mk(0.0);
        let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos());
        let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
        let plane = Surface::Plane {
            frame: Frame::new(q, n, Vec3::unit_y()),
        };
        let reach = geom_brep::Reach::fixture(q, 4.0);
        let Ok(PlaneConeSection::TiltedEllipse(section)) =
            plane_cone_section(&plane, &cone, &reach, band())
        else {
            continue;
        };
        let Curve3::Ellipse(e) = section.clone() else {
            panic!()
        };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let half = 0.5 / b.min(a);
        for k in [0.5_f64, 5.0, 30.0, 300.0] {
            let off = mk(k * eps / alpha.sin());
            let edge = crate::shared::topo::edge(section.clone(), t - half, t + half, 0, 1);
            let r = curved_face_loops(&off, &[&[edge]], true, band());
            let s: String = format!("{r:?}").chars().take(110).collect();
            println!("CONEOFF delta={delta:e} a={a:e} off={k}eps: {s}");
        }
    }
}

/// Centre-held ellipses and circles in general position, on their own plane, ±10 m of arc.
#[test]
fn c3_centre_held_generic() {
    use geom::Ellipse;
    use geom_core::Size;
    let (at, n, toward) = (
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(
            0.552_224_005_079_454_5,
            0.311_002_641_842_427_3,
            0.773_515_355_362_152_8,
        ),
        Vec3::new(
            0.681_651_412_537_234_2,
            -0.702_621_773_621_506,
            -0.204_142_095_166_485_82,
        ),
    );
    for a in [1e0_f64, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9] {
        for (shape, b) in [("circle", a), ("fat", 0.3 * a)] {
            let e = Ellipse::new(
                Frame::new(at, n, toward),
                Size::fixture(a),
                Size::fixture(b),
            );
            let plane = Surface::Plane {
                frame: Frame::new(at, e.axis(), e.u_ref()),
            };
            let carrier = Curve3::Ellipse(e);
            let half = 10.0 / b;
            let r = geom_brep::chart_pcurve(&carrier, &plane, band())
                .map_err(|r| format!("chart_pcurve: {r:?}"))
                .and_then(|image| {
                    geom_brep::PcurveCache::certify(
                        image,
                        1.0 - half,
                        1.0 + half,
                        &carrier,
                        &plane,
                        band(),
                    )
                    .map(|c| format!("OK env={:e}", c.certificate().envelope))
                    .map_err(|r| format!("certify: {r:?}"))
                });
            let s: String = match r {
                Ok(s) => s,
                Err(s) => s,
            }
            .chars()
            .take(100)
            .collect();
            println!("CENTREGEN a={a:e} {shape}: {s}");
        }
    }
}
