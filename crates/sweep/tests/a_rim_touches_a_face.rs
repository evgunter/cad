//! **A circle's edge that touches a face at one point inside both is a tie of
//! its record, and a touch line can end there** (`crates/topo/README.md`, the
//! embedding question's ties): a rod shorter than the plate it leans on, held
//! to the plate by a block between its two caps. The rod's wall and the
//! plate's side touch along `x = 0, y = 2`, `z` from 1/4 to 3/4, and at each
//! end of that line the rod's cap circle touches the plate's side inside it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::{askew, rigid};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Asked, Embedding, GATE_BUDGETS};
use topo::{
    AtRestBody, BooleanResult, ContactKind, ContactRecords, FinishedBody as _, ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The rod: radius 1/2 about `(0, 5/2)`, `z` from 1/4 to 3/4, its two seams
/// at `x = ±1/2`.
fn rod() -> AtRestBody<f64> {
    let at = |x: f64| Point2::new(x, 2.5);
    let rim: ProfileLoop<f64> = bulge_loop(vec![(at(0.5), 1.0), (at(-0.5), 1.0)]);
    let profile = Profile::new(sketch_at(0.25), vec![rim])
        .validate(tol())
        .unwrap();
    let side = ExtrudeSide::Along;
    let body = extrude(&profile, Extrusion::Distance { depth: 0.5, side }, tol()).unwrap();
    finished("the rod", body.body.into_body(), tol())
}

fn union(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {:?}", other.map(|_| ())),
    }
}

/// The plate `[−2, 2] × [−2, 2] × [0, 1]`, the rod, and the block
/// `[1/4, 1] × [1, 5/2] × [2/5, 3/5]` over both, one solid.
fn hung() -> AtRestBody<f64> {
    let boxed = |what, x, y, z| finished(what, brick::<f64>(x, y, z, tol()), tol());
    let plate = boxed("the plate", (-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0));
    let block = boxed("the block", (0.25, 1.0), (1.0, 2.5), (0.4, 0.6));
    let touching = union("plate ∪ rod", &plate, &rod());
    union("∪ block", &touching, &block)
}

/// `body` finished again on the records `keep` keeps of its own.
fn again(
    body: &AtRestBody<f64>,
    keep: impl Fn(ContactKind) -> bool,
) -> Result<AtRestBody<f64>, Vec<ValidationError>> {
    let kept: ContactRecords = (body.records().rows().iter())
        .filter(|r| keep(r.kind()))
        .cloned()
        .collect();
    let built = topo::Built::of(body.clone().into_body()).recording(kept);
    topo::finish(built, tol()).map_err(|e| e.as_slice().to_vec())
}

/// What the embedding question answers of every two faces of `body`, on the
/// facts the body holds.
fn asked(body: &AtRestBody<f64>) -> Embedding {
    topo::clearance::embedded_at_rest(
        &body.geometric(),
        body.faces().map(|(f, _)| f).collect(),
        Asked::Every,
        Band::linear(tol()).unwrap(),
        GATE_BUDGETS,
    )
    .verdict
}

/// **The rod hangs on its touch line**: one solid, the line's face–face record
/// and an edge–face record at each cap, at its closed-form volume, and it
/// finishes again on the records it holds. Red where a cap's touch is no tie, a
/// line cannot end at one, the arc is not held off the plate by the side the
/// tie brings, or the link cannot read a plate that holds the end inside its
/// face.
#[test]
fn a_rod_hung_on_a_plate_stands_at_rest() {
    let body = hung();
    let pi = core::f64::consts::PI;
    // Over `y` from 2 to 5/2 the block adds 3/4 · 1/2, less the half disc's
    // part past x = 1/4 that the rod holds already, over its height of 1/5.
    let half_disc_past = 0.5 * (0.25 * (pi / 2.0 - 0.5_f64.asin()) - 0.25 * (0.1875_f64).sqrt());
    let want = 16.0 + pi / 8.0 + 0.2 * (0.375 - half_disc_past);
    assert_eq!(body.solids().count(), 1, "one solid");
    let count = |f: fn(&ContactKind) -> bool| {
        (body.records().rows().iter())
            .filter(|r| f(&r.kind()))
            .count()
    };
    assert_eq!(count(|k| matches!(k, ContactKind::FaceFace(..))), 1);
    assert_eq!(count(|k| matches!(k, ContactKind::EdgeFace(..))), 2);
    let got = topo::test_support::pinned_volume("the hung rod", &body, tol()).volume;
    assert!((got - want).abs() < 1e-6, "volume {got}, want {want}");
    let same = again(&body, |_| true);
    assert!(same.is_ok(), "finished again: {:?}", same.err());
}

/// **It stands so wherever the finished body is moved**: turned by a little
/// and by much, 700 m from the origin, and mirrored across a plane askew. In
/// each pose the question answers it embedded on the facts the move carried
/// with it, the two touches among them, and it finishes again on its records,
/// each touch read afresh. Red where a move leaves a touch's point behind. The
/// half-edge each side of a touch is kept under, which a mirror turns over, is
/// no part of what the question reads:
/// `census::edge_touch_rows::a_touch_moves_with_its_body` holds that one.
#[test]
fn a_hung_rod_stands_at_rest_in_any_pose() {
    let body = hung();
    let maps = [
        askew(1e-3),
        askew(1.1),
        Affine3::translation(Vec3::new(500.0, -400.0, 300.0)),
    ];
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.3),
        Vec3::new(0.3, -0.5, 0.8),
        tol(),
    )
    .unwrap();
    let posed = maps
        .iter()
        .map(|m| body.clone().moved(&rigid(m, tol()), tol()).unwrap())
        .chain([body.clone().mirrored(&across, tol()).unwrap()]);
    for (k, moved) in posed.enumerate() {
        let got = asked(&moved);
        assert!(matches!(got, Embedding::Embedded), "pose {k}: {got:?}");
        let same = again(&moved, |_| true);
        assert!(same.is_ok(), "pose {k}: {:?}", same.err());
    }
}

/// **A cap's touch off the record refuses, and so does the line without its
/// own**: with either cap's record gone, both, or the face–face record gone.
/// Without a cap's, the line has an end that no record names. Without its own,
/// the link at a cap reads two sheets tangent there that nothing parts. Red
/// where a touch is read off where the circle and the face lie, or an end of
/// the line off where it leaves the rod.
#[test]
fn a_hung_rods_touches_not_all_on_record_refuse() {
    let body = hung();
    let caps: Vec<_> = (body.records().rows().iter())
        .map(|r| r.kind())
        .filter(|k| matches!(k, ContactKind::EdgeFace(..)))
        .collect();
    assert_eq!(caps.len(), 2, "a record at each cap");
    let endless = |found: &[ValidationError]| {
        matches!(
            found,
            [ValidationError::SelfContactUnread {
                kind: topo::UnreadTie::FaceFaceEndUnrecorded,
                ..
            }]
        )
    };
    for &cap in &caps {
        let found = again(&body, |k| k != cap).expect_err("a cap off the record");
        assert!(endless(&found), "{cap:?} off the record: {found:?}");
    }
    let found = again(&body, |k| !caps.contains(&k)).expect_err("neither cap on the record");
    assert!(endless(&found), "neither cap on the record: {found:?}");
    let found = again(&body, |k| !matches!(k, ContactKind::FaceFace(..)))
        .expect_err("the line off the record");
    assert!(
        matches!(
            found[..],
            [ValidationError::BoundaryCrossesItselfUndecided { .. }]
        ),
        "the line off the record: {found:?}"
    );
}
