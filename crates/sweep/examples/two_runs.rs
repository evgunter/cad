//! PROBE: a pipe and a rod just off its seam ruling, asked pair by pair.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::{Extrusion, ExtrudeSide, extrude, test_support::finished};
use topo::clearance::{Budgets, embedded};
fn cyl(r: f64, z: (f64, f64)) -> topo::Body<f64> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(0.0, 0.0), r, tol).unwrap();
    let p = Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)), vec![lp.into()]).validate(tol).unwrap();
    extrude(&p, Extrusion::Distance { depth: z.1 - z.0, side: ExtrudeSide::Along }, tol).unwrap().body.into_body()
}
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let (y0, r, spin) = (a[0], a[1], a[2]);
    let tol = Tol::witness();
    let put = |b: &topo::Body<f64>, m: Affine3<f64>| topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol)).unwrap();
    let o = Point3::origin();
    // The pipe about x, turned about its own axis by `spin` degrees.
    let pipe = put(&put(&cyl(1.0, (-2.0, 2.0)), Affine3::rotation_about_axis(o, Vec3::unit_z(), spin.to_radians())), Affine3::rotation_about_axis(o, Vec3::unit_y(), core::f64::consts::FRAC_PI_2));
    let rod = put(&cyl(r, (0.0, 2.0)), Affine3::translation(Vec3::new(0.0, y0, 0.0)));
    let got = topo::union(&finished("pipe", pipe, tol), &finished("rod", rod, tol), tol);
    let Ok(topo::BooleanResult::Body(out)) = got else { println!("no body: {got:?}"); return };
    let body = out.body.into_body();
    let of = topo::geometric(&body, tol).unwrap();
    let band = Band::linear(tol).unwrap();
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let budgets = || Budgets { max_cell_pairs: 1 << 16, ..Budgets::MIN_SEPARATION };
    let kind = |f| format!("{:?}", body.face_surface(f).unwrap().kind());
    for (i, &a) in faces.iter().enumerate() { for &b in &faces[i + 1..] {
        let t = std::time::Instant::now();
        let r = embedded(&of, vec![a, b], band, budgets());
        println!("{a:?} {} {b:?} {} {} splits {:.1}s {:?}", kind(a), kind(b), r.receipt.splits, t.elapsed().as_secs_f64(), r.verdict);
    } }
}
