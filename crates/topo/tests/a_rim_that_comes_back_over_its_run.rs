//! **A straight edge along part of a spline rim that comes back over it.**
//! A post stands on one spline wall and one flat one. Its top rim leaves
//! `(0.4, 0.3)` straight along `y = 0.3`, turns past `x = 1`, and comes back
//! down over that line at `x = 0.1`. A block on the post has its lower front
//! edge on the line from `x = 0` to `0.9`: along the rim from `0.4` on, across
//! the post's top from `0.1` to `0.4`, and out over the wall at `x = 0.1`.

#![allow(clippy::unwrap_used)]

use geom_core::{Point3, Tol};
use topo::test_support::{
    FaceGeometry, barrel_segment, describe_as_intersections, finished, prism_ops,
    straight_wall,
};
use topo::{AtRestBody, Body, BooleanError};

fn tol() -> Tol {
    Tol::witness()
}

fn post() -> AtRestBody<f64> {
    let wall = straight_wall(&[
        (0.4, 0.3),
        (0.475, 0.3),
        (0.625, 0.3),
        (0.775, 0.3),
        (0.925, 0.3),
        (1.075, 0.3),
        (1.2, 0.32),
        (1.25, 0.45),
        (1.2, 0.58),
        (1.0, 0.6),
        (0.8, 0.6),
        (0.6, 0.6),
        (0.4, 0.6),
        (0.1, 0.58),
        (0.1, 0.48),
        (0.1, 0.36),
        (0.1, 0.22),
        (0.1, 0.1),
    ]);
    finished("the post", barrel_segment(&wall, (0.0, 1.0), tol()), tol())
}

/// The block over `x ∈ (0, 0.9)`, `y ∈ (0.3, 0.8)` at `z = 1`, its front
/// leaning back.
fn block() -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let lean = |x, y, z: f64| Point3::new(x, y + (z - 1.0) * 0.4 * (0.8 - y), z);
    let foot = [(0.0, 0.3), (0.9, 0.3), (0.9, 0.8), (0.0, 0.8)];
    prism_ops(
        &mut body,
        &foot,
        (1.0, 2.0),
        lean,
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    finished("the block", body, tol())
}

/// **Neither order answers with a body, and each refuses at a place of its
/// own**: the post first where its rim lies in the block's leaning front, and
/// the block first where an edge of the join is described
/// (`work/sectarms/a-corner-on-a-side-with-a-spline-carrier-is-not-handed-to-the-guard.md`).
/// A body, once there is one, has the two volumes' sum.
#[test]
fn the_block_and_the_post_refuse() {
    let (post, block) = (post(), block());
    let post_first = topo::union(&post, &block, tol());
    assert!(
        matches!(
            post_first,
            Err(BooleanError::SplineCrossingUnsettled { .. })
        ),
        "the post first: {post_first:?}"
    );
    let block_first = topo::union(&block, &post, tol());
    assert!(
        matches!(block_first, Err(BooleanError::Join(_))),
        "the block first: {block_first:?}"
    );
}
