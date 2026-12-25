//! **A sphere's cap with poles on its loop, and the sheets whose loops
//! encode no side**: which of check 6 and the checks after it holds the
//! bit of each.
//!
//! A plane cuts a ball in one circle, which both halves share. Where the
//! circle passes one pole or none, the half that holds the other pole is
//! told from the half that does not, and check 6 reads each. Where it
//! passes both, neither half holds one: the loop encodes no side, check 6
//! passes the face, and what reads its bit is the measure.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/validate.rs",
    "crates/topo/src/spline_trim.rs",
    "crates/topo/src/spline_trim/",
    "crates/topo/src/props.rs",
    "crates/geom-brep/src/props/",
    "crates/sweep/tests/revolve_common/",
];

use crate::revolve_common::{football, validated};
use geom::Surface;
use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{ball_poled, brick, finished};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, BooleanResult, FaceKey, ValidationError};

/// The faces of `body` on a sphere or a spindle's sheet.
fn round_faces(body: &Body<f64>) -> Vec<FaceKey> {
    let faces = body.faces().map(|(face, _)| face);
    faces
        .filter(|&face| {
            matches!(
                body.face_surface(face),
                Ok(Surface::Sphere { .. } | Surface::Spindle { .. })
            )
        })
        .collect()
}

/// The one round face of `body`, which is sound, and what tier 3 finds with
/// that face alone turned.
fn turned(what: &str, body: &Body<f64>) -> (FaceKey, Result<(), Vec<ValidationError>>) {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
    let [face] = round_faces(body)[..] else {
        panic!("{what}: one round face")
    };
    let body = body.flipped_face_sense_for_tests(face, tol).unwrap();
    (face, topo::validate_geometric(&body, tol))
}

/// The half space past the plane through `at` whose normal leans `lean` from
/// `z` toward `x`, as far as a ball reaches.
fn half_space(at: Vec3<f64>, lean: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let level = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0), tol);
    let leant = RigidMotion::rotation(UnitVec3::exact_y(), lean).unwrap();
    let leant = topo::transform_rigid(&level, &leant).unwrap();
    let there = RigidMotion::translation(at).unwrap();
    let there = topo::transform_rigid(&leant, &there).unwrap();
    finished("the half space", there, tol)
}

/// Both halves of the unit ball about `z`, cut by that plane.
fn halves(at: Vec3<f64>, lean: f64) -> [Body<f64>; 2] {
    let tol = Tol::witness();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let ball = finished("the ball", ball_poled(1.0, Vec3::zero(), z, tol), tol);
    let half_space = half_space(at, lean);
    let half = |out: BooleanResult<f64>| match out {
        BooleanResult::Body(out) => Body::clone(&out.body),
        BooleanResult::Empty => panic!("a half is empty"),
    };
    [
        half(topo::intersect(&ball, &half_space, tol).unwrap()),
        half(topo::subtract(&ball, &half_space, tol).unwrap()),
    ]
}

/// **Both halves of a ball cut through one pole or through none are read**:
/// each is sound as built and named when its cap is turned, the half that
/// holds the other pole and the half that does not.
///
/// *Breaks if* a loop with one pole on it is read as the bounded piece of
/// the chart, which calls the larger half inverted, or passes unread.
#[test]
fn each_half_of_a_ball_is_read_through_one_pole_or_none() {
    let pole = Vec3::new(0.0, 0.0, 1.0);
    for (what, at, lean) in [
        ("a sliver at the pole", pole, 0.05),
        ("through the pole", pole, 0.6),
        ("near the meridian plane", pole, 1.3),
        ("a pole in each half", Vec3::new(0.1, 0.0, 0.1), 0.6),
        ("both poles in one half", Vec3::new(0.5, 0.0, 0.0), 1.4),
    ] {
        for half in halves(at, lean) {
            let (face, found) = turned(what, &half);
            let found = found.expect_err(what);
            let named = ValidationError::CurvedSenseInverted { face };
            assert!(found.contains(&named), "{what}: {found:?}");
        }
    }
}

/// **A loop through both poles encodes a side where it bounds more than
/// itself**: a half ball with a hole or a peg in its round face, and a ball
/// less a cap at each pole, whose one loop passes each pole twice, are sound
/// as built and named when turned.
///
/// *Breaks if* such a face passes as one whose loop encodes no side.
#[test]
fn a_loop_through_both_poles_with_more_to_bound_is_named_when_turned() {
    let tol = Tol::witness();
    let named = |what: &str, body: &Body<f64>| {
        let (face, found) = turned(what, body);
        let found = found.expect_err(what);
        let named = ValidationError::CurvedSenseInverted { face };
        assert!(found.contains(&named), "{what}: {found:?}");
    };
    let body = |out: BooleanResult<f64>| match out {
        BooleanResult::Body(out) => out.body,
        BooleanResult::Empty => panic!("a body is empty"),
    };
    let peg = brick::<f64>((0.3, 2.0), (-0.11, 0.1), (-0.12, 0.13), tol);
    let peg = finished("the peg", peg, tol);
    let [half, _] = halves(Vec3::zero(), core::f64::consts::FRAC_PI_2);
    let half = finished("the half ball", half, tol);
    let holed = body(topo::subtract(&half, &peg, tol).unwrap());
    named("the half ball with a hole", &holed);
    let pegged = body(topo::union(&half, &peg, tol).unwrap());
    named("the half ball with a peg", &pegged);

    let pole = Vec3::new(0.0, 0.0, 1.0);
    let [_, less_one] = halves(pole, 0.6);
    let less_one = finished("the ball less a cap", less_one, tol);
    let other = half_space(-pole, core::f64::consts::PI - 0.5);
    let less_both = body(topo::subtract(&less_one, &other, tol).unwrap());
    named("the ball less both caps", &less_both);
}

