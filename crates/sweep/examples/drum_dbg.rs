//! PROBE: `drum_dbg <place> <ab|ba>`: the donut O with the moved ball B under one op, or with itself placed.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve, test_support::finished};
use topo::clearance::{Budgets, Embedding, embedded};
fn main() {
    let tol = Tol::witness();
    let a = std::env::args().nth(1).unwrap();
    let axis = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let spin = |v: Vec<(Point2<f64>, f64)>| revolve(&Profile::new(SketchPlane::xy(), vec![bulge_loop(v)]).validate(tol).unwrap(), axis(), Revolution::Full, tol).unwrap().body.into_body();
    let ball = spin(vec![(Point2::new(0.0, -0.5), 1.0), (Point2::new(0.0, 0.5), 0.0)]);
    let donut = spin(vec![(Point2::new(0.6, -0.2), 1.0), (Point2::new(0.6, 0.2), 1.0)]);
    let place = |b: &topo::Body<f64>, about: Vec3<f64>, angle: f64, by: Vec3<f64>| {
        let r = Affine3::rotation_about_axis(Point3::origin(), about, angle);
        topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::from_parts(r.linear, r.translation + by), tol)).unwrap()
    };
    let _ = &ball;
    let cyl = sweep::extrude(
        &Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, -1.0)), vec![profile::circle(Point2::new(0.0, 0.0), 0.5, tol).unwrap().into()]).validate(tol).unwrap(),
        sweep::Extrusion::Distance { depth: 2.0, side: sweep::ExtrudeSide::Along }, tol).unwrap().body.into_body();
    let places = [
        (0.0, Vec3::unit_x(), Vec3::new(0.45, 0.1, 0.05)), (1.570_796_3, Vec3::unit_x(), Vec3::new(0.3, 0.2, 0.1)),
        (0.7, Vec3::unit_x(), Vec3::new(0.1, 0.35, 0.2)), (1.1, Vec3::new(0.3, 1.0, 0.2).normalize(), Vec3::new(0.42, -0.15, 0.3)),
        (0.4, Vec3::unit_y(), Vec3::new(0.6, 0.0, 0.0)), (0.9, Vec3::new(1.0, 1.0, 0.0).normalize(), Vec3::new(0.05, 0.1, 0.02)),
    ];
    let (ang, about, by) = places[a.parse::<usize>().unwrap()];
    let drum = finished("drum", cyl, tol);
    let moved = finished("moved", place(&donut, about, ang, by), tol);
    let ab = std::env::args().nth(2).unwrap() == "ab";
    let t = std::time::Instant::now();
    let got = if ab { topo::union(&drum, &moved, tol) } else { topo::union(&moved, &drum, tol) };
    println!("{a} built {} in {:.0?}", got.is_ok(), t.elapsed());
}
