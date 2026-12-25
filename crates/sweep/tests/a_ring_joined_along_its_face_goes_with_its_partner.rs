//! **A ring whose every corner stands on the run that divides its face goes
//! to one piece of it**, by the middles of its own edges, or where those lie
//! on the run as well, by the segments still to be joined to it: where they
//! end, and where nothing they reach is placed, their own middles (`topo`'s
//! `ChordJoiner::rehome_rings`).
//!
//! Each solid is held to one volume and one count of cells whichever operand
//! is written first and whichever way the lump was united.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{prism, shape, tol};
use sweep::test_support::finished;
use topo::test_support as fixtures;
use topo::{AtRestBody, BooleanResult, join_segments_in_order};

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> topo::BooleanBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{other:?}"),
    }
}

fn upright(profile: &[(f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let body = fixtures::prism_z::<f64>(profile, z.0, z.1, tol()).body;
    finished("a prism", body, tol())
}

/// `op` of `a` and `b` builds, of `volume` where given.
fn built(
    op: topo::BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    volume: Option<f64>,
) -> topo::BooleanBody<f64> {
    let built = match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{op:?}: {other:?}"),
    };
    if let Some(volume) = volume {
        let v = fixtures::pinned_volume("the solid", &built.body, tol()).volume;
        assert!((v - volume).abs() < 1e-9, "{op:?}: {v} {volume}");
    }
    built
}

/// [`built`] gives one shape with the join's segments taken in its own order,
/// and from each of them round, both ways: the count of its segments.
fn one_body_in_every_order(
    op: topo::BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    volume: Option<f64>,
) -> usize {
    let first = shape(&built(op, (a, b), volume));
    let sites = fixtures::boolean_segment_sites(op, a, b, tol()).unwrap();
    let n = sites.map_or(0, |(_, sites)| sites.len());
    for turned in 0..n {
        let forward: Vec<usize> = (0..n).map(|i| (i + turned) % n).collect();
        let back = forward.iter().rev().copied().collect();
        for order in [forward, back] {
            join_segments_in_order(Some(order.clone()));
            let got = shape(&built(op, (a, b), None));
            join_segments_in_order(None);
            assert_eq!(got, first, "{op:?} {order:?}");
        }
    }
    n
}

/// The frame and the plug in its hole, united in either order, and the plate
/// they are sunk in, flush with its top: each corner of the plug stands inside
/// a side of the hole.
fn flush() -> ([AtRestBody<f64>; 2], AtRestBody<f64>) {
    let square = |half: f64| [(half, 0.0), (0.0, half), (-half, 0.0), (0.0, -half)];
    let frame = topo::subtract(
        &upright(&square(2.0), (1.0, 2.0)),
        &upright(&square(1.5), (0.0, 3.0)),
        tol(),
    );
    let Ok(BooleanResult::Body(frame)) = frame else {
        panic!("the frame: {frame:?}");
    };
    let c = 0.75;
    let plug = upright(&[(c, c), (-c, c), (-c, -c), (c, -c)], (1.0, 2.0));
    let plate = upright(
        &[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)],
        (0.5, 2.0),
    );
    let lumps = [
        united(&frame.body, &plug).body,
        united(&plug, &frame.body).body,
    ];
    (lumps, plate)
}

/// Each operation that builds on [`flush`]'s lump and plate, with its volume.
const FLUSH: [(topo::BooleanOp, f64); 2] = [
    (topo::BooleanOp::Union, 54.0),
    (topo::BooleanOp::Intersect, 8.0 - 4.5 + 2.25),
];

/// **A plug with its corners inside the sides of a frame's hole, flush with
/// the top of the plate they are sunk in.** On that plane the plug's outline
/// has every corner on the hole's. Where the hole is joined first the plug is
/// four lone struts, all on the run; where the plug is, it is a finished ring
/// whose every corner is.
///
/// Red where the middles of the plug's segments still to be joined are not
/// asked, and where those of its own edges are not.
#[test]
fn a_plug_in_a_frames_hole_meets_the_plate_they_are_flush_with() {
    let (lumps, plate) = flush();
    for lump in &lumps {
        for pair in [(lump, &plate), (&plate, lump)] {
            for (op, volume) in FLUSH {
                built(op, pair, Some(volume));
            }
        }
    }
}

/// **The same in every turn of the join's list, both ways**: some join the
/// frame's outline while the plug waits on the hole's edge, and go round both.
///
/// Red where a ring that waits is left behind by a run round it.
#[test]
fn a_plug_in_a_frames_hole_meets_the_plate_in_every_order() {
    let (lumps, plate) = flush();
    for lump in &lumps {
        let mut joined = 0;
        for pair in [(lump, &plate), (&plate, lump)] {
            for (op, volume) in FLUSH {
                joined += one_body_in_every_order(op, pair, Some(volume));
            }
        }
        // One of each operation's two ways round keeps an operand whole and
        // joins nothing. The other joins the outlines of the frame, its hole
        // and the plug.
        assert_eq!(joined, 2 * 12);
    }
}

/// **Six wedges along one line, united with the slab they stand on.** A ring
/// of the slab's top is joined to a second strut along the line and has every
/// vertex and every middle on the run. The segments still to be joined to it
/// say its side (chain 1860 of
/// `work/boxfinish/a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments.md`).
///
/// Red where such a ring refuses, or goes to a piece by the order it is
/// asked in.
#[test]
fn a_ring_along_a_run_goes_with_the_segments_still_to_be_joined_to_it() {
    let wedges = [
        ((45.0, 0.6941), (135.0, 0.3152), (0.625, 1.5), 0),
        ((180.0, 0.5081), (225.0, 0.6742), (0.625, 1.875), 2),
        ((45.0, 0.3973), (90.0, 0.6917), (0.625, 0.75), 1),
        ((0.0, 0.7167), (90.0, 0.7161), (1.0, 1.5), 1),
        ((0.0, 0.5231), (45.0, 0.4142), (1.375, 2.125), 1),
        ((315.0, 0.6005), (0.0, 0.7170), (1.625, 2.125), 1),
    ];
    let lump = wedges
        .iter()
        .map(|&(a, b, x, from)| {
            let at = |(angle, far): (f64, f64)| {
                let angle = angle.to_radians();
                (2.0 + far * angle.cos(), 1.0 + far * angle.sin())
            };
            let mut profile = [(2.0, 1.0), at(a), at(b)];
            profile.rotate_left(from);
            prism(&profile, x)
        })
        .reduce(|lump, wedge| united(&lump, &wedge).body)
        .unwrap();
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        (-1.0, 5.0),
    );
    assert_eq!(
        one_body_in_every_order(topo::BooleanOp::Union, (&lump, &slab), None),
        15
    );
}
