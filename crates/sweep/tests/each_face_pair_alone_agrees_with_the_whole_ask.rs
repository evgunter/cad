//! **Each face pair asked alone agrees with the whole ask**
//! (`[topology.tiers]`: the embedding certificate is one fact per pair of
//! faces). Over holding bodies that span the shapes — planar, a Boolean
//! chain, revolves, lofts, a cut curved body — the at-rest gate's
//! question over each pair of a solid's faces alone holds where the whole
//! holds, and the pairs' receipts sum to the whole's, so a fact kept per
//! pair is the fact the whole ask derives.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Tol, Vec3};
use sweep::test_support::{
    ball_poled_z, brick, cube, dome, finished, lantern, lentil, loft_prism, lofted_cylinder,
    swept_elbow, waisted,
};
use topo::test_support::lone_pairs_agree;
use topo::{AtRestBody, Body, BooleanResult};

/// `body`'s pairs asked alone, panicking where they do not agree.
fn agrees(what: &str, body: &AtRestBody<f64>, tol: Tol) -> usize {
    lone_pairs_agree(body, tol).unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// The result of `a − b`, a body.
fn less(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    match topo::subtract(a, b, tol) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what} builds: {other:?}"),
    }
}

/// A finished body from a fixture.
fn fin(what: &str, body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    finished(what, body, tol)
}

#[test]
fn planar_revolved_and_lofted_bodies_agree_pair_by_pair() {
    let t = Tol::witness();
    let mut pairs = 0;
    for (what, body) in [
        ("the cube", cube::<f64>(1.0, t)),
        ("the dome", dome(1.0, t)),
        ("the waisted revolve", waisted(t)),
        ("the lantern", lantern(t)),
        ("the lentil", lentil(t)),
        ("the lofted prism", loft_prism(t)),
        ("the lofted cylinder", lofted_cylinder(2.0, t)),
        ("the swept elbow", swept_elbow(t)),
    ] {
        pairs += agrees(what, &fin(what, body, t), t);
    }
    assert!(
        pairs > 100,
        "the bodies span more than a handful of pairs: {pairs}"
    );
}

#[test]
fn a_boolean_chain_and_a_cut_curved_body_agree_pair_by_pair() {
    let t = Tol::witness();
    let plate = fin("the plate", cube::<f64>(4.0, t), t);
    let slot = |x: f64| fin("a slot", brick((x, x + 0.4), (0.5, 3.5), (2.0, 5.0), t), t);
    let one = less("one slot", &plate, &slot(0.5), t);
    let two = less("two slots", &one, &slot(1.5), t);
    let three = less("three slots", &two, &slot(2.5), t);
    for (what, body) in [
        ("one slot", &one),
        ("two slots", &two),
        ("three slots", &three),
    ] {
        agrees(what, body, t);
    }
    let ball = fin(
        "the ball",
        ball_poled_z(1.0, Vec3::new(4.0, 4.0, 4.0), t),
        t,
    );
    agrees(
        "the plate less a ball at its corner",
        &less("the cut", &plate, &ball, t),
        t,
    );
}
