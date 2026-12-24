//! **Two faces of one solid that touch along a line inside both are read
//! at rest by their record** (`crates/topo/README.md`, the embedding
//! question's ties): a rod standing on the floor against a plate's side, as
//! tall as the plate, and a block that joins the two off the line. The rod's
//! wall and the plate's side touch along `x = 0, y = 2`, `z` from 0 to 1,
//! and each end of that line is where the rod's rim circle meets the plate's
//! edge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::rigid;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{
    AtRestBody, BooleanResult, Cell, ContactKind, ContactRecords, FinishedBody as _,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The rod: radius 1/2 about `(0, 5/2)`, its two seams at `x = ±1/2`.
fn rod() -> AtRestBody<f64> {
    let at = |x: f64| Point2::new(x, 2.5);
    let rim: ProfileLoop<f64> = bulge_loop(vec![(at(0.5), 1.0), (at(-0.5), 1.0)]);
    let profile = Profile::new(sketch_at(0.0), vec![rim])
        .validate(tol())
        .unwrap();
    let side = ExtrudeSide::Along;
    let body = extrude(&profile, Extrusion::Distance { depth: 1.0, side }, tol()).unwrap();
    finished("the rod", body.body.into_body(), tol())
}

fn union(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {:?}", other.map(|_| ())),
    }
}

/// The plate `[−2, 2] × [−2, 2] × [0, 1]`, the rod, and the block
/// `[1/4, 1] × [1, 5/2] × [0, 1]` over both, one solid.
fn joined() -> AtRestBody<f64> {
    let plate = brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol());
    let block = brick::<f64>((0.25, 1.0), (1.0, 2.5), (0.0, 1.0), tol());
    let touching = union("plate ∪ rod", &finished("the plate", plate, tol()), &rod());
    union("∪ block", &touching, &finished("the block", block, tol()))
}

/// `body` finished again on the records `keep` keeps of its own, `add`
/// beside them.
fn again(
    body: &AtRestBody<f64>,
    keep: impl Fn(ContactKind) -> bool,
    add: ContactRecords,
) -> Result<AtRestBody<f64>, Vec<ValidationError>> {
    let kept: ContactRecords = body
        .records()
        .rows()
        .iter()
        .filter(|r| keep(r.kind()))
        .cloned()
        .collect();
    let built = topo::Built::of(body.clone().into_body())
        .recording(kept)
        .recording(add);
    topo::finish(built, tol()).map_err(|e| e.as_slice().to_vec())
}

/// **The joined body stands on its touch line**: one solid, one face–face
/// record, a record at each end, at its closed-form volume, and it finishes
/// again on the records it holds. The block covers the rod's quarter beside
/// `y ≤ 5/2` past `x = 1/4`, and closes the gap between the wall and the
/// plate there. Red where the tie, the cut at either end or the reading
/// beside the line is missing.
#[test]
fn a_rod_joined_to_the_plate_it_touches_stands_at_rest() {
    let body = joined();
    assert_eq!(body.solids().count(), 1, "one solid");
    let count = |f: fn(&ContactKind) -> bool| {
        body.records()
            .rows()
            .iter()
            .filter(|r| f(&r.kind()))
            .count()
    };
    assert_eq!(count(|k| matches!(k, ContactKind::FaceFace(..))), 1);
    assert_eq!(count(|k| matches!(k, ContactKind::EdgeEdge(..))), 2);
    // Over `y` from 2 to 5/2 the block adds 3/4 · 1/2, less the half disc's
    // part past x = 1/4 that the rod holds already.
    let pi = core::f64::consts::PI;
    let half_disc_past = 0.5 * (0.25 * (pi / 2.0 - 0.5_f64.asin()) - 0.25 * (0.1875_f64).sqrt());
    let want = 16.0 + pi / 4.0 + 0.375 - half_disc_past;
    let got = topo::test_support::pinned_volume("the joined body", &body, tol()).volume;
    assert!((got - want).abs() < 1e-9, "volume {got}, want {want}");
    let same = again(&body, |_| true, ContactRecords::default());
    assert!(same.is_ok(), "finished again: {:?}", same.err());
}

