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
use geom_core::Point3;
use topo::test_support as fixtures;
use topo::{AtRestBody, Body, BooleanBody, BooleanOp, BooleanResult, Cell, FaceKey, VertexKey};

/// Prisms along `x`, each a triangle from the line `y = 2, z = 1`, over a range
/// of `x`.
pub(crate) type Wedge = ([(f64, f64); 2], (f64, f64));

/// Through the slab's top.
pub(crate) const CROSS: [(f64, f64); 2] = [(1.5, 1.5), (1.5, 0.5)];
/// Below the slab's top, one side on it.
pub(crate) const FLUSH: [(f64, f64); 2] = [(2.5, 0.5), (2.5, 1.0)];
/// The same on the other side of the line.
const FLUSH_BACK: [(f64, f64); 2] = [(1.25, 1.0), (1.5, 0.5)];
/// Through the slab's top on `FLUSH`'s side.
pub(crate) const CROSS_AHEAD: [(f64, f64); 2] = [(2.75, 0.5), (2.75, 1.25)];

/// What `op` builds, or nothing.
#[track_caller]
fn done(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<BooleanBody<f64>> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => {
            stretches_run_as_they_say(&built);
            Some(built)
        }
        Ok(BooleanResult::Empty) => None,
        other => panic!("{op:?}: {other:?}"),
    }
}

/// The solid that `op` builds, or nothing.
#[track_caller]
fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    done(op, a, b).map(|built| built.body)
}

