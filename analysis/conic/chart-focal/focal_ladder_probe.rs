//! Scratch: the focal image of plane_cone_section's near-parabolic arcs, by size and by distance from the origin.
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
use geom_core::{Point3, Vec3};

fn verdict(cone: &Surface<f64>, section: &Curve3<f64>, t0: f64, t1: f64) -> String {
    match geom_brep::chart_pcurve(section, cone, band()) {
        Err(r) => format!(
            "image-refused {}",
            format!("{r:?}").chars().take(160).collect::<String>()
        ),
        Ok(img) => match geom_brep::PcurveCache::certify(img, t0, t1, section, cone, band()) {
            Ok(c) => format!(
                "certified env={:.4e} res={:.4e}",
                c.certificate().envelope,
                c.certificate().max_residual
            ),
            Err(r) => format!("{r:?}").chars().take(220).collect(),
        },
    }
}

#[test]
#[ignore = "scratch"]
fn zz_focal_ladder() {
    let alpha = 0.5_f64;
    for far in [0.0_f64, 1e3, 1e6, 1e9] {
        for delta in [
            1e-1_f64, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10,
        ] {
            let off = Vec3::new(far, 0.7 * far, -0.3 * far);
            let apex = Point3::new(0.0, 0.0, 1.0) + off;
            let cone = Surface::Cone {
                frame: Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
                half_angle: geom::HalfAngle::fixture(alpha),
            };
            let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos()) + off;
            let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
            let plane = Surface::Plane {
                frame: Frame::new(q, n, Vec3::unit_y()),
            };
            let reach = geom_brep::Reach::fixture(q, 4.0);
            let Ok(PlaneConeSection::TiltedEllipse(section)) =
                plane_cone_section(&plane, &cone, &reach, band())
            else {
                println!("FOCAL far={far:e} delta={delta:e}: no ellipse");
                continue;
            };
            let Curve3::Ellipse(e) = section.clone() else {
                panic!()
            };
            let (a, b) = e.semi_axes();
            let t = e.param_in(q, (-3.0, 3.0));
            let half = 0.5 / b.min(a);
            println!(
                "FOCAL far={far:e} delta={delta:e} a={a:.3e}: {}",
                verdict(&cone, &section, t - half, t + half)
            );
            if let Ok(geom_brep::Pcurve::FocalSection(img)) =
                geom_brep::chart_pcurve(&section, &cone, band())
            {
                println!(
                    "IMAGE far={far:e} delta={delta:e} u0={:?} t0={:?} beta={:?} sense={:?}",
                    img.u0, img.t0, img.beta, img.sense
                );
            }
            println!(
                "CONEDATA far={far:e} delta={delta:e} apex={:?} {:?} {:?} | T {:?} {:?} | {:?}",
                apex.x,
                apex.y,
                apex.z,
                t - half,
                t + half,
                section.data()
            );
        }
    }
}