/// **A horn's bit is held wherever its cusp is**: inside the face, as the tip
/// of the edge that closes it round; on its boundary, reached from one end of
/// the chart or from both; and off it. From both the loop encodes no side and
/// the measure reads the bit. Else the turned face is named once: by check 6,
/// or by the pcurve pass where the turn at the cusp leaves the loop open.
///
/// *Breaks if* the chart's two ends are told apart by where they are, which
/// on a horn is one place: a face that reaches the cusp once would pass
/// unread, and one that reaches it from both ends refuse as it is built.
#[test]
fn a_horns_bit_is_held_wherever_its_cusp_is() {
    let axis = RevolveAxis {
        origin: Point2::origin(),
        dir: Vec2::new(0.0, 1.0),
    };
    let needle = || crate::revolve_common::needle_tip(core::f64::consts::FRAC_PI_2);
    let quarter = -(core::f64::consts::PI / 8.0).tan();
    let whole = bulge_loop(vec![
        (Point2::new(0.0, 0.0), quarter),
        (Point2::new(1.0, 1.0), quarter),
        (Point2::new(2.0, 0.0), quarter),
        (Point2::new(1.0, -1.0), quarter),
    ]);
    let (height, out) = 1.0_f64.sin_cos();
    let band = bulge_loop(vec![
        (Point2::new(0.0, -height), 0.0),
        (Point2::new(1.0 + out, -height), 0.5_f64.tan()),
        (Point2::new(1.0 + out, height), 0.0),
        (Point2::new(0.0, height), 0.0),
    ]);
    let part = Revolution::Partial(2.0);
    for (what, profile, turn, sided) in [
        ("the cusp inside", needle(), Revolution::Full, true),
        ("the cusp at one end", needle(), part, true),
        ("the cusp at both ends", whole, part, false),
        ("the cusp off the band", band, Revolution::Full, true),
    ] {
        let built = revolve(&validated(vec![profile]), axis, turn, Tol::witness());
        let body = built.unwrap().body.into_body();
        let (face, found) = turned(what, &body);
        let found = found.expect_err(what);
        let named = found.iter().filter(|e| match e {
            ValidationError::CurvedSenseInverted { face: at }
            | ValidationError::CurvedSideUnread { face: at, .. }
            | ValidationError::Pcurve {
                finding: topo::PcurveMintError::LoopNotClosed { face: at },
            } => *at == face,
            _ => false,
        });
        let named: Vec<_> = named.collect();
        let once = match named[..] {
            [] => false,
            [ValidationError::CurvedSideUnread { .. }] => panic!("{what}: {found:?}"),
            [_] => true,
            _ => panic!("{what}: named twice: {found:?}"),
        };
        assert_eq!(once, sided, "{what}: {found:?}");
    }
}

/// **A loop through both poles encodes no side, and check 7 reads the
/// bit**: a half ball cut by a plane through its axis passes check 6 either
/// way round, and turned it measures the other half less the whole ball.
///
/// *Breaks if* check 6 names such a face, or refuses it as unread.
#[test]
fn a_hemisphere_split_at_its_poles_is_check_sevens() {
    for half in halves(Vec3::zero(), core::f64::consts::FRAC_PI_2) {
        negative("the half ball", &half);
    }
}

/// `body` turned at its one round face is refused for its volume alone.
fn negative(what: &str, body: &Body<f64>) {
    let (_, found) = turned(what, body);
    let found = found.expect_err(what);
    assert!(
        matches!(found[..], [ValidationError::NegativeVolume { .. }]),
        "{what}: {found:?}"
    );
}

/// A lemon (`big < 0`) or an apple of tube radius 1 about `y`, turned by
/// `by`.
fn sheet(big: f64, by: Revolution<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = profile::Profile::new(profile::SketchPlane::xy(), vec![football(big, 1.0, 0.0)]);
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let solid = revolve(&outline.validate(tol).unwrap(), axis, by, tol).unwrap();
    finished("the sheet", solid.body.into_body(), tol)
}

/// **A lone lune turned is check 7's, and an enclosed sheet turned is check
/// 10's.** A lune of a lemon or an apple between its two flat caps measures
/// negative. As the wall of a void in a brick, the whole sheet turned is a
/// second outer shell, on a body whose volume stays positive.
///
/// *Breaks if* either passes tier 3.
#[test]
fn a_sheet_turned_alone_is_refused_by_the_measure_or_the_shells() {
    let tol = Tol::witness();
    let brick = brick::<f64>((-3.0, 3.0), (-3.1, 3.0), (-3.0, 3.2), tol);
    let brick = finished("the brick", brick, tol);
    for (what, big) in [("the lemon", -0.5), ("the apple", 0.4)] {
        for by in [1.0, 2.0, 4.5] {
            negative(what, &sheet(big, Revolution::Partial(by)));
        }
        let BooleanResult::Body(void) =
            topo::subtract(&brick, &sheet(big, Revolution::Full), tol).unwrap()
        else {
            panic!("{what}: the brick is gone")
        };
        let (_, found) = turned(what, &void.body);
        let found = found.expect_err(what);
        assert!(
            matches!(
                found[..],
                [ValidationError::SolidOuterShells { outer: 2, .. }]
            ),
            "{what}: {found:?}"
        );
    }
}
