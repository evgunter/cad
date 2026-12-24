//! **A circle's edge that touches a face at one point inside both is a tie of
//! its record, and a touch line can end there** (`crates/topo/README.md`, the
//! embedding question's ties): a rod shorter than the plate it leans on, held
//! to the plate by a block between its two caps. The rod's wall and the
//! plate's side touch along `x = 0, y = 2`, `z` from 1/4 to 3/4, and at each
//! end of that line the rod's cap circle touches the plate's side inside it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::rigid;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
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
/// `[1/4, 1] × [1, 5/2] × [2/5, 3/5]` over both, one solid, each first placed
/// by `place`.
fn hung(place: impl Fn(AtRestBody<f64>) -> AtRestBody<f64>) -> AtRestBody<f64> {
    let boxed = |what, x, y, z| place(finished(what, brick::<f64>(x, y, z, tol()), tol()));
    let plate = boxed("the plate", (-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0));
    let block = boxed("the block", (0.25, 1.0), (1.0, 2.5), (0.4, 0.6));
    let touching = union("plate ∪ rod", &plate, &place(rod()));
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

/// **The rod hangs on its touch line**: one solid, the line's face–face record
/// and an edge–face record at each cap, at its closed-form volume. Red where a
/// cap's touch is no tie, a line cannot end at one, the arc is not held off the
/// plate by the side the tie brings, or the link cannot read a plate that holds
/// the end inside its face.
fn stands_at_rest(place: impl Fn(AtRestBody<f64>) -> AtRestBody<f64>) {
    let body = hung(place);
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

/// The axis the hung rod is turned about and mirrored across.
fn askew() -> Vec3<f64> {
    Vec3::new(0.3, -0.5, 0.8).normalize()
}

/// [`stands_at_rest`], as built.
#[test]
fn a_rod_hung_on_a_plate_stands_at_rest() {
    stands_at_rest(|b| b);
}

/// [`stands_at_rest`], turned.
#[test]
fn a_turned_hung_rod_stands_at_rest() {
    let turn = Affine3::rotation_about_axis(Point3::new(0.4, -0.7, 0.2), askew(), 1.1);
    stands_at_rest(|b| b.moved(&rigid(&turn, tol()), tol()).unwrap());
}

/// [`stands_at_rest`], mirrored: the side each touch keeps is its mate's.
#[test]
fn a_mirrored_hung_rod_stands_at_rest() {
    let across = topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), askew(), tol()).unwrap();
    stands_at_rest(|b| b.mirrored(&across, tol()).unwrap());
}

/// [`stands_at_rest`], 700 m from the origin.
#[test]
fn a_hung_rod_far_from_the_origin_stands_at_rest() {
    let off = Affine3::translation(Vec3::new(500.0, -400.0, 300.0));
    stands_at_rest(|b| b.moved(&rigid(&off, tol()), tol()).unwrap());
}

/// **A cap's touch off the record refuses, and so does the line without its
/// own**: with either cap's record gone, both, or the face–face record gone.
/// Red where a touch is read off where the circle and the face lie, or an end
/// of the line off where it leaves the rod.
#[test]
fn a_hung_rods_touches_not_all_on_record_refuse() {
    let body = hung(|b| b);
    let caps: Vec<_> = (body.records().rows().iter())
        .map(|r| r.kind())
        .filter(|k| matches!(k, ContactKind::EdgeFace(..)))
        .collect();
    assert_eq!(caps.len(), 2, "a record at each cap");
    for &cap in &caps {
        assert!(
            again(&body, |k| k != cap).is_err(),
            "{cap:?} off the record"
        );
    }
    let none = again(&body, |k| !caps.contains(&k));
    assert!(none.is_err(), "neither cap on the record");
    let line = again(&body, |k| !matches!(k, ContactKind::FaceFace(..)));
    assert!(line.is_err(), "the line off the record");
}
