//! **A bored prism through a ball's seam builds one solid whatever order its
//! segments are joined in, and whichever body is written first.** A join
//! can wall off the whole ball but the piece beside its seam that the prism
//! comes through. The far hole is finished by then, stands clear of the run,
//! and has nothing left to be joined to, and every point of the old face's
//! outline is on the run. So the hole is placed by whether the new face holds
//! it (`topo`'s `chord_join::ring_in_face`).
//!
//! The solids are held to each other by volume and by their counts of cells,
//! and not by their edges: which of two equal pieces of the seam an annulus on
//! the ball keeps follows the order
//! (`work/boxfinish/which-of-two-seam-pieces-a-spheres-annulus-keeps-follows-how-the-sketch-was-started.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{prism, tol};
use geom_core::Vec3;
use sweep::test_support::{ball_poled_z, finished};
use topo::test_support as fixtures;
use topo::{AtRestBody, BooleanOp, BooleanResult, join_segments_in_order};

fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> topo::BooleanBody<f64> {
    let built = match op {
        BooleanOp::Union => topo::union(a, b, tol()),
        BooleanOp::Intersect => topo::intersect(a, b, tol()),
        BooleanOp::Subtract => topo::subtract(a, b, tol()),
    };
    match built {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{op:?}: {other:?}"),
    }
}

/// A regular `n`-gon of radius `h` about `(y, z)`, its first corner at the
/// angle `turned` and its profile started at corner `from`, along `x`.
fn bar(
    (n, h, turned): (usize, f64, f64),
    (y, z): (f64, f64),
    from: usize,
    x: (f64, f64),
) -> AtRestBody<f64> {
    let mut profile: Vec<_> = (0..n)
        .map(|k| turned + core::f64::consts::TAU * k as f64 / n as f64)
        .map(|t| (y + h * t.cos(), z + h * t.sin()))
        .collect();
    profile.rotate_left(from);
    prism(&profile, x)
}

/// The bar with a bore of half its radius, each started at its own corner.
fn bored(
    shape: (usize, f64, f64),
    at: (f64, f64),
    (outer, bore): (usize, usize),
) -> AtRestBody<f64> {
    let (n, h, turned) = shape;
    let through = bar((n, 0.5 * h, turned), at, bore, (-3.0, 3.0));
    op(
        BooleanOp::Subtract,
        &bar(shape, at, outer, (-2.0, 2.0)),
        &through,
    )
    .body
}

fn ball(at: f64) -> AtRestBody<f64> {
    let ball = ball_poled_z(1.0, Vec3::new(0.0, 0.0, at), tol());
    finished("the ball", ball, tol())
}

/// Each operation on `a` and `b`, either first, is one solid in every
/// rotation of its segments, forwards and backwards.
#[track_caller]
fn one_solid(a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let measured = |built: &topo::BooleanBody<f64>| {
        let body = &built.body;
        let rings: usize = body.faces().map(|(_, f)| f.rings.len()).sum();
        let cells = [
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
            body.solids().count(),
            rings,
        ];
        let volume = fixtures::pinned_volume("the solid", body, tol()).volume;
        (cells, volume)
    };
    for (which, x, y) in [
        (BooleanOp::Union, a, b),
        (BooleanOp::Union, b, a),
        (BooleanOp::Intersect, a, b),
        (BooleanOp::Intersect, b, a),
        (BooleanOp::Subtract, a, b),
        (BooleanOp::Subtract, b, a),
    ] {
        let (_, sites) = fixtures::boolean_segment_sites(which, x, y, tol())
            .unwrap()
            .unwrap();
        let n = sites.len();
        let (cells, volume) = measured(&op(which, x, y));
        for turned in 0..n {
            let forward: Vec<usize> = (0..n).map(|i| (i + turned) % n).collect();
            let back = forward.iter().rev().copied().collect();
            for order in [forward, back] {
                join_segments_in_order(Some(order.clone()));
                let built = op(which, x, y);
                join_segments_in_order(None);
                let (got, v) = measured(&built);
                assert_eq!(got, cells, "{which:?} {order:?}");
                assert!(
                    (v - volume).abs() < 1e-12,
                    "{which:?} {order:?}: {v} {volume}"
                );
            }
        }
    }
}

