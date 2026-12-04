//! **A one-carrier verdict is used only on the faces it was read over
//! and the records they wear, and a token retires each record with its
//! own reading.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};

use super::Reading;
use crate::body::Body;
use crate::boolean::{PairVerdict, SameCarrier, carrier_pair_decided};
use crate::entity::FaceKey;
use crate::test_support_fixtures::{brick, face_facing, prism_z};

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

/// **A run's token retires each other record onto the kept one, each
/// with its own reading.** A prism's front wall is three coplanar faces,
/// each on its own plane record; the run of the three keeps the first's
/// record (none is worn outside the run) and retires the other two, each
/// with the face it moves and a use restated on that face against the
/// kept one. Acted on, the three wear one record.
#[test]
fn a_run_retires_each_record_onto_the_kept_one_with_its_own_reading() {
    let mut prism = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (0.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let wall = [
        prism.side_faces[0],
        prism.side_faces[1],
        prism.side_faces[2],
    ];
    let body = &mut prism.body;
    let record = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let records = wall.map(|f| record(body, f));
    assert!(
        records[0] != records[1] && records[1] != records[2] && records[0] != records[2],
        "the fixture's wall is three records: {records:?}"
    );
    let token = body
        .run_token(&wall)
        .unwrap()
        .expect("the run wears three records");
    assert_eq!(token.kept(), records[0], "the first face's record is kept");
    let retired: Vec<_> = token
        .retired()
        .iter()
        .map(|r| {
            let Reading::Used(uses) = r.reading() else {
                panic!("a run's record is retired on a use: {r:?}")
            };
            (
                r.record,
                r.moved.iter().copied().collect::<Vec<_>>(),
                uses.iter()
                    .map(|u| (u.faces(), u.records()))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(
        retired,
        vec![
            (
                records[1],
                vec![wall[1]],
                vec![([wall[0], wall[1]], [records[0], records[1]])]
            ),
            (
                records[2],
                vec![wall[2]],
                vec![([wall[0], wall[2]], [records[0], records[2]])]
            ),
        ],
        "each other record retires with its own face and its own reading"
    );
    body.one_record_of_run(&wall, tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}
