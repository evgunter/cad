use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve, test_support::finished};
use std::time::Instant;
use topo::{AtRestBody, Body};
fn rev(pts: Vec<(Point2<f64>, f64)>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), vec![bulge_loop(pts)]).validate(Tol::witness()).unwrap();
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    revolve(&vp, axis, Revolution::Full, Tol::witness()).unwrap().body.into_body()
}
fn ball() -> Body<f64> { rev(vec![(Point2::new(0.0, -0.5), 1.0), (Point2::new(0.0, 0.5), 0.0)]) }
fn donut() -> Body<f64> { rev(vec![(Point2::new(0.6, -0.2), 1.0), (Point2::new(0.6, 0.2), 1.0)]) }
fn placed(b: &Body<f64>, axis: Vec3<f64>, angle: f64, t: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let turned = topo::transform_rigid(b, &geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle), tol)).unwrap();
    let moved = topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(t).unwrap()).unwrap();
    finished("the placed operand", moved, tol)
}
fn main() {
    let which = std::env::args().nth(1).unwrap();
    let tol = Tol::witness();
    let o = Vec3::new(0.0, 0.0, 0.0);
    let ball0 = || placed(&ball(), Vec3::unit_x(), 0.0, o);
    let about = || placed(&donut(), Vec3::new(1.0, 1.0, 0.0), 0.9, Vec3::new(0.05, 0.1, 0.02));
    let (x, y) = match which.as_str() {
        "spline" => (placed(&donut(), Vec3::unit_x(), 0.0, o),
            placed(&ball(), Vec3::new(0.3, 1.0, 0.2), 1.1, Vec3::new(0.42, -0.15, 0.3))),
        "ballabout" => (ball0(), about()),
        "aboutball" => (about(), ball0()),
        _ => panic!(),
    };
    println!("union {which} eps {:e}", tol.eps());
    let t = Instant::now();
    let built = topo::union(&x, &y, tol).expect("builds");
    println!("built in {:?}", t.elapsed());
    let at = &built.body().unwrap().body;
    let g = at.geometric();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
    for (solid, _) in at.solids() {
        let mut faces = at.faces_of_solid(solid).unwrap();
        // STUCKJ_FACES="5v7,6v1": the question over those faces alone.
        if let Ok(f) = std::env::var("STUCKJ_FACES") {
            let want: Vec<String> = f.split(',').map(|k| format!("FaceKey({k})")).collect();
            faces.retain(|k| want.contains(&format!("{k:?}")));
        }
        println!("solid {solid:?} faces {faces:?}");
        let t = Instant::now();
        let e = topo::clearance::embedded(&g, faces, band, budgets);
        println!("RESULT {which} {solid:?}: {:?} in {:?}", e.verdict, t.elapsed());
        println!("REPORT {e:?}");
    }
}
