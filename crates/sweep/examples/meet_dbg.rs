//! PROBE: the moved ball against the donut, one torus/sphere pair.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve, test_support::finished};
use topo::clearance::{Budgets, embedded};
fn main() {
    let tol = Tol::witness();
    let axis = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let spin = |v: Vec<(Point2<f64>, f64)>| revolve(&Profile::new(SketchPlane::xy(), vec![bulge_loop(v)]).validate(tol).unwrap(), axis(), Revolution::Full, tol).unwrap().body.into_body();
    let ball = spin(vec![(Point2::new(0.0, -0.5), 1.0), (Point2::new(0.0, 0.5), 0.0)]);
    let donut = spin(vec![(Point2::new(0.6, -0.2), 1.0), (Point2::new(0.6, 0.2), 1.0)]);
    let r = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, 1.0, 0.2), 1.1);
    let ball = topo::transform_rigid(&ball, &geom_core::test_support::rigid(&Affine3::from_parts(r.linear, r.translation + Vec3::new(0.42, -0.15, 0.3)), tol)).unwrap();
    let got = topo::intersect(&finished("d", donut, tol), &finished("b", ball, tol), tol);
    let Ok(topo::BooleanResult::Body(out)) = got else { println!("no body: {got:?}"); return };
    let body = out.body.into_body();
    let of = topo::geometric(&body, tol).unwrap();
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let pair: Vec<_> = faces.into_iter().filter(|f| ["FaceKey(3v1)", "FaceKey(11v5)"].contains(&format!("{f:?}").as_str())).collect();
    let r = embedded(&of, pair, Band::linear(tol).unwrap(), Budgets { max_cell_pairs: 1 << 16, ..Budgets::MIN_SEPARATION });
    println!("{} splits {:?}", r.receipt.splits, r.verdict);
}
