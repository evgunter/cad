//! Review probe (not for merge): the filed rows' kernel refusals.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::Revolution;
use sweep::test_support::{extruded, finished, revolved_about_y};
use topo::{AtRestBody, subtract};

fn tol() -> Tol {
    Tol::witness()
}

fn cylinder() -> AtRestBody<f64> {
    let verts = [(0.0, 0.0), (2.0, 0.0), (2.0, 4.0), (0.0, 4.0)]
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    finished("cyl", revolved_about_y(verts, Revolution::Full, tol()), tol())
}

/// The V-trench, keel on the ruling at angle `psi` about y from +z, y in [-0.5, 4.5].
fn trench(psi: f64) -> AtRestBody<f64> {
    let tri = bulge_loop(
        [(0.0, 2.0), (0.6, 0.5), (-0.6, 0.5)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let b = extruded(SketchPlane::xy_at(Point3::new(0.0, 0.0, -4.5)), vec![tri], 5.0, tol());
    let b = finished("prism", b, tol());
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), psi)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), core::f64::consts::FRAC_PI_2);
    let moved = topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap();
    finished("trench", moved, tol())
}

#[test]
fn review_b_keel_on_rulings() {
    let cyl = cylinder();
    let mut out = String::new();
    for (what, psi) in [
        ("x=0,z=2", 0.0),
        ("x=-2,z=0", -core::f64::consts::FRAC_PI_2),
        ("seam x=2,z=0", core::f64::consts::FRAC_PI_2),
    ] {
        let t = trench(psi);
        let got = subtract(&cyl, &t, tol());
        out += &format!("REVIEWB {what}: {:?}\n", got.as_ref().map(|r| match r {
            topo::BooleanResult::Body(b) => format!(
                "body, rows {:?}",
                b.coincidences.iter().map(|r| (r.site, r.cells)).collect::<Vec<_>>()
            ),
            _ => "other".to_string(),
        }));
    }
    panic!("{out}");
}