/// **It stands so in any pose**: turned off every axis, by a little and by
/// much, mirrored across a plane askew, and 700 m from the origin, it finishes
/// again. Red where a reading beside the line or at its ends decides only for
/// a body square to the axes.
#[test]
fn a_joined_rod_stands_at_rest_in_any_pose() {
    let body = joined();
    let (at, axis) = (
        Point3::new(0.4, -0.7, 0.2),
        Vec3::new(0.3, -0.5, 0.8).normalize(),
    );
    let maps = [
        Affine3::rotation_about_axis(at, axis, 1e-3),
        Affine3::rotation_about_axis(at, axis, 1.1),
        Affine3::translation(Vec3::new(500.0, -400.0, 300.0)),
    ];
    let across = topo::Reflection::across(at, axis, tol()).unwrap();
    let posed = maps
        .iter()
        .map(|m| body.clone().moved(&rigid(m, tol()), tol()).unwrap())
        .chain([body.clone().mirrored(&across, tol()).unwrap()]);
    for (k, moved) in posed.enumerate() {
        let same = again(&moved, |_| true, ContactRecords::default());
        assert!(same.is_ok(), "pose {k}: {:?}", same.err());
    }
}

/// **A body whose touch is not all on record refuses**: with no face–face
/// record, with either end's record gone, and with the face–face record of
/// one of the two faces and a neighbour of the other in its place, which the
/// record's own confirm refutes. Red
/// where a touch is read off two faces lying near each other, an end is
/// taken from where the line leaves the faces, or the tie is read for a face
/// it does not name.
#[test]
fn a_touch_line_not_all_on_record_refuses() {
    let body = joined();
    let none = ContactRecords::default;
    // The gate reports the sides at the touch's recorded end first, which
    // it leaves uncut where the touch is no tie.
    let undecided = |findings: &[ValidationError]| {
        matches!(
            findings,
            [ValidationError::BoundaryCrossesItselfUndecided { .. }]
        )
    };
    let unrecorded = again(&body, |k| !matches!(k, ContactKind::FaceFace(..)), none());
    let findings = unrecorded.expect_err("no face–face record");
    assert!(undecided(&findings), "no face–face record: {findings:?}");
    let ends: Vec<_> = body
        .records()
        .rows()
        .iter()
        .map(|r| r.kind())
        .filter(|k| matches!(k, ContactKind::EdgeEdge(..)))
        .collect();
    for end in ends {
        let findings = again(&body, |k| k != end, none()).expect_err("an end off the record");
        assert!(undecided(&findings), "{end:?} off the record: {findings:?}");
    }
    let touch = body
        .records()
        .rows()
        .iter()
        .find(|r| matches!(r.kind(), ContactKind::FaceFace(..)))
        .expect("the touch");
    let ContactKind::FaceFace(a, b) = touch.kind() else {
        unreachable!("found as one")
    };
    let kind = |f| body.face_surface(f).unwrap().kind();
    let mut asked = 0;
    for (own, other) in [(a, b), (b, a)] {
        for near in body.faces().map(|(f, _)| f) {
            if near == own || near == other || kind(near) != kind(other) {
                continue;
            }
            let Ok(record) = topo::Contact::new(&body, Cell::Face(own), Cell::Face(near)) else {
                continue;
            };
            let mut named = touch.clone();
            named.record = record;
            let moved = again(&body, |k| k != touch.kind(), [named].into_iter().collect());
            let findings = moved.expect_err("the record of a neighbour");
            assert!(
                matches!(
                    findings[..],
                    [ValidationError::ContactContradicted { .. }
                        | ValidationError::StaleContactDeclaration { .. }]
                ),
                "{near:?} in {other:?}'s place: {findings:?}"
            );
            asked += 1;
        }
    }
    assert!(asked > 1, "a neighbour of each face");
}
