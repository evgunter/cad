//! PROBE: `rim_dbg <corner|ring> <0..3>`: ellipse_torus's rim crossing, one op.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Point2, Point3, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::Body;
const DRUM_RADIUS: f64 = 0.5;
const TILT: f64 = 0.3;

fn drum_lower() -> Body<f64> {
    let tol = Tol::witness();
    let r = DRUM_RADIUS;
    let cylinder = sweep::test_support::prism(
        vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)],
        1.0,
        tol,
    );
    let cylinder = sweep::test_support::finished("the cylinder", cylinder, tol);
    let plane = topo::splitting::SplitPlane {
        origin: Point3::new(0.0, 0.0, 0.5),
        normal: UnitVec3::new(
            Vec3::new(TILT.sin(), 0.0, TILT.cos()),
            topo::PoseQueryRead::UnitNorm,
            Band::linear(tol).expect("the witness tolerance forms a band"),
        )
        .expect("a cut normal has a length"),
    };
    let result = topo::splitting::split(&cylinder, &plane, tol).expect("the tilted cut splits");
    let topo::splitting::SplitPart::Body(below) = result.below else {
        panic!("the cut leaves material below");
    };
    below.into_body()
}

fn donut(big: f64, small: f64, c: Vec3<f64>, axis: Vec3<f64>) -> Body<f64> {
    let at_origin = revolved_about_y(
        vec![
            (Point2::new(big, -small), 1.0),
            (Point2::new(big, small), 1.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    let y = Vec3::new(0.0, 1.0, 0.0);
    let a = axis.normalize();
    let turned = if y.cross(a).norm() < 1e-15 {
        at_origin
    } else {
        let turn = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            y.cross(a).normalize(),
            y.dot(a).acos(),
        );
        topo::transform_rigid(
            &at_origin,
            &geom_core::test_support::rigid(&turn, Tol::witness()),
        )
        .expect("a rotation is rigid")
    };
    topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(c).unwrap())
        .expect("a translation is rigid")
}

fn corner_torus(big: f64, small: f64, phi: f64, gap: f64) -> Body<f64> {
    let (st, ct) = TILT.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let x = DRUM_RADIUS * cp;
    let rim = Vec3::new(x, DRUM_RADIUS * sp, 0.5 - x * TILT.tan());
    let wall = Vec3::new(cp, sp, 0.0);
    let cut = Vec3::new(st, 0.0, ct);
    let d = (wall + cut).normalize();
    let t = cut.cross(wall).normalize();
    let e = d.cross(t).normalize();
    let e = if e.dot(wall) < 0.0 { -e } else { e };
    donut(big, small, rim + d * (small + gap) + e * big, d)
}

fn main() {
    let tol = Tol::witness();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let b = if a[0] == "corner" { corner_torus(0.3, 0.05, 1.05, -1e-3) } else { donut(0.45, 0.1, Vec3::new(0.0, 0.0, 0.5), Vec3::new(0.0, 0.0, 1.0)) };
    let (x, y) = (&sweep::test_support::finished("a", drum_lower(), tol), &sweep::test_support::finished("b", b, tol));
    let r = match a[1].as_str() { "0" => topo::boolean::union(x, y, tol), "1" => topo::boolean::intersect(x, y, tol), "2" => topo::boolean::subtract(x, y, tol), _ => topo::boolean::subtract(y, x, tol) };
    println!("{a:?} built {}", r.is_ok());
}
