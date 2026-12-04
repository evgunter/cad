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
/// over, and is a use on those two faces, in the order read, and on
/// nothing else: not on another face of either body, not with its seats
/// swapped, and not on the same face once it wears another record, even
/// one whose description is the same plane. Red where the check passes
/// whatever it is handed.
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
    assert!(!verdict.aligned(), "the two faces rest on each other");
    let used = verdict.used_on((&lower, top), (&upper, bottom));
    assert!(
        matches!(used, Some(u) if u.faces() == [top, bottom] && !u.aligned()),
        "a use on the two faces read: {used:?}"
    );
    let side = lower
        .faces()
        .map(|(f, _)| f)
        .find(|&f| f != top && f != face_facing(&lower, -1.0))
        .unwrap();
    assert_eq!(
        verdict.used_on((&lower, side), (&upper, bottom)),
        None,
        "no use on a face it was not read over"
    );
    assert_eq!(
        verdict.used_on((&upper, bottom), (&lower, top)),
        None,
        "no use with its seats swapped"
    );
    let plane = lower.face_surface(top).unwrap().clone();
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

/// **A use is acted on only on the pair it was minted on.** The use the
/// stacked pair's verdict gives is no use on another pair of faces:
/// handing it to an act on another pair is a kernel defect. Red where an
/// actor takes a use without checking it names the faces it acts on.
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

// ---------------------------------------------------------------------
// REVIEW PROBES (review branch only). Each asserts what the frozen head
// DOES; a probe that passes demonstrates the behaviour its name states.
// ---------------------------------------------------------------------

/// PROBE P2a: the key check passes a face of ANOTHER body, never read,
/// whose keys coincide with the body read.
#[test]
fn probe_a_verdict_is_a_use_on_another_bodys_face_with_the_same_keys() {
    let (lower, top, upper, bottom) = stacked();
    let verdict = verdict_of(&lower, top, &upper, bottom);
    // A brick nowhere near the pair, built the same way: its keys repeat.
    let far = brick::<f64>((10.0, 13.0), (20.0, 23.0), (-9.0, -5.0), tol());
    let far_top = face_facing(&far, 1.0);
    assert_eq!(far_top, top, "premise: the far brick's top has the read face's key");
    assert_eq!(
        far.get_face(far_top).unwrap().surface,
        lower.get_face(top).unwrap().surface,
        "premise: and wears a record of the read record's key"
    );
    let used = verdict.used_on((&far, far_top), (&upper, bottom));
    assert!(
        used.is_some(),
        "the verdict read on z = 1 is a use on a face at z = -5 of a body it never read"
    );
}

/// PROBE P2c: a use outlives the record it was checked on. `on` compares
/// faces only, so an actor accepts it after the face wears another record.
#[test]
fn probe_a_stale_use_is_acted_on_after_its_record_moved() {
    let (mut lower, top, upper, bottom) = stacked();
    let verdict = verdict_of(&lower, top, &upper, bottom);
    let used = verdict.used_on((&lower, top), (&upper, bottom)).unwrap();
    let plane = lower.face_surface(top).unwrap().clone();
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
    assert!(
        verdict.used_on((&lower, top), (&upper, bottom)).is_none(),
        "premise: the verdict is no longer a use on the face"
    );
    let acted = used.on(top, bottom);
    assert_ne!(
        acted.records()[0],
        lower.get_face(top).unwrap().surface,
        "the actor's check passed a use whose record the face no longer wears"
    );
}

/// PROBE P2d: item 0's reading (the kept record's seat holds no faces)
/// is a verdict no use can be minted from: the key check wants a face
/// read over on each seat.
#[test]
fn probe_the_rules_reading_with_an_empty_kept_seat_is_no_use_on_anything() {
    let (lower, top, upper, bottom) = stacked();
    let mut verdict = verdict_of(&lower, top, &upper, bottom);
    verdict.sides[0].faces.clear();
    for (f, _) in lower.faces() {
        assert!(
            verdict.used_on((&lower, f), (&upper, bottom)).is_none(),
            "a kept seat with no faces mints no use on {f:?}"
        );
    }
}

/// PROBE P2b: one face on both seats.
#[test]
fn probe_one_face_read_against_itself() {
    let (lower, top, _, _) = stacked();
    let read = carrier_pair_decided(&lower, top, &lower, top, band());
    let Ok(Ok(PairVerdict::One(verdict))) = read else {
        panic!("a face against itself: {read:?}");
    };
    let used = verdict.used_on((&lower, top), (&lower, top));
    assert!(
        matches!(used, Some(u) if u.faces() == [top, top] && u.aligned()),
        "a use on one face twice: {used:?}"
    );
}
