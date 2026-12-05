//! **A torus face is read against a torus record over itself alone**
//! (topo's README `[topo.one-record.kept]`).
//!
//! Two tubes of one donut profile (`R = 2`, `r = 0.5`) about the sketch
//! `y` axis: the candidate's, a quarter turn from the profile's own
//! plane, and the moving face's, a tenth of a radian of it turned
//! `10 ε` rad about the world `x` axis, the line the profile's plane
//! meets the ring's at the turn's start. A point of the ring at angle
//! `φ` from there moves `10 ε · R · sin φ`: by `20 ε` at the quarter
//! turn, where the candidate's face ends and the two tori part past the
//! band; by under `2 ε` over the moving face, inside the escalation
//! band. So the moving face reads the candidate's record in band over
//! itself, not apart: the candidate is passed over undecided. Red where
//! the reading also takes the candidate's own face's points (which reach
//! out to where the tori part) and rules the candidate out definitely.

#![allow(clippy::expect_used, clippy::panic)]

use crate::revolve_common::{axis_y, donut_profile, validated};
use geom_core::{Band, Point3, RigidMotion, Tol, Turns, UnitVec3};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, FaceKey};

fn tube(angle: f64) -> AtRestBody<f64> {
    let body = revolve(
        &validated(vec![donut_profile()]),
        axis_y(),
        Revolution::Partial(angle),
        Tol::witness(),
    )
    .expect("the tube revolves")
    .body;
    finished("a tube", body, Tol::witness())
}

/// The tube's torus faces (the profile's two arcs each turn one).
fn torus_faces(body: &AtRestBody<f64>) -> Vec<FaceKey> {
    let tori: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. })))
        .collect();
    assert!(!tori.is_empty(), "the tube has torus faces");
    tori
}

#[test]
fn a_short_torus_face_reads_a_long_ones_record_in_band_over_itself() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let candidate = tube(std::f64::consts::FRAC_PI_2);
    // `10 ε` rad as a fraction of a turn, `1 / round(2π / 10ε)`: at
    // ε = 1e-9 that is `1 / 628 318 531`, to a part in a billion.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let den = (std::f64::consts::TAU / (10.0 * tol.eps())).round() as u64;
    let tilt = RigidMotion::turned(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_x(),
        Turns::new(1, den).expect("a fraction of a turn"),
    );
    let short = tube(0.1);
    let moving = finished(
        "the tilted short tube",
        topo::transform_rigid(&short, &tilt).expect("the tilt moves the tube"),
        tol,
    );
    let on = torus_faces(&candidate)[0];
    for face in torus_faces(&moving) {
        let read = topo::test_support::rule_reading((&moving, face), (&candidate, on), band);
        assert_eq!(
            read, "Undecided",
            "{face:?}: the short face stands under 2 ε off the candidate's torus over itself"
        );
    }
}
