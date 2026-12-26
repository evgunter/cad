//! **A torus class is read over both whole tori** (`crates/topo/README.md`,
//! `[topo.one-record.token]`): the description bound for two tori holds
//! at every point of both, whatever their axes, not over the region the
//! moving face covers.

#![allow(clippy::expect_used, clippy::panic)]

use crate::revolve_common::{axis_y, donut_profile, validated};
use geom_core::{Band, Point3, RigidMotion, Tol, Turns, UnitVec3};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, ClassReading, FaceKey};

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

fn tori(body: &AtRestBody<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. })))
        .collect()
}

/// **A short torus face within `ε` is refused on a bound past the band.** Pins
/// today's behaviour, a defect filed as
/// `work/honeone/a-torus-class-is-bounded-over-both-whole-tori-not-the-moving-faces-region.md`.
/// The candidate is a quarter turn of the donut profile (`R = 2`, `r =
/// 0.5`) about the sketch `y` axis; the moving face's tube is three
/// hundredths of a radian of it turned `10ε` rad about the world `x` axis,
/// so a point of the ring at angle `φ` moves `10ε · R · sin φ`: under `ε`
/// over the moving face, whose measured cells all hold, and `20ε` at the
/// quarter turn. The class reading refuses the
/// candidate at the whole tori's `2e-8`, undecided, since a bound shows no
/// face off. Moves when that row is fixed: read over the moving face, the
/// candidate holds.
#[test]
fn a_short_torus_face_within_eps_is_refused_past_the_band() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let candidate = tube(std::f64::consts::FRAC_PI_2);
    // `10ε` rad as a fraction of a turn, `1 / round(2π / 10ε)`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let den = (std::f64::consts::TAU / (10.0 * tol.eps())).round() as u64;
    let tilt = RigidMotion::turned(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_x(),
        Turns::new(1, den).expect("a fraction of a turn"),
    );
    let moving = finished(
        "the tilted short tube",
        topo::transform_rigid(&tube(0.03), &tilt).expect("the tilt moves the tube"),
        tol,
    );
    let on = tori(&candidate)[0];
    let faces = tori(&moving);
    assert!(!faces.is_empty(), "the short tube has torus faces");
    for face in faces {
        match topo::test_support::class_reading((&candidate, on), (&moving, face), band) {
            Err(unheld) => match unheld.reading {
                ClassReading::Bounded(diag) => {
                    let m = geom_core::test_support::upper(diag.margin);
                    assert!(
                        m > 10.0 * tol.eps(),
                        "{face:?}: today the whole tori's bound, past the band \
                         (a-torus-class-is-bounded-over-both-whole-tori-…): {m}"
                    );
                }
                other => panic!(
                    "{face:?}: today undecided on the whole tori's bound \
                     (work/honeone/a-torus-class-is-bounded-over-both-whole-tori-not-the-moving-faces-region.md): {other:?}"
                ),
            },
            Ok(()) => panic!(
                "{face:?}: today no record holds; the row \
                 work/honeone/a-torus-class-is-bounded-over-both-whole-tori-not-the-moving-faces-region.md \
                 is fixed, move this pin"
            ),
        }
    }
}
