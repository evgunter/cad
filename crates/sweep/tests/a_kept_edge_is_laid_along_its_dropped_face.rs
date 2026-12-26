//! **Where two solids share a face, the copy that a Boolean drops is divided
//! along every edge of the copy that it keeps, however those edges lie on what
//! already divides it** (`topo`'s `boolean::fate`).
//!
//! One solid here is a lump of prisms that touch along the line `y = 2, z = 1`,
//! and the other a slab with that line in its top. Two lumps that touch along a
//! line share no vertex on it. So the edge that one lump lays along the slab's
//! top may end inside an edge that another drew there, run over several of
//! them, or overlap another lump's own edge.
//!
//! Each document is held to its volume and to itself: a lump's part inside the
//! slab and its part outside make the lump, whichever operand is written first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{prism, tol};
use topo::test_support as fixtures;
use topo::{AtRestBody, BooleanOp, BooleanResult};

/// Prisms along `x`, each a triangle from the line `y = 2, z = 1`, over a range
/// of `x`.
type Wedge = ([(f64, f64); 2], (f64, f64));

/// Through the slab's top.
const CROSS: [(f64, f64); 2] = [(1.5, 1.5), (1.5, 0.5)];
/// Below the slab's top, one side on it.
const FLUSH: [(f64, f64); 2] = [(2.5, 0.5), (2.5, 1.0)];
/// The same on the other side of the line.
const FLUSH_BACK: [(f64, f64); 2] = [(1.25, 1.0), (1.5, 0.5)];
/// Through the slab's top on `FLUSH`'s side.
const CROSS_AHEAD: [(f64, f64); 2] = [(2.75, 0.5), (2.75, 1.25)];

/// The solid that `op` builds, or nothing.
#[track_caller]
fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => Some(built.body),
        Ok(BooleanResult::Empty) => None,
        other => panic!("{op:?}: {other:?}"),
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    fixtures::pinned_volume("the solid", body, tol()).volume
}

/// The lump of `wedges`, united in turn.
fn lump(wedges: &[Wedge]) -> AtRestBody<f64> {
    wedges
        .iter()
        .map(|&([p, q], x)| prism(&[(2.0, 1.0), p, q], x))
        .reduce(|lump, wedge| built(BooleanOp::Union, &lump, &wedge).unwrap())
        .unwrap()
}

fn slab() -> AtRestBody<f64> {
    let outline = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    prism(&outline, (-1.0, 5.0))
}

/// `op` of `a` and `b` is of volume `owed`, none where that is nothing.
#[track_caller]
fn makes(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>, owed: f64) {
    let got = built(op, a, b).as_ref().map_or(0.0, volume);
    assert!((got - owed).abs() < 1e-9, "{op:?}: {got}, owed {owed}");
}

/// `a`'s part inside `b` is `inside` in both orders, and its part outside is
/// the rest of it.
#[track_caller]
fn parts(a: &AtRestBody<f64>, b: &AtRestBody<f64>, inside: f64) {
    makes(BooleanOp::Intersect, a, b, inside);
    makes(BooleanOp::Intersect, b, a, inside);
    makes(BooleanOp::Subtract, a, b, volume(a) - inside);
}

/// **An edge that ends inside an edge of the division breaks it there**, on the
/// one side its piece is divided on: the flush wedge's corners rest inside the
/// edge that the other drew, or the other's inside the flush one's.
///
/// Red where the edge is not broken, where it is broken on both sides of the
/// null face or the discard is not told of it, and where the chord between the
/// stretches takes the whole edge's range.
#[test]
fn an_edge_that_ends_inside_a_divisions_edge_breaks_it_there() {
    parts(
        &lump(&[(CROSS, (0.0, 1.0)), (FLUSH, (0.25, 0.75))]),
        &slab(),
        0.1875,
    );
    parts(
        &lump(&[(CROSS, (0.0, 1.0)), (FLUSH, (0.5, 1.0))]),
        &slab(),
        0.1875,
    );
    parts(
        &lump(&[(CROSS, (0.0, 0.5)), (FLUSH, (0.0, 1.0))]),
        &slab(),
        0.1875,
    );
    parts(
        &lump(&[(FLUSH, (0.0, 1.0)), (CROSS, (0.5, 1.5))]),
        &slab(),
        0.25,
    );
}

