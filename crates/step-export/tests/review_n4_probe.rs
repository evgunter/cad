//! Review probe, never for main: writes many spheroid bodies with their
//! kernel surface beside them, for `review/check.py` and `review/occ.py`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common::{self, stretched, unit_ball, unit_zone};
use geom::Surface;
use geom_core::{Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::fmt::Write as _;
use step_export::{StepOptions, step_string};
use sweep::Revolution;
use topo::Body;

fn cut(outer: (f64, f64)) -> Body<f64> {
    let tol = Tol::witness();
    let wide = (-2.0, 2.0);
    let block = common::brick(wide, outer, wide, tol);
    let cut = topo::subtract(
        &common::at_rest(&block),
        &common::at_rest(&unit_ball(Revolution::Full)),
        tol,
    );
    (*cut.unwrap().body().unwrap().body).clone()
}

#[test]
fn write_review_files() {
    let Ok(out) = std::env::var("REVIEW_OUT") else { return };
    let ratios = [1e-6, 1e-3, 0.1, 0.7, 1.0 - 1e-15, 1.0, 1.0 + 1e-15, 1.0 + 1e-12, 1.4, 10.0, 1e3, 1e6];
    let bodies = [
        ("whole", unit_ball(Revolution::Full)),
        ("wedge", unit_ball(Revolution::Partial(4.0))),
        ("zone", unit_zone(Revolution::Full)),
        ("band", unit_zone(Revolution::Partial(2.0))),
        ("cap", sweep::test_support::revolved_about_y(vec![
            (geom_core::Point2::new(0.0, -1.0), 5.0_f64.sqrt() - 2.0),
            (geom_core::Point2::new(0.8, -0.6), 0.0),
            (geom_core::Point2::new(0.0, -0.6), 0.0),
        ], Revolution::Full, Tol::witness())),
        ("pit", cut((-2.0, 0.0))),
        ("cavity", cut((-2.0, 2.0))),
    ];
    for (name, body) in &bodies {
        for pose in 0..3 {
            let mut b = body.clone();
            let mut o = Point3::origin();
            let mut k = Vec3::unit_y();
            if pose > 0 {
                let by = if pose == 1 { Vec3::new(3.0, -2.0, 5.0) } else { Vec3::new(-731.25, 500.5, 77.7) };
                for (about, angle) in [(UnitVec3::exact_x(), 2.3), (UnitVec3::exact_z(), -0.4)] {
                    let turn = RigidMotion::rotation(about, angle).unwrap();
                    b = topo::transform_rigid(&b, &turn).unwrap();
                    k = turn.linear() * k;
                }
                b = topo::transform_rigid(&b, &RigidMotion::translation(by).unwrap()).unwrap();
                o = o + by;
            }
            for (i, ratio) in ratios.iter().enumerate() {
                let tag = format!("{name}-{pose}-{i}");
                let made = std::panic::catch_unwind(|| stretched(&common::at_rest(&b), (o, k), *ratio));
                let Ok(s) = made else { println!("NOFIXTURE {tag}"); continue };
                let opts = StepOptions { product_name: "p".into(), uncertainty_m: Some(1e-9), ..StepOptions::default() };
                let text = match step_string(&s, &opts, Tol::witness()) {
                    Ok(t) => t,
                    Err(e) => { println!("REFUSED {tag}: {e}"); continue }
                };
                std::fs::write(format!("{out}/{tag}.step"), text).unwrap();
                let mut side = format!("ratio {ratio:?}\n");
                let (faces, _) = common::walk_order(&s);
                for key in faces {
                    if let Surface::Spheroid { radii, frame } = s.face_surface(key).unwrap() {
                        let (p, a, u) = (frame.origin(), frame.axis(), frame.u_ref());
                        let sense = s.get_face(key).unwrap().sense.same_sense();
                        writeln!(side, "sph {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {sense}",
                            p.x, p.y, p.z, a.x, a.y, a.z, u.x, u.y, u.z, radii.equatorial_radius(), radii.polar_radius()).unwrap();
                    }
                }
                std::fs::write(format!("{out}/{tag}.txt"), side).unwrap();
            }
        }
    }
}
