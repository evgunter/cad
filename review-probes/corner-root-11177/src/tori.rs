// B5's row, `a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region`,
// its body copied out of sweep's suite, to run on two trees.
use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use profile::test_support::bulge_loop;
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, Revolution, revolve};
use topo::{AtRestBody, Body};
fn torus(big_r: f64, r: f64) -> AtRestBody<f64> {
    let lp = bulge_loop(vec![(Point2::new(big_r, -r), 1.0), (Point2::new(big_r, r), 1.0)]);
    let t = revolve(&profile::Profile::new(profile::SketchPlane::xy(), vec![lp]).validate(Tol::witness()).unwrap(), sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: geom_core::Vec2::new(0.0, 1.0) }, Revolution::Full, Tol::witness()).expect("revolves").body;
    finished("the torus", t, Tol::witness())
}
fn framed_bar(o: Point3<f64>, d: Vec3<f64>, t0: f64, t1: f64, w: f64) -> Body<f64> {
    let d = d.normalize();
    let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    let v = d.cross(u);
    let h = w / 2.0;
    let lp = ProfileLoop::polygon([Point2::new(-h, -h), Point2::new(h, -h), Point2::new(h, h), Point2::new(-h, h)]);
    let start = o + d * t0;
    let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(&Affine3::from_parts(Mat3::from_cols(u, v, d), start - Point3::origin()), Tol::witness()));
    let vp = profile::Profile::new(plane, vec![lp]).validate(Tol::witness()).expect("validates");
    sweep::extrude(&vp, Extrusion::straight(t1 - t0, ExtrudeSide::Along), Tol::witness()).expect("extrudes").body.into_body()
}
pub fn b5_pads() {
    let tol = Tol::witness();
    let placed = |&(big, small, at): &(f64, f64, Vec3<f64>)| finished("t", topo::transform_rigid(&torus(big, small), &geom_core::test_support::rigid(&Affine3::translation(at), tol)).unwrap(), tol);
    let union = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| topo::union(a, b, tol).unwrap().body().unwrap().body.clone();
    let tori = [(2.0, 0.5, Vec3::new(0.0, 0.0, 0.0)), (2.0, 0.5, Vec3::new(-0.7, 0.0, 5.0)), (2.0, 0.5, Vec3::new(-895.0, 0.0, 5.7))].iter().map(placed).reduce(|a, b| union(&a, &b)).unwrap();
    let bar = finished("bar", framed_bar(Point3::new(0.3, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), 0.0, 900.6, 12.0), tol);
    let body = union(&tori, &bar).into_body();
    let n = *topo::test_support::rotate_shell_faces(&mut body.clone(), 0).iter().max().unwrap();
    let pads: Vec<f64> = (0..n).map(|k| {
        let mut b = body.clone();
        topo::test_support::rotate_shell_faces(&mut b, k);
        topo::mass_properties(&finished("m", Body::clone(&b), tol), tol, topo::test_support::pinned_resolution(tol)).expect("measures").enclosure.volume_pad
    }).collect();
    let max = pads.iter().copied().fold(0.0, f64::max);
    let ratio = max / pads.iter().copied().fold(f64::INFINITY, f64::min);
    println!("B5 eps {:e}: {ratio}x apart (pinned 2.52), widest {max:e} (pinned 8.55e-5); {pads:?}", tol.eps());
}
