#![allow(warnings)]
use core::f64::consts::{FRAC_PI_2, PI, SQRT_2};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use topo::{AtRestBody, BooleanError, BooleanResult};
fn rod(spin: f64, z: (f64, f64)) -> AtRestBody<f64> {
    rod_of(1.0, spin, z)
}
fn mitred(spin: f64) -> AtRestBody<f64> {
    mitred_off(spin, 0.0, 0.0)
}
fn mitred_off(spin: f64, eta: f64, shift: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -PI / 4.0 + eta);
    let slab = brick((-50.0, 50.0), (-50.0, 50.0), (-100.0, shift), tol);
    let under = finished(
        "the half-space under z = x",
        topo::transform_rigid(&slab, &geom_core::test_support::rigid(&tilt, tol)).unwrap(),
        tol,
    );
    match topo::subtract(&rod(spin, (-3.0, 3.0)), &under, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the mitred rod builds: {other:?}"),
    }
}
fn crossing(spin: f64, x0: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    finished(
        "the crossing rod",
        topo::transform_rigid(
            &rod(spin, (x0, 3.0)),
            &geom_core::test_support::rigid(&m, tol),
        )
        .unwrap(),
        tol,
    )
}
fn rod_of(r: f64, spin: f64, (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let rod = sweep::test_support::prism_at(
        vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)],
        z0,
        z1 - z0,
        tol,
    );
    let rod = finished("the rod", rod, tol);
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), spin);
    finished(
        "the spun rod",
        topo::transform_rigid(&rod, &geom_core::test_support::rigid(&m, tol)).unwrap(),
        tol,
    )
}
fn main() {
    let tol = Tol::witness();
    let (a, b) = (mitred(0.0), crossing(0.0, 0.5));
    let (r, rec) = geom_core::k_stats::detached(|| topo::union(&a, &b, tol));
    println!("{}", r.is_ok());
    for name in [
        geom_brep::WithinBandRead::Within.erased(),
        geom_brep::EdgeFacePose::PlaneOffset.erased(),
    ] {
        let n: Vec<String> = rec
            .recorded()
            .verdicts
            .iter()
            .filter(|v| v.predicate == name)
            .map(|v| format!("{v:?}").chars().take(200).collect())
            .collect();
        println!("{name:?} {} {:?}", n.len(), n.first());
    }
}
