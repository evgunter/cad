//! **What the glue door does with a face whose distance from the touch, less
//! the strip, lies in the band** ([`super::both_reach_a_touch`]).
#![allow(clippy::unwrap_used, clippy::panic)]

use super::refusal_routes::DeclarationRead;
use super::{BooleanError, coaxial_circle_typed, second_order_strip};
use crate::faces_meet::{faces_meet, meet_ball};
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
use crate::{Body, FaceKey};
use geom_core::{Band, Point3, Tol, Vec3};

/// The torus `R = 2`, `r = 0.5` about `z`, its patch about the outer equator.
fn ring() -> (Body<f64>, FaceKey) {
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    let us = (-0.5, 0.5);
    crate::boxes::tests::torus_wall(Point3::origin(), z, x, 2.0, 0.5, us, (-1.0, 1.0))
}

/// **A face that is not shown clear of the touch keeps the pose's refusal.**
/// A wall stands three ε outside a ring's outer equator, so whether the two
/// carriers touch along it is undecided. The wall begins above the equator, at
/// the strip and a rest. With a rest between ε and Kε the wall is not shown
/// clear, and the pose's own escalation refuses. With one past the band it is,
/// and nothing is said of such a circle. Red where a rest in the band clears the
/// face.
#[test]
fn a_wall_short_of_clear_of_the_touch_keeps_the_poses_refusal() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (eps, far) = (band.zero(), band.escalate());
    let (torus, tube) = ring();
    let radius = 2.5 + 3.0 * eps;
    for (rest, clear) in [((eps * far).sqrt(), false), (4.0 * far, true)] {
        let wall = |from: f64| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame::canonical(radius);
            let face = cyl_wall_sheet(&mut body, frame, (-0.4, 0.4), (from, from + 1.0), tol);
            (body, face)
        };
        // The wall's rest past the strip, as the door reads it off its cover.
        let rests = |from: f64| {
            let (body, face) = wall(from);
            let shared = faces_meet((&torus, tube), (&body, face), band).unwrap();
            let [a, b] = [(&torus, tube), (&body, face)].map(|(b, f)| surface(b, f));
            let sites = geom_brep::coaxial_touch_sites(&a, &b);
            let [site] = &sites[..] else {
                panic!("one parallel to touch along: {sites:?}");
            };
            let around = geom::cover::Around::Circle(site.parallel);
            shared.covers[1].nearest_about(&around) - second_order_strip(site.parting, band)
        };
        let from = 0.1 + rest - rests(0.1);
        let read = rests(from);
        assert!(
            (read - rest).abs() < 0.1 * rest,
            "a rest of {rest:e}: {read:e}"
        );

        let (body, face) = wall(from);
        let shared = faces_meet((&torus, tube), (&body, face), band).unwrap();
        let reach = meet_ball(&shared.meet).unwrap();
        let (a, b) = (surface(&torus, tube), surface(&body, face));
        let got = coaxial_circle_typed((&a, &b), &shared, reach, DeclarationRead::Moot, band);
        if clear {
            assert!(
                matches!(got, Ok(geom_brep::CoaxialRead::Unread)),
                "clear of the touch: {got:?}"
            );
        } else {
            assert!(
                matches!(got, Err(BooleanError::Escalated(_))),
                "not shown clear: {got:?}"
            );
        }
    }
}

fn surface(body: &Body<f64>, face: FaceKey) -> geom::Surface<f64> {
    body.proven_face(face).surface().unwrap().clone()
}