/// **It breaks an edge that it runs on along**, and not only one that it leaves.
#[test]
fn an_edge_breaks_the_divisions_edge_that_it_runs_along() {
    let below = |x| ([(1.5, 1.0), (1.5, 0.5)], x);
    let beside = |x| ([(1.5, 1.0), (2.0, 0.5)], x);
    let through = ([(2.5, 0.5), (2.5, 1.5)], (1.5, 2.125));
    let wedges = [below((1.625, 2.5)), through, beside((0.75, 1.625))];
    parts(&lump(&wedges), &slab(), 0.296_875);
}

/// **Two kept edges that overlap along one line are each parted at the other's
/// ends**, so that no two chords leave one corner along one line.
#[test]
fn two_kept_edges_that_overlap_part_each_other() {
    parts(
        &lump(&[(FLUSH_BACK, (0.0, 0.75)), (FLUSH, (0.25, 0.75))]),
        &slab(),
        0.203_125,
    );
}

/// **An edge that the face holds from end to end is not parted**, though another
/// edge runs along a part of it.
#[test]
fn an_edge_held_from_end_to_end_is_not_parted() {
    let lump = lump(&[
        ([(1.5, 1.0), (1.5, 0.5)], (0.75, 2.0)),
        ([(2.5, 1.0), (2.5, 1.5)], (1.625, 2.0)),
        ([(2.0, 0.5), (2.5, 1.0)], (0.875, 1.0)),
    ]);
    let (slab, inside) = (slab(), 0.171_875);
    parts(&lump, &slab, inside);
    let whole = volume(&lump) + volume(&slab) - inside;
    makes(BooleanOp::Union, &lump, &slab, whole);
}

/// **A division's edge that runs past the kept edge's end** leaves a chord
/// beside it where the end is on another loop, and none where the face's
/// boundary turns back to the end along the line.
#[test]
fn an_edge_of_the_division_may_run_past_the_kept_edges_end() {
    let ahead = (CROSS_AHEAD, (0.5, 1.5));
    let whole = (CROSS, (0.0, 1.0));
    parts(&lump(&[(FLUSH, (0.0, 0.5)), whole, ahead]), &slab(), 0.375);
    // The flush wedge and the one through the top overlap over [0.5, 1]: a
    // third of the flush one's section, 1/24.
    parts(
        &lump(&[whole, (FLUSH, (0.0, 1.0)), ahead]),
        &slab(),
        19.0 / 48.0,
    );
}

/// **A bolt that stands on a plate, less a ledge that is sunk into the plate
/// and flush with the bolt's side.** The bolt's foot rests inside the edge that
/// the ledge's side draws on the plate's top.
#[test]
fn a_bolt_on_its_plate_less_a_flush_ledge() {
    let pose = fixtures::meeting::Pose::rest();
    let boxes = |what, boxes: &[_]| fixtures::meeting::posed_boxes(what, boxes, &pose, tol());
    let seat = boxes(
        "the seat",
        &[
            [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
            [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
        ],
    );
    let ledge = boxes("the ledge", &[[(0.2, 0.5), (-0.5, 0.5), (0.1, 0.4)]]);
    parts(&seat, &ledge, 0.03);
    makes(BooleanOp::Subtract, &ledge, &seat, 0.06);
}

/// **The two wedges at `Interval`**, along `z`: an edge breaks the other's in
/// its middle, at the certified scalar too.
#[test]
fn an_edge_that_ends_inside_a_divisions_edge_breaks_it_there_at_interval() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let prism = |outline: &[(f64, f64)], (from, to)| {
        let body = fixtures::prism_z::<Interval>(outline, from, to, tol()).body;
        sweep::test_support::finished("a prism", body, tol())
    };
    let wedge = |[p, q]: [(f64, f64); 2], along| prism(&[(2.0, 1.0), p, q], along);
    let (cross, flush) = (wedge(CROSS, (0.0, 1.0)), wedge(FLUSH, (0.25, 0.75)));
    let outline = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    let slab = prism(&outline, (-1.0, 5.0));
    let built = |result: Result<BooleanResult<Interval>, _>| match result {
        Ok(BooleanResult::Body(built)) => built.body,
        other => panic!("{other:?}"),
    };
    let lump = built(topo::union(&cross, &flush, tol()));
    let inside = built(topo::intersect(&lump, &slab, tol()));
    let resolution = fixtures::pinned_resolution(tol());
    let volume = topo::mass_properties(&inside, tol(), resolution)
        .expect("the solid is measured")
        .met()
        .expect("the solid is measured")
        .volume_bracket();
    assert!(volume.lo() <= 0.1875 && 0.1875 <= volume.hi(), "{volume:?}");
    assert!(volume.hi() - volume.lo() < 1e-9, "{volume:?}");
}
