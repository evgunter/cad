//! Scratch probe (main only): a short torus face tilted 10ε rad against a
//! quarter-turn tube, through main's class reading.
#![allow(clippy::expect_used, clippy::panic)]

use crate::revolve_common::{axis_y, donut_profile, validated};
use geom_core::{Band, Point3, RigidMotion, Tol, Turns, UnitVec3};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, FaceKey};

fn tube(angle: f64) -> AtRestBody<f64> {
    let body = revolve(&validated(vec![donut_profile()]), axis_y(), Revolution::Partial(angle), Tol::witness())
        .expect("the tube revolves")
        .body;
    finished("a tube", body, Tol::witness())
}

fn tori(body: &AtRestBody<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. })))
        .collect()
}

#[test]
#[ignore = "scratch probe"]
fn probe_torus_tilted() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("band");
    let candidate = tube(std::f64::consts::FRAC_PI_2);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let den = (std::f64::consts::TAU / (10.0 * tol.eps())).round() as u64;
    let tilt = RigidMotion::turned(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x(), Turns::new(1, den).unwrap());
    let moving = finished("tilted", topo::transform_rigid(&tube(0.1), &tilt).unwrap(), tol);
    let on = tori(&candidate)[0];
    for f in tori(&moving) {
        let read = topo::test_support::class_reading_scratch((&candidate, on), (&moving, f), band);
        println!("PROBE torus-tilted {f:?} | {}", read.chars().take(500).collect::<String>());
    }
}