/// `bored/8` of the draw that found it: refused the prism first.
#[test]
fn a_bored_triangle_through_a_ball_is_one_solid_in_every_order() {
    let tube = bored((3, 0.2, 0.09563865969832686), (0.0, 0.7), (0, 2));
    one_solid(&tube, &ball(1.0));
}

/// `bored/43`: refused the ball first. Which part of the ball the run walls
/// off is the new face's sense to say.
#[test]
fn a_bored_square_beside_a_balls_seam_is_one_solid_in_every_order() {
    let tube = bored((4, 0.2, 0.6483421913143428), (-0.1, 0.7), (2, 0));
    one_solid(&ball(1.0), &tube);
}

/// The square tube of
/// `work/boxfinish/a-ring-clear-of-a-run-on-a-ball-reads-no-side-of-it.md`, at
/// each pair of corners the squares were seen started at.
#[test]
fn a_ball_less_a_square_tube_is_one_solid_whatever_corners_its_sketch_starts_at() {
    let (y, z) = (0.07693879425916597, -0.10678091399722386);
    let square = |half: f64, from: usize, x| {
        let mut p = [
            (y - half, z - half),
            (y + half, z - half),
            (y + half, z + half),
            (y - half, z + half),
        ];
        p.rotate_left(from);
        prism(&p, x)
    };
    let ball = ball(0.0);
    let mut first = None;
    for (outer, bore) in [(0, 0), (2, 3), (3, 2)] {
        let tube = op(
            BooleanOp::Subtract,
            &square(0.21493150007761103, outer, (-3.0, 3.0)),
            &square(0.049596587968348836, bore, (-4.0, 4.0)),
        );
        let sites = fixtures::boolean_segment_sites(BooleanOp::Subtract, &ball, &tube.body, tol());
        let n = sites.unwrap().unwrap().1.len();
        let turns = (0..n).flat_map(|turned| {
            let forward: Vec<usize> = (0..n).map(|i| (i + turned) % n).collect();
            let back = forward.iter().rev().copied().collect();
            [forward, back]
        });
        for order in core::iter::once(None).chain(turns.map(Some)) {
            join_segments_in_order(order.clone());
            let left = op(BooleanOp::Subtract, &ball, &tube.body).body;
            join_segments_in_order(None);
            let volume = fixtures::pinned_volume("what is left", &left, tol()).volume;
            let got = (
                left.faces().count(),
                left.edges().count(),
                left.solids().count(),
            );
            let (cells, first) = *first.get_or_insert((got, volume));
            assert_eq!(got, cells, "started at {outer} and {bore}, {order:?}");
            assert!((volume - first).abs() < 1e-12, "{volume} {first}");
        }
    }
}

/// **A ring on a round face reads one side by a path to the old face's
/// outline and by whether the new face holds it**, wherever a path reads it,
/// over the operations of the rows above.
#[test]
fn a_ring_on_a_round_face_reads_one_side_by_path_and_by_door() {
    let ball = ball(1.0);
    let ((), read) = topo::ring_readings_in(|| {
        for (shape, at, from) in [
            ((3, 0.2, 0.09563865969832686), (0.0, 0.7), (0, 2)),
            ((4, 0.2, 0.6483421913143428), (-0.1, 0.7), (2, 0)),
        ] {
            let tube = bored(shape, at, from);
            for which in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
                op(which, &tube, &ball);
                op(which, &ball, &tube);
            }
        }
    });
    assert!(read.alike > 0 && read.apart == 0, "{read:?}");
}
