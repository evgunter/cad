//! Review probes (verdict-use review 1): what `SameCarrier::used_on`
//! passes that the verdict was not read of. Every call below is a
//! public one (`seated_pair_decided`, `carrier_pair_decided`,
//! `Seat::at`, `transform_rigid`, `SameCarrier::used_on`,
//! `tables::surviving_copy`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, RigidMotion, Tol, Vec3};

use crate::Seat;
use crate::boolean::{PairVerdict, carrier_pair_decided, seated_pair_decided};
use crate::test_support_fixtures::{brick, face_facing};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A verdict read with the upper body SEATED onto the lower's top is a
/// use on the two bodies at rest, where the two faces are four apart
/// and the door reads them two carriers: the key check holds no pose.
#[test]
fn probe_a_verdict_read_at_a_seat_is_a_use_on_the_bodies_at_rest() {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (5.0, 6.0), tol());
    let (top, bottom) = (face_facing(&lower, 1.0), face_facing(&upper, -1.0));
    let down = RigidMotion::translation(Vec3::new(0.0, 0.0, -4.0)).unwrap();
    let seated = seated_pair_decided(
        (Seat::own(&lower), top),
        (Seat::at(&upper, down), bottom),
        band(),
    );
    let Ok(Ok(PairVerdict::One(verdict))) = seated else {
        panic!("seated flush, the pair reads one carrier: {seated:?}")
    };
    let at_rest = carrier_pair_decided(&lower, top, &upper, bottom, band());
    assert!(
        matches!(at_rest, Ok(Ok(PairVerdict::Apart(_)))),
        "at rest the two faces are two carriers: {at_rest:?}"
    );
    let used = verdict.used_on((&lower, top), (&upper, bottom));
    eprintln!("PROBE seat: used_on at rest = {used:?}");
    let used = used.expect("PROBE: the key check passes the bodies at rest");
    eprintln!(
        "PROBE seat: surviving_copy(Subtract) = {:?}",
        crate::boolean::tables::surviving_copy(crate::BooleanOp::Subtract, used)
    );
}

/// A verdict read on two bodies is a use on a MOVED image of one of
/// them: the image keeps its face and surface keys, and its faces are
/// elsewhere.
#[test]
fn probe_a_verdict_is_a_use_on_a_moved_image_that_keeps_its_keys() {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol());
    let (top, bottom) = (face_facing(&lower, 1.0), face_facing(&upper, -1.0));
    let read = carrier_pair_decided(&lower, top, &upper, bottom, band());
    let Ok(Ok(PairVerdict::One(verdict))) = read else {
        panic!("stacked, the pair reads one carrier: {read:?}")
    };
    let up = RigidMotion::translation(Vec3::new(0.0, 0.0, 7.0)).unwrap();
    let away = crate::transform_rigid(&upper, &up).unwrap();
    let apart = carrier_pair_decided(&lower, top, &away, bottom, band());
    assert!(
        matches!(apart, Ok(Ok(PairVerdict::Apart(_)))),
        "the image is seven away: {apart:?}"
    );
    let used = verdict.used_on((&lower, top), (&away, bottom));
    eprintln!("PROBE moved image: used_on = {used:?}");
    assert!(used.is_some(), "PROBE: the key check passes the moved image");
}

/// One face on both seats: a face read against itself is a use on
/// itself.
#[test]
fn probe_a_face_against_itself() {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let top = face_facing(&lower, 1.0);
    let read = carrier_pair_decided(&lower, top, &lower, top, band());
    eprintln!("PROBE self: door = {read:?}");
    if let Ok(Ok(PairVerdict::One(verdict))) = read {
        eprintln!(
            "PROBE self: used_on = {:?}",
            verdict.used_on((&lower, top), (&lower, top))
        );
    }
}

/// A use is `Copy` and holds the records as they were at its mint: kept
/// past a record's move, `on` (faces only) passes it to an actor.
#[test]
fn probe_a_use_kept_past_a_records_move_is_still_acted_on() {
    let mut lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol());
    let (top, bottom) = (face_facing(&lower, 1.0), face_facing(&upper, -1.0));
    let read = carrier_pair_decided(&lower, top, &upper, bottom, band());
    let Ok(Ok(PairVerdict::One(verdict))) = read else {
        panic!("stacked, the pair reads one carrier: {read:?}")
    };
    let used = verdict.used_on((&lower, top), (&upper, bottom)).unwrap();
    // The top is re-described onto a new record, a plane tilted well
    // past the band.
    let sense = lower.get_face(top).unwrap().sense;
    let side = lower
        .faces()
        .map(|(f, _)| f)
        .find(|&f| f != top && f != face_facing(&lower, -1.0))
        .unwrap();
    let wall = lower.face_surface(side).unwrap().clone();
    lower
        .set_face_surface_unvouched_for_tests(
            top,
            crate::euler::FaceSurface::New {
                surface: wall,
                sense,
            },
        )
        .unwrap();
    assert_eq!(
        verdict.used_on((&lower, top), (&upper, bottom)),
        None,
        "the verdict is no longer a use on the face"
    );
    let stale = used.on(top, bottom);
    eprintln!(
        "PROBE stale: on() passes {stale:?}; the face now wears {:?}",
        lower.get_face(top).unwrap().surface
    );
    assert_ne!(stale.records()[0], lower.get_face(top).unwrap().surface);
}

/// **A row to keep: a verdict is no use on a face it was not read over
/// that wears the record it read.** The glue row's fixture (a brick's
/// face against a prism wall of two faces left on one record): the
/// door's verdict over the brick's face and the first wall face alone
/// is a use on those two and none on the second wall face, which wears
/// the very record read. Red where the key check drops "a face read
/// over" and keeps "wears the record read" (mutant B's first half,
/// which the PR's rows pass).
#[test]
fn keep_a_verdict_is_no_use_on_an_unread_face_that_wears_the_record_read() {
    use crate::test_support_fixtures::prism_z;
    let brick = brick::<f64>((0.0, 1.0), (-1.0, 0.0), (0.0, 1.0), tol());
    let mut prism = prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
        0.0,
        1.0,
        tol(),
    );
    let [w1, w2] = [prism.side_faces[0], prism.side_faces[1]];
    let (key, sense) = prism
        .body
        .get_face(w1)
        .map(|wall| (wall.surface, wall.sense))
        .unwrap();
    prism
        .body
        .set_face_surface_unvouched_for_tests(w2, crate::euler::FaceSurface::Shared { key, sense })
        .unwrap();
    let b = &prism.body;
    let (face, verdict) = brick
        .faces()
        .find_map(|(f, _)| match carrier_pair_decided(&brick, f, b, w1, band()) {
            Ok(Ok(PairVerdict::One(verdict))) => Some((f, verdict)),
            _ => None,
        })
        .expect("a face of the brick lies on the wall's plane");
    assert!(verdict.used_on((&brick, face), (b, w1)).is_some());
    assert_eq!(
        b.get_face(w2).unwrap().surface,
        verdict.records()[1],
        "the neighbour wears the record read"
    );
    assert_eq!(
        verdict.used_on((&brick, face), (b, w2)),
        None,
        "and the verdict, read over the first wall face alone, is no use on it"
    );
}
