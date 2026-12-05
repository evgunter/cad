//! **A one-carrier verdict is used only on the faces it was read over
//! and the records they wear, and an actor acts on a use only on the
//! pair it names.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};

use crate::body::Body;
use crate::boolean::{PairVerdict, SameCarrier, carrier_pair_decided};
use crate::entity::FaceKey;
use crate::test_support_fixtures::{brick, face_facing};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A brick `[0, 2]²×[0, 1]` and one on its top, `[0, 1]²×[1, 2]`, with
/// the lower's top and the upper's bottom: one carrier, opposed.
fn stacked() -> (Body<f64>, FaceKey, Body<f64>, FaceKey) {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol());
    let (top, bottom) = (face_facing(&lower, 1.0), face_facing(&upper, -1.0));
    (lower, top, upper, bottom)
}

fn verdict_of(a: &Body<f64>, fa: FaceKey, b: &Body<f64>, fb: FaceKey) -> SameCarrier<f64> {
    match carrier_pair_decided(a, fa, b, fb, band()) {
        Ok(Ok(PairVerdict::One(verdict))) => verdict,
        other => panic!("the two faces read one carrier: {other:?}"),
    }
}

/// **The key check.** The door's verdict on the lower's top and the
/// upper's bottom holds the two records and the two faces it was read
/// over, and the region read is the ball of the two faces; it is a use
/// on those two faces, in the order read, and on nothing else: not on
/// another face of the first seat's body, nor of the second's alone, not
/// with its seats swapped, and not on the same face once it wears another
/// record, even one whose description is the same plane. Red where the
/// check ignores the record or the second seat, or the verdict holds
/// another region than the one read.
#[test]
fn a_verdict_is_a_use_only_on_the_faces_it_read_and_the_records_they_wear() {
    let (mut lower, top, upper, bottom) = stacked();
    let verdict = verdict_of(&lower, top, &upper, bottom);
    assert_eq!(
        verdict.records(),
        [
            lower.get_face(top).unwrap().surface,
            upper.get_face(bottom).unwrap().surface
        ],
        "the verdict holds the two records read"
    );
    assert_eq!(
        verdict
            .read_over()
            .map(|faces| faces.iter().copied().collect::<Vec<_>>()),
        [vec![top], vec![bottom]],
        "the verdict holds the two faces read over"
    );
    let ball = crate::boolean::carrier_pair::pair_extent(&lower, top, &upper, bottom, band())
        .unwrap()
        .reach;
    let region = verdict.region();
    assert!(
        region.center().equals_exactly(ball.center())
            && region.radius().to_bits() == ball.radius().to_bits(),
        "the region held is the ball of the two faces read over: {region:?} against {ball:?}"
    );
    assert!(!verdict.aligned(), "the two faces rest on each other");
    let used = verdict.used_on((&lower, top), (&upper, bottom));
    assert!(
        matches!(used, Some(u) if u.faces == [top, bottom] && !u.aligned()),
        "a use on the two faces read: {used:?}"
    );
    let side = |body: &Body<f64>, read: FaceKey| {
        body.faces()
            .map(|(f, _)| f)
            .find(|&f| {
                f != read
                    && body.get_face(f).unwrap().surface != body.get_face(read).unwrap().surface
            })
            .unwrap()
    };
    assert_eq!(
        verdict.used_on((&lower, side(&lower, top)), (&upper, bottom)),
        None,
        "no use on another face of the first seat's body"
    );
    assert_eq!(
        verdict.used_on((&lower, top), (&upper, side(&upper, bottom))),
        None,
        "no use on another face of the second seat's body alone"
    );
    assert_eq!(
        verdict.used_on((&upper, bottom), (&lower, top)),
        None,
        "no use with its seats swapped"
    );
    let plane = lower.face(top).unwrap().surface().unwrap().clone();
    let sense = lower.get_face(top).unwrap().sense;
    lower
        .set_face_surface_unvouched_for_tests(
            top,
            crate::euler::FaceSurface::New {
                surface: plane,
                sense,
            },
        )
        .unwrap();
    assert_eq!(
        verdict.used_on((&lower, top), (&upper, bottom)),
        None,
        "no use on a face that wears another record, an identical plane though it is"
    );
}

/// **A verdict is no use on a face it was not read over, though the face
/// wears the very record read, on either seat.** A brick's face `y = 0`
/// against the first of a prism's two wall faces, the two wall faces on
/// one record (a body below tier 3): the door's verdict over the brick's
/// face and the first wall face alone is a use on those two and none on
/// the second wall face, read with the prism on the second seat and
/// again with it on the first. Red where the key check drops "a face read
/// over" and keeps "wears the record read", on either seat.
#[test]
fn a_verdict_is_no_use_on_an_unread_face_that_wears_the_record_read() {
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
        .find_map(
            |(f, _)| match carrier_pair_decided(&brick, f, b, w1, band()) {
                Ok(Ok(PairVerdict::One(verdict))) => Some((f, verdict)),
                _ => None,
            },
        )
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
    let first = verdict_of(b, w1, &brick, face);
    assert!(first.used_on((b, w1), (&brick, face)).is_some());
    assert_eq!(
        first.used_on((b, w2), (&brick, face)),
        None,
        "read with the prism on the first seat, the verdict is no use on its unread wall face"
    );
}

/// **A given glue's use is minted only on faces that resolve.** A fold
/// step's given orientation, read in no step here, restates itself on
/// the stacked pair's two faces, and is no use where either seat's face
/// is a key its body does not hold; a read glue mints no unread use at
/// all. Red where the given glue's use skips the check that both faces
/// resolve.
#[test]
fn a_given_glues_use_is_none_on_a_face_that_does_not_resolve() {
    let (lower, top, upper, bottom) = stacked();
    let given = crate::boolean::OneCarrierGlue::<f64>::given(false);
    let used = given.unread_use_on((&lower, top), (&upper, bottom));
    assert!(
        matches!(used, Some(u) if u.faces == [top, bottom] && !u.aligned()),
        "a restated use on two faces that resolve: {used:?}"
    );
    let gone = FaceKey::default();
    assert_eq!(
        lower.get_face(gone).or(upper.get_face(gone)).map(|_| ()),
        None,
        "the null key resolves in neither body"
    );
    assert_eq!(
        given.unread_use_on((&lower, gone), (&upper, bottom)),
        None,
        "no use where the first seat's face does not resolve"
    );
    assert_eq!(
        given.unread_use_on((&lower, top), (&upper, gone)),
        None,
        "no use where the second seat's face does not resolve"
    );
    let read = crate::boolean::OneCarrierGlue::read(verdict_of(&lower, top, &upper, bottom));
    assert_eq!(
        read.unread_use_on((&lower, top), (&upper, bottom)),
        None,
        "a read glue's uses are its verdict's, never an unread one"
    );
}

/// **A use is acted on only on the pair it was minted on.** The use the
/// stacked pair's verdict gives is no use on another pair of faces:
/// `on` panics on it. Red where `on` checks nothing (the actors' own
/// rows are `fan`'s and `recl`'s).
#[test]
#[should_panic(expected = "a one-carrier use checked on")]
fn a_use_minted_on_one_pair_is_no_use_on_another() {
    let (lower, top, upper, bottom) = stacked();
    let used = verdict_of(&lower, top, &upper, bottom)
        .used_on((&lower, top), (&upper, bottom))
        .unwrap();
    let other = face_facing(&lower, -1.0);
    let _ = used.on(other, bottom);
}
