//! The apex-gap battery: one verdict per body, written to the file
//! `APEXGAP_BATTERY` names, run on base and head alike (this directory's
//! README). It reads the exact gap through `tests/shared/stand_off.rs`,
//! so on a tree without that helper copy it in beside the battery.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::unwrap_used,
    clippy::panic
)]

use geom::{Frame, Surface};
use geom_brep::intersect::{
    plane_cone_section, plane_plane_section, plane_sphere_section, plane_torus_section,
};
use geom_brep::plane_cylinder_section;
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Tol, Vec3};
use std::fmt::Write as _;

use crate::shared::tol::band;

fn verdict<S: core::fmt::Debug>(got: &Result<S, geom_brep::SectionError>) -> String {
    match got {
        Ok(s) => {
            let d = format!("{s:?}");
            d.split(|c: char| c == '(' || c == ' ' || c == '{')
                .next()
                .unwrap()
                .to_owned()
        }
        Err(geom_brep::SectionError::Escalated(d)) => {
            format!("Escalated:{}", d.predicate.unwrap_or("?"))
        }
        Err(e) => {
            let d = format!("{e:?}");
            format!(
                "Err:{}",
                d.split(|c: char| c == '(' || c == ' ' || c == '{')
                    .next()
                    .unwrap()
            )
        }
    }
}

fn exact_offset(plane: &Frame<f64>, p: Point3<f64>) -> f64 {
    crate::shared::stand_off::from_frame(plane, p)
}

/// Statements of `frame` (origin on the plane): near, exact far ones and
/// generic rounded far ones.
fn statements(frame: &Frame<f64>) -> Vec<(String, Point3<f64>)> {
    let o = frame.origin();
    let n = frame.axis();
    let (u, v) = (frame.u_ref(), frame.v_ref());
    let mut out = vec![("near".to_owned(), o)];
    for t in [1.0, 32.0, 1024.0] {
        // exact when o is the origin
        out.push((format!("exact{t}"), o + Vec3::new(t * n.y, -t * n.x, 0.0)));
        out.push((format!("skew{t}"), o + Vec3::new(t * n.z, 0.0, -t * n.x)));
        out.push((format!("gen{t}"), o + u * (0.9137 * t) + v * (0.4062 * t)));
        out.push((format!("genb{t}"), o + u * (-0.31 * t) - v * (0.95 * t)));
    }
    out
}

fn cone_at(axis: Vec3<f64>, radial: Vec3<f64>, alpha: f64) -> Surface<f64> {
    Surface::Cone {
        frame: Frame::new(Point3::origin(), axis, radial),
        half_angle: geom::HalfAngle::fixture(alpha),
    }
}