fn point(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

/// Each stretch along which a region that the operation lost bordered what it
/// kept runs to those of its ends that it says it runs to, and to no other, and
/// lies between them.
#[track_caller]
fn stretches_run_as_they_say(built: &BooleanBody<f64>) {
    let settler = built.naming.settler(&built.body);
    let near = 2.0 * tol().eps();
    for row in &built.naming.discards {
        let lost = built.lost.of(row);
        for s in row.bordered.iter().chain(&row.bordered_through) {
            // An end that a later stage of the operation took is on no vertex.
            let ends = [s.ends.0, s.ends.1].map(|v| match settler.settle(v) {
                Ok(Cell::Vertex(v)) => Some(point(&built.body, v)),
                _ => None,
            });
            let [Some(p), Some(q)] = ends else { continue };
            let (u, w) = lost.body().edge_vertices(s.edge).unwrap();
            let [u, w] = [u, w].map(|v| point(lost.body(), v));
            let at = |p: Point3<f64>| (u - p).norm() < near || (w - p).norm() < near;
            assert_eq!((at(p), at(q)), s.reaches, "{u:?} {w:?} between {p:?} {q:?}");
            let length = (q - p).norm();
            for x in [u, w] {
                let off = (x - p).norm() + (q - x).norm() - length;
                assert!(off < near, "{x:?} between {p:?} and {q:?}");
            }
        }
    }
}

/// Which faces of the operands each face of the result holds, sorted; the
/// operands the other way round where `swapped`.
fn held(built: &BooleanBody<f64>, swapped: bool) -> Vec<Vec<(usize, FaceKey)>> {
    let of = |f| {
        let faces = built.holdings.of(f).and_then(|held| held.faces());
        let faces = faces.expect("the face's holding is read").iter();
        let mut faces: Vec<_> = faces
            .map(|&(operand, face)| (if swapped { 1 - operand } else { operand }, face))
            .collect();
        faces.sort();
        faces
    };
    let mut faces: Vec<_> = built.body.faces().map(|(f, _)| of(f)).collect();
    faces.sort();
    faces
}

pub(crate) fn volume(body: &AtRestBody<f64>) -> f64 {
    fixtures::pinned_volume("the solid", body, tol()).volume
}

/// `parts` united in turn.
fn united(parts: impl IntoIterator<Item = AtRestBody<f64>>) -> AtRestBody<f64> {
    let unite = |lump, part| built(BooleanOp::Union, &lump, &part).unwrap();
    parts.into_iter().reduce(unite).unwrap()
}

/// The lump of `wedges`.
pub(crate) fn lump(wedges: &[Wedge]) -> AtRestBody<f64> {
    let wedges = wedges.iter();
    united(wedges.map(|&([p, q], x)| prism(&[(2.0, 1.0), p, q], x)))
}

pub(crate) fn slab() -> AtRestBody<f64> {
    let outline = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    prism(&outline, (-1.0, 5.0))
}

/// `op` of `a` and `b` is of volume `owed`, none where that is nothing, to within
/// what an edge moved by two band's zeros adds.
#[track_caller]
pub(crate) fn makes(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>, owed: f64) {
    let got = built(op, a, b).as_ref().map_or(0.0, volume);
    let near = (2.0 * tol().eps()).max(1e-9);
    assert!((got - owed).abs() < near, "{op:?}: {got}, owed {owed}");
}

/// `a`'s part inside `b` is `inside` in both orders, its faces holding the same
/// faces of the two, and its part outside is the rest of it.
#[track_caller]
fn parts(a: &AtRestBody<f64>, b: &AtRestBody<f64>, inside: f64) {
    makes(BooleanOp::Intersect, a, b, inside);
    makes(BooleanOp::Intersect, b, a, inside);
    makes(BooleanOp::Subtract, a, b, volume(a) - inside);
    let [one, other] = [(a, b), (b, a)].map(|(x, y)| done(BooleanOp::Intersect, x, y).unwrap());
    assert_eq!(held(&one, false), held(&other, true));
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

/// **Two wedges a gap apart whose edges are in band of one line** are no edges
/// that overlap, since each is clear past the other's end: whether their lines are
/// one is left open, and nothing asks it. The second stands on either side of the
/// line.
///
/// Red where the line is asked first and refuses.
#[test]
fn wedges_a_gap_apart_and_in_band_of_one_line_build() {
    let off = 5.0 * tol().eps();
    let first = prism(&[(2.0, 1.0), FLUSH[0], FLUSH[1]], (0.0, 0.5));
    let slab = slab();
    for outline in [
        [(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)],
        [(2.0, 1.0), (1.5, 1.0), (1.5, 0.5)],
    ] {
        let second = prism(&outline.map(|(y, z)| (y + off, z)), (1.5, 2.0));
        let lump = united([first.clone(), second]);
        parts(&lump, &slab, 0.125);
    }
}

/// **A corner that pierces a divided face where one piece passes the point
/// twice** is held by the piece's corner at either of its two vertices there. Two
/// of the lump's corners stand on the slab's top at `(1.75, 2, 1)`.
///
/// Red where the face's division names one vertex of a piece at a point.
#[test]
fn a_piece_that_passes_a_pierce_twice_holds_its_corner_at_either() {
    let prisms = [
        ([(2.0, 1.75), (1.69, 1.31), (2.0, 1.0)], (1.25, 2.0)),
        ([(1.62, 1.0), (2.0, 1.0), (2.0, 1.5)], (1.75, 2.0)),
        ([(2.43, 1.43), (2.0, 1.0), (2.31, 1.0)], (0.5, 1.75)),
        ([(2.82, 1.0), (2.0, 1.0), (2.47, 0.53)], (1.75, 2.875)),
        ([(2.19, 1.19), (1.63, 1.37), (2.0, 1.0)], (1.375, 2.5)),
    ];
    let lump = united(prisms.map(|(outline, x)| prism(&outline, x)));
    let slab = slab();
    let outside = built(BooleanOp::Subtract, &lump, &slab).unwrap();
    let whole = volume(&slab) + volume(&outside);
    makes(BooleanOp::Union, &slab, &lump, whole);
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

/// The boxes `[x, y, z]` as the solids of one body.
fn solids(boxes: &[[(f64, f64); 3]]) -> AtRestBody<f64> {
    let pose = fixtures::meeting::Pose::rest();
    fixtures::meeting::posed_boxes("the solids", boxes, &pose, tol())
}

/// A slab that the solids below stand on.
fn floor() -> AtRestBody<f64> {
    solids(&[[(-2.0, 2.0), (-2.0, 2.0), (-0.5, 0.0)]])
}

/// How high they stand.
const UP: (f64, f64) = (0.0, 0.5);

/// **Two blocks side by side on a slab, their ends even at one corner, or within
/// the band's zero of it**, are what they were once the slab is cut away. They are
/// one body of two solids, so the corner is two vertices with a point each, and
/// one place on the slab. Whichever end is even, along either axis, and whichever
/// block is written first.
///
/// Red where vertices are at one place by their point's record alone, or by equal
/// numbers.
#[test]
fn two_blocks_even_at_one_end_less_the_slab_that_they_stand_on() {
    let slab = floor();
    for off in [0.0, 0.3 * tol().eps()] {
        for [long, short] in [[(0.0, 1.0), (off, 0.5)], [(0.0, 1.0), (0.5, 1.0 + off)]] {
            for blocks in [
                [[long, (0.0, 0.6), UP], [short, (-0.6, 0.0), UP]],
                [[(0.0, 0.6), short, UP], [(-0.6, 0.0), long, UP]],
            ] {
                for blocks in [blocks, [blocks[1], blocks[0]]] {
                    makes(BooleanOp::Subtract, &solids(&blocks), &slab, 0.45);
                }
            }
        }
    }
}

/// **Two corners a hair apart break the edge that they rest inside.** The first two
/// blocks have a corner each at one place, half a band's zero from either, and it
/// is inside the edge that the third draws, which is sunk into the slab. The way
/// each kept edge leaves its own corner is read from the place.
///
/// Red where it is read from the corner.
#[test]
fn two_corners_a_hair_apart_break_one_edge() {
    let hair = 0.9 * tol().eps();
    let blocks = [
        [(0.5, 0.75), (-0.6, 0.0), UP],
        [(0.5, 1.0), (0.0, 0.6), (-0.25, 0.5)],
        [(0.75, 1.25), (-0.6, -hair), UP],
    ];
    let slab = floor();
    for order in [[0, 1, 2], [2, 1, 0]] {
        let blocks = solids(&order.map(|i| blocks[i]));
        makes(BooleanOp::Subtract, &blocks, &slab, 0.375);
    }
}

/// **Two blocks whose edges overlap most of a band's zero apart** lie along one line,
/// every corner of either on the other's edge. The outline that they draw on the
/// slab steps from one edge to the other at each corner, and turns there by more
/// than any of them stands off. The blocks' other edges leave square to it, on one
/// side of it or the other, where the turn has no say.
///
/// Red where the corner's turn is asked all the same.
#[test]
fn two_edges_a_hair_apart_that_overlap_draw_one_line() {
    let hair = 0.9 * tol().eps();
    let blocks = [
        [(0.5, 1.5), (0.0, 0.6), UP],
        [(0.0, 0.75), (-0.6, -hair), UP],
    ];
    let slab = floor();
    for blocks in [blocks, [blocks[1], blocks[0]]] {
        makes(BooleanOp::Subtract, &solids(&blocks), &slab, 0.525);
    }
}

/// **Three blocks with a corner each in a row** stand at one place where each two
/// of the corners are within the band's zero of one another. Where the two end ones
/// are in band of each other there is no telling, and the operation refuses, in
/// whichever order the blocks are written.
#[test]
fn three_corners_in_a_row_are_one_place_or_refuse() {
    let slab = floor();
    let row = |step: f64| {
        let step = step * tol().eps();
        [
            [(0.0, 1.0), (0.0, 0.6), UP],
            [(0.5, 1.0 + step), (-0.6, 0.0), UP],
            [(1.0 + 2.0 * step, 1.5), (-0.6, 0.0), UP],
        ]
    };
    for order in [[0, 1, 2], [1, 2, 0], [2, 1, 0]] {
        let near = order.map(|i| row(0.45)[i]);
        makes(BooleanOp::Subtract, &solids(&near), &slab, 0.6);
        let far = solids(&order.map(|i| row(0.8)[i]));
        let sweep = topo::SweepStrategy::Realized;
        let refused = topo::boolean_op_with(BooleanOp::Subtract, &far, &slab, sweep, tol());
        assert!(
            matches!(refused, Err(topo::BooleanError::Escalated(_))),
            "{order:?}: {refused:?}"
        );
    }
}

/// **A broken edge's own copy is found by the edges that were not broken.** Three
/// wedges on a line of a plate's top, met with a prism that has the line in its
/// own: the section face passes an end of a broken edge more than once, so the kept
/// side is read off the edge's place in the loop.
///
/// Red where the loop is read with the broken vertices in it.
#[test]
fn a_broken_edge_is_paired_by_its_place_in_the_loop() {
    let upright = |outline: &[(f64, f64)], (from, to)| {
        let body = fixtures::prism_z::<f64>(outline, from, to, tol()).body;
        sweep::test_support::finished("a prism", body, tol())
    };
    let lump = united([
        prism(&[(0.0, 0.0), (0.0, -0.4), (0.2, -0.34)], (0.0, 0.75)),
        prism(&[(0.0, 0.0), (-0.4, 0.72), (-0.64, 0.56)], (0.25, 2.0)),
        prism(&[(0.0, 0.0), (-0.48, 0.42), (-0.6, 0.0)], (1.25, 1.5)),
        upright(&[(0.0, -2.0), (3.0, 2.0), (0.0, 2.0)], (-0.5, 0.0)),
    ]);
    let tool = upright(&[(0.25, -0.5), (1.75, -0.5), (0.25, 0.5)], (-0.25, 0.25));
    let inside = volume(&built(BooleanOp::Intersect, &tool, &lump).unwrap());
    parts(&lump, &tool, inside);
}

/// **Two blocks on a slab at `Interval`, the end of one moving**: at one place with
/// the other's at every member, clear of it at every member, or open where some
/// members are at it and some in band.
#[test]
fn a_block_whose_end_moves_past_the_others_is_told_apart_at_interval() {
    use geom_core::{Interval, Real as _};
    let eps = tol().eps();
    let blocks = |end: Interval| {
        let mut body = Body::<Interval>::new();
        for (x, y) in [
            (
                [Interval::from_f64(0.0), Interval::from_f64(1.0)],
                (0.0, 0.6),
            ),
            ([Interval::from_f64(0.5), end], (-0.6, 0.0)),
        ] {
            let place = |u: f64, v, w| {
                let [v, w] = [v, w].map(Interval::from_f64);
                Point3::new(x[usize::from(u > 0.5)], v, w)
            };
            let outline = [(0.0, y.0), (1.0, y.0), (1.0, y.1), (0.0, y.1)];
            let certified = fixtures::FaceGeometry::Certified;
            fixtures::prism_ops(&mut body, &outline, UP, place, certified, tol());
        }
        fixtures::describe_as_intersections(&mut body, tol());
        sweep::test_support::finished("the blocks", body, tol())
    };
    let slab = fixtures::prism_z::<Interval>(
        &[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)],
        -0.5,
        0.0,
        tol(),
    )
    .body;
    let slab = sweep::test_support::finished("the slab", slab, tol());
    let less = |lo: f64, hi: f64| {
        let end = Interval::from_bounds(1.0 + lo * eps, 1.0 + hi * eps);
        topo::subtract(&blocks(end), &slab, tol())
    };
    for (lo, hi) in [(-0.05, 0.05), (20.0, 20.1)] {
        let kept = less(lo, hi);
        assert!(
            matches!(kept, Ok(BooleanResult::Body(_))),
            "{lo} {hi}: {kept:?}"
        );
    }
    let open = less(0.95, 1.05);
    let Err(topo::BooleanError::Escalated(asked)) = &open else {
        panic!("{open:?}");
    };
    assert!(
        !asked.reading().terminal_sliver,
        "a split may decide it: {asked:?}"
    );
}
