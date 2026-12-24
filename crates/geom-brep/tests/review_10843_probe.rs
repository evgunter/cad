//! Reviewer probe for PR 10843 (not for merge): the coaxial door's
//! tangent circles are dropped one by one, each with its own reach row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::FRAC_PI_4;
use geom::Surface;
use geom_brep::{ClassCarrier, ExtentBall, PairSection, SectionDecision, SectionRead};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

fn frame(at: Placed, origin: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
    let axis = at.vec(axis.normalize());
    geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0)
}

fn cone(at: Placed) -> Surface<f64> {
    Surface::Cone {
        frame: frame(at, Point3::origin(), Vec3::unit_z()),
        half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
    }
}

fn torus(at: Placed, z: f64, big_r: f64, r: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(at, Point3::new(0.0, 0.0, z), Vec3::unit_z()),
        ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
    }
}

fn read(a: &Surface<f64>, b: &Surface<f64>, region: Option<ExtentBall<f64>>) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, region, None::<NoLane>, band()).expect("the pose") {
        SectionRead::Built(section) => section,
        SectionRead::Elsewhere(door) => door
            .on_the_value(a, b, region, band())
            .expect("on the value")
            .expect("the section"),
    }
}

/// (crossing circles, tangent circles' mean heights along the axis, tangency verdicts)
fn tally(at: Placed, s: &PairSection<f64>) -> (usize, Vec<f64>, usize) {
    let listed = s.counted().expect("counted");
    let axis = at.vec(Vec3::unit_z());
    let o = at.point(Point3::origin());
    let mut crossing = 0;
    let mut tangent = Vec::new();
    for c in listed {
        match &c.carrier {
            ClassCarrier::Closed(_) => crossing += 1,
            ClassCarrier::Tangent(circle) => tangent.push((circle.eval(0.3) - o).dot(axis)),
            other => panic!("unexpected carrier {other:?}"),
        }
    }
    let verdicts = s
        .decided()
        .iter()
        .filter(|z| matches!(z.decision, SectionDecision::Tangency(_)))
        .count();
    (crossing, tangent, verdicts)
}

/// A torus about the apex with `r = R·cos α` is tangent to both nappes,
/// along the circles of radius 1 at heights ±1. A region reaching only
/// the upper circle keeps that circle and one tangency.
#[test]
fn review_10843_two_tangent_circles_drop_one_by_one() {
    for at in [Placed::identity(), Placed::oblique()] {
        let (k, t) = (cone(at), torus(at, 0.0, 2.0, 2f64.sqrt()));
        for (order, a, b) in [("k,t", &k, &t), ("t,k", &t, &k)] {
            let none = tally(at, &read(a, b, None));
            assert_eq!(
                (none.0, none.1.len(), none.2),
                (0, 2, 2),
                "{at:?} {order} no region: {none:?}"
            );
            // Upper circle's ball: about (0,0,1), radius 1. Lower: (0,0,-1).
            let upper = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, 3.0)), 1.5);
            let got = tally(at, &read(a, b, Some(upper)));
            assert_eq!(
                (got.0, got.1.len(), got.2),
                (0, 1, 1),
                "{at:?} {order} upper: {got:?}"
            );
            assert!(
                (got.1[0] - 1.0).abs() < 1e-6,
                "{at:?} {order} the upper circle kept: {got:?}"
            );
            let lower = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, -3.0)), 1.5);
            let got = tally(at, &read(a, b, Some(lower)));
            assert_eq!(
                (got.0, got.1.len(), got.2),
                (0, 1, 1),
                "{at:?} {order} lower: {got:?}"
            );
            assert!(
                (got.1[0] + 1.0).abs() < 1e-6,
                "{at:?} {order} the lower circle kept: {got:?}"
            );
            let far = ExtentBall::fixture(at.point(Point3::new(9.0, 0.0, 0.0)), 1.0);
            let got = tally(at, &read(a, b, Some(far)));
            assert_eq!(
                (got.0, got.1.len(), got.2),
                (0, 0, 0),
                "{at:?} {order} far: {got:?}"
            );
        }
    }
}

/// A torus tangent to the upper nappe (circle of radius 0.75 at height
/// 0.75) that crosses the lower one in two circles: a region clear of
/// the tangent circle's ball keeps the two crossing circles and no
/// tangency; with no region all three and the tangency.
#[test]
fn review_10843_a_tangent_circle_beside_crossings() {
    for at in [Placed::identity(), Placed::oblique()] {
        let (k, t) = (cone(at), torus(at, -0.5, 2.0, 2.5 / 2f64.sqrt()));
        for (order, a, b) in [("k,t", &k, &t), ("t,k", &t, &k)] {
            let none = tally(at, &read(a, b, None));
            assert_eq!(
                (none.0, none.1.len(), none.2),
                (2, 1, 1),
                "{at:?} {order} no region: {none:?}"
            );
            let below = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, -3.0)), 1.0);
            let got = tally(at, &read(a, b, Some(below)));
            assert_eq!(
                (got.0, got.1.len(), got.2),
                (2, 0, 0),
                "{at:?} {order} below: {got:?}"
            );
        }
    }
}