#[test]
fn apexgap_battery() {
    let Some(path) = std::env::var_os("APEXGAP_BATTERY") else {
        return;
    };
    let mut out = String::new();
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let radial = (Vec3::unit_x() - axis * axis.x).normalize();
    let side = axis.cross(radial);
    // Cones: planes through, grazing and just off the apex.
    for alpha in [1e-4, 1e-3, 1e-2, 1e-1, 0.5, 1.0] {
        let cone = cone_at(axis, radial, alpha);
        for tau_rel in [
            -0.5, -1e-2, -1e-4, -1e-6, -1e-9, 0.0, 1e-9, 1e-6, 1e-4, 1e-2, 0.5,
        ] {
            let tau = tau_rel * alpha;
            let n = radial * (alpha + tau).cos() - axis * (alpha + tau).sin();
            for off in [
                0.0, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 1e-9, -1e-9, 1e-7, 1e-5,
            ] {
                let plane = Frame::new(Point3::origin() - n * off, n, side);
                for (name, q) in statements(&plane) {
                    let f = plane.with_origin(q);
                    let gap = exact_offset(&f, Point3::origin());
                    for lever in [1.0, 1000.0] {
                        let reach = geom_brep::Reach::fixture(Point3::origin(), lever);
                        let got =
                            plane_cone_section(&Surface::Plane { frame: f }, &cone, &reach, band());
                        let (c, sv) = (axis.dot(n), axis.cross(n).norm());
                        let (sa, ca) = alpha.sin_cos();
                        let (dd, mm) = (sa * sv - ca * c.abs(), sa * sv + ca * c.abs());
                        let _ = writeln!(
                            out,
                            "cone\ta={alpha:e} tau={tau_rel:e}a off={off:e} at={name} lever={lever}\t{gap:e}\t{}\t{dd:e}\t{mm:e}\t{}",
                            verdict(&got),
                            Tol::witness().k()
                        );
                    }
                }
            }
        }
    }
    // Cylinder: a plane along the axis near tangency, and near axis-normal.
    let cyl = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), axis, radial),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    for g in [
        0.0, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 1e-9, -1e-9, 1e-7,
    ] {
        for tilt in [0.0, 1e-12, 1e-9, 1e-6] {
            let n = (radial + axis * tilt).normalize();
            let plane = Frame::new(Point3::origin() + n * (1.0 - g), n, side);
            for (name, q) in statements(&plane) {
                let f = plane.with_origin(q);
                let got = plane_cylinder_section(
                    &Surface::Plane { frame: f },
                    &cyl,
                    &geom_brep::Reach::fixture(Point3::origin(), 2.0),
                    band(),
                );
                let _ = writeln!(
                    out,
                    "cylinder\tg={g:e} tilt={tilt:e} at={name}\t{:e}\t{}",
                    exact_offset(&f, Point3::origin()),
                    verdict(&got)
                );
            }
        }
        for tilt in [0.0, 1e-12, 1e-9, 1e-6] {
            let n = (axis + radial * tilt).normalize();
            let plane = Frame::new(Point3::origin() + n * (0.5 + g), n, side);
            for (name, q) in statements(&plane) {
                let f = plane.with_origin(q);
                let got = plane_cylinder_section(
                    &Surface::Plane { frame: f },
                    &cyl,
                    &geom_brep::Reach::fixture(Point3::origin(), 2.0),
                    band(),
                );
                let _ = writeln!(
                    out,
                    "cylinder-rim\tg={g:e} tilt={tilt:e} at={name}\t{:e}\t{}",
                    exact_offset(&f, Point3::origin()),
                    verdict(&got)
                );
            }
        }
    }
    // Sphere near tangency.
    let sphere = Surface::Sphere {
        frame: Frame::new(Point3::origin(), axis, radial),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    let ns = Vec3::new(0.48, 0.6, -0.64).normalize();
    for g in [
        0.0, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 1e-9, -1e-9, 1e-7, -1e-7,
    ] {
        let plane = Frame::new(
            Point3::origin() + ns * (1.0 - g),
            ns,
            ns.cross(Vec3::unit_z()).normalize(),
        );
        for (name, q) in statements(&plane) {
            let f = plane.with_origin(q);
            let got = plane_sphere_section(&Surface::Plane { frame: f }, &sphere, band());
            let _ = writeln!(
                out,
                "sphere\tg={g:e} at={name}\t{:e}\t{}",
                exact_offset(&f, Point3::origin()),
                verdict(&got)
            );
        }
    }
    // Torus: axis-normal near the cap, axis-in-plane near the spiric's
    // regime edges, and tilted near a tube.
    let torus = Surface::Torus {
        frame: Frame::new(Point3::origin(), axis, radial),
        ring: geom::RingTorus::fixture_at(2.0, 0.5, Tol::witness()),
    };
    for g in [
        0.0, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 1e-9, -1e-9, 1e-7, -1e-7,
    ] {
        for (what, n, at) in [
            ("cap", axis, 0.5 - g),
            ("inner-equator", radial, 1.5 - g),
            ("outer", radial, 2.5 - g),
            ("axis", radial, g),
        ] {
            let plane = Frame::new(Point3::origin() + n * at, n, side);
            for (name, q) in statements(&plane) {
                let f = plane.with_origin(q);
                let got = plane_torus_section(
                    &Surface::Plane { frame: f },
                    &torus,
                    fixture_lever(3.0),
                    band(),
                );
                let _ = writeln!(
                    out,
                    "torus-{what}\tg={g:e} at={name}\t{:e}\t{}",
                    exact_offset(&f, Point3::origin()),
                    verdict(&got)
                );
            }
        }
    }
    // Plane against plane near parallel, far-stated.
    let n1 = Vec3::new(0.48, 0.6, -0.64).normalize();
    let w = n1.cross(Vec3::unit_z()).normalize();
    for theta in [0.0, 1e-15, 1e-13, 1e-11, 1e-9, 1e-7, 1e-5, 1e-3] {
        let n2 = (n1 + w * theta).normalize();
        for gap in [0.0, 1e-9, 1e-3] {
            let a = Frame::new(Point3::new(0.1, 0.2, 0.3), n1, w);
            let b = Frame::new(
                Point3::new(0.1, 0.2, 0.3) + n1 * gap,
                n2,
                n2.cross(Vec3::unit_z()).normalize(),
            );
            for ((na, qa), (_, qb)) in statements(&a).into_iter().zip(statements(&b)) {
                let got = plane_plane_section(
                    &Surface::Plane {
                        frame: a.with_origin(qa),
                    },
                    &Surface::Plane {
                        frame: b.with_origin(qb),
                    },
                    fixture_lever(1.0),
                    Point3::origin(),
                    band(),
                );
                let _ = writeln!(
                    out,
                    "plane-plane\ttheta={theta:e} gap={gap:e} at={na}\t-\t{}",
                    verdict(&got)
                );
            }
        }
    }
    std::fs::write(path, out).unwrap();
}
