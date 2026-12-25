//! **A wall in two faces far apart is cut in one section**: a rod with a deep
//! groove round its middle keeps two short stretches of one cylinder, and a
//! plane leaning off the axis by about the band cuts both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use topo::Body;

/// The rod's half length, and how much of its wall each end keeps.
const HALF: f64 = 20.0;
const KEPT: f64 = 0.5;

fn rod(radius: f64, z: (f64, f64), tol: Tol) -> Body<f64> {
    let rim = vec![
        (Point2::new(radius, 0.0), 1.0),
        (Point2::new(-radius, 0.0), 1.0),
    ];
    let rod = sweep::test_support::prism(rim, z.1 - z.0, tol);
    let up = geom_core::Affine3::translation(Vec3::new(0.0, 0.0, z.0));
    topo::transform_rigid(&rod, &geom_core::test_support::rigid(&up, tol)).unwrap()
}

fn grooved(tol: Tol) -> topo::AtRestBody<f64> {
    let inner = HALF - KEPT;
    let finished = |b| topo::finish(topo::Built::of(b), tol).unwrap();
    let washer = topo::subtract(
        &finished(rod(2.0, (-inner, inner), tol)),
        &finished(rod(0.5, (-HALF, HALF), tol)),
        tol,
    )
    .unwrap();
    let washer = washer.body().unwrap().body.clone();
    let cut = topo::subtract(&finished(rod(1.0, (-HALF, HALF), tol)), &washer, tol).unwrap();
    cut.body().unwrap().body.clone()
}

#[test]
fn zz_two_stretches() {
    let tol = Tol::witness();
    let body = grooved(tol);
    let zero = Band::linear(tol).unwrap().zero();
    for x in [0.0, 0.3, 0.7] {
        for k in -4..14 {
            let tilt = zero * 2f64.powi(k);
            let n = Vec3::new(1.0, 0.0, tilt);
            let plane =
                topo::test_support::split_plane(Point3::new(x, 0.0, 0.0), n / n.norm(), tol);
            let got = topo::splitting::split(&body, &plane, tol);
            let got = match got {
                Ok(_) => "splits".to_owned(),
                Err(e) => format!("{e:?}").chars().take(220).collect(),
            };
            println!("ZZT x{x} tilt {:.3} zeros: {got}", tilt / zero);
        }
    }
}
