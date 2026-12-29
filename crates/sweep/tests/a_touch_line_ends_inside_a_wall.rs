//! **A touch line may end inside a cylinder's face** (`crates/topo/README.md`,
//! the embedding question's ties): a rod in a longer bore, two rods of unequal
//! length side by side, and two that each run past the other, the pair joined
//! off the line by a block. At an end where one wall runs on, the shorter
//! rod's cap circle touches the longer wall inside its face.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::{askew, rigid};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::Profile;
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Asked, Embedding, GATE_BUDGETS};
use topo::{AtRestBody, BooleanResult, ContactKind, ContactRecords, FinishedBody as _};

fn tol() -> Tol {
    Tol::witness()
}

/// A rod of radius `r` about `(0, y)` over the heights `z`, its two seams at
/// `x = ±r`.
fn rod(y: f64, r: f64, z: (f64, f64)) -> AtRestBody<f64> {
    let at = |x: f64| Point2::new(x, y);
    let rim = bulge_loop(vec![(at(r), 1.0), (at(-r), 1.0)]);
    let profile = Profile::new(sketch_at(z.0), vec![rim])
        .validate(tol())
        .unwrap();
    let (depth, side) = (z.1 - z.0, ExtrudeSide::Along);
    let body = extrude(&profile, Extrusion::Distance { depth, side }, tol()).unwrap();
    finished("a rod", body.body.into_body(), tol())
}

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn built(what: &str, got: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match got {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {:?}", other.map(|_| ())),
    }
}

/// `a` and `b` united in either order, then with `join`.
fn joined(
    what: &str,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    join: &AtRestBody<f64>,
    swap: bool,
) -> AtRestBody<f64> {
    let (a, b) = if swap { (b, a) } else { (a, b) };
    let two = built(what, topo::union(a, b, tol()));
    built(what, topo::union(&two, join, tol()))
}

/// The heights of the shorter rod, and how many of the line's two ends lie
/// inside the longer wall's face. The longer one stands from 0 to 1.
const HEIGHTS: [((f64, f64), usize); 2] = [((0.25, 0.75), 2), ((0.0, 0.75), 1)];

/// A rod of radius `r` over `z`, in a bore of radius 1 through a block a metre
/// high, touching it along `x = 0, y = 1` and joined to it on the far side.
fn in_a_bore(r: f64, z: (f64, f64), swap: bool) -> AtRestBody<f64> {
    let what = format!("a rod of {r} over {z:?} in a bore");
    let block = boxed((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0));
    let bored = built(
        &what,
        topo::subtract(&block, &rod(0.0, 1.0, (-0.5, 1.5)), tol()),
    );
    let join = boxed((-0.15, 0.15), (-1.3, 1.0 - 1.5 * r), (0.4, 0.6));
    joined(&what, (&bored, &rod(1.0 - r, r, z)), &join, swap)
}

/// Rods of radii `r` and 1/2, the first from 0 to 1 and the second over `z`,
/// touching along `x = 0, y = 0` and joined beside it.
fn side_by_side(r: f64, z: (f64, f64), swap: bool) -> AtRestBody<f64> {
    let what = format!("rods of {r} and 1/2, the second over {z:?}");
    let pair = (&rod(-r, r, (0.0, 1.0)), &rod(0.5, 0.5, z));
    let join = boxed((0.25, 1.5), (-r, 0.5), (0.55, 0.65));
    joined(&what, pair, &join, swap)
}

/// `body` finished again on the records it holds but those `drop` names.
fn again(body: &AtRestBody<f64>, drop: impl Fn(ContactKind) -> bool) -> bool {
    let kept: ContactRecords = (body.records().rows().iter())
        .filter(|r| !drop(r.kind()))
        .cloned()
        .collect();
    let built = topo::Built::of(body.clone().into_body()).recording(kept);
    topo::finish(built, tol()).is_ok()
}

/// That `body` is one solid standing on one touch line with `inside` ends on
/// the longer wall's face, that it finishes again on its records, and that it
/// does not with one of those ends off the record.
fn stands(what: &str, body: &AtRestBody<f64>, inside: usize) {
    assert_eq!(body.solids().count(), 1, "{what}: one solid");
    let kinds: Vec<_> = body.records().rows().iter().map(|r| r.kind()).collect();
    let count = |f: fn(&ContactKind) -> bool| kinds.iter().filter(|k| f(k)).count();
    assert_eq!(
        count(|k| matches!(k, ContactKind::FaceFace(..))),
        1,
        "{what}"
    );
    assert_eq!(
        count(|k| matches!(k, ContactKind::EdgeFace(..))),
        inside,
        "{what}: {kinds:?}"
    );
    assert!(again(body, |_| false), "{what}: finished again");
    let end = (kinds.iter().copied())
        .find(|k| matches!(k, ContactKind::EdgeFace(..)))
        .unwrap();
    assert!(!again(body, |k| k == end), "{what}: an end off the record");
}

/// **A rod in a longer bore stands at rest**, thin and thick, with both ends of
/// its touch line inside the bore's wall or one, whichever operand comes first.
/// Red where the bore's wall is not cut behind the line's end.
#[test]
fn a_rod_in_a_longer_bore_stands_at_rest() {
    for (z, inside) in HEIGHTS {
        for r in [0.5, 0.9] {
            for swap in [false, true] {
                let what = format!("bore, {r}, {z:?}, {swap}");
                stands(&what, &in_a_bore(r, z, swap), inside);
            }
        }
    }
}

/// **Two rods of unequal length stand at rest side by side**, of one radius
/// and of two, and so do two that each run past the other, an end of the line
/// inside each one's wall. Red as the row above.
#[test]
fn two_rods_of_unequal_length_stand_at_rest_side_by_side() {
    for (z, inside) in HEIGHTS.into_iter().chain([((0.5, 1.5), 2)]) {
        for r in [0.5, 1.0] {
            for swap in [false, true] {
                let what = format!("rods, {r}, {z:?}, {swap}");
                stands(&what, &side_by_side(r, z, swap), inside);
            }
        }
    }
}

/// **They stand so wherever the finished body is moved**: turned off every
/// axis, 700 m from the origin, and mirrored across a plane askew. In each
/// pose the question answers it embedded on the facts the move carried with
/// it, and it finishes again on its records, the walls cut afresh.
#[test]
fn a_line_that_ends_inside_a_wall_moves_with_its_body() {
    let maps = [
        askew(1.1),
        Affine3::translation(Vec3::new(500.0, -400.0, 300.0)),
    ];
    let through = Point3::new(0.1, -0.2, 0.3);
    let across = topo::Reflection::across(through, Vec3::new(0.3, -0.5, 0.8), tol()).unwrap();
    for body in [
        in_a_bore(0.5, (0.25, 0.75), false),
        side_by_side(1.0, (0.5, 1.5), false),
    ] {
        let posed = maps
            .iter()
            .map(|m| body.clone().moved(&rigid(m, tol()), tol()).unwrap())
            .chain([body.clone().mirrored(&across, tol()).unwrap()]);
        for (k, moved) in posed.enumerate() {
            let got = topo::clearance::embedded_at_rest(
                &moved.geometric(),
                moved.faces().map(|(f, _)| f).collect(),
                Asked::Every,
                Band::linear(tol()).unwrap(),
                GATE_BUDGETS,
            )
            .verdict;
            assert!(matches!(got, Embedding::Embedded), "pose {k}: {got:?}");
            assert!(again(&moved, |_| false), "pose {k}: finished again");
        }
    }
}
