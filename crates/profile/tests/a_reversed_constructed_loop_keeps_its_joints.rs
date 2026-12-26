//! **A reversed constructed loop keeps its constructed joints at the
//! same junctions** ([`profile::ConstructedLoop::reversed`]): the
//! vertices its constructors made tangent are the same points after
//! the reversal, the reversed loop validates by construction, and
//! reversing twice gives the joints back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

use geom_core::{Point2, Tol};
use profile::{ConstructedLoop, ConstructedProfile, Open, SketchPlane, Start};

/// A counter-clockwise loop with one fillet, so two constructed joints
/// at vertices that a wrong reindexing does not map onto each other.
fn filleted() -> ConstructedLoop<f64> {
    let t = Tol::witness();
    let sqrt3 = 3.0f64.sqrt();
    Open.at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, t)
        .expect("the incoming ray")
        .fillet(0.25, t)
        .expect("the radius")
        .toward(1.0, sqrt3, t)
        .expect("the arrival side")
        .to(Point2::new(3.0, sqrt3), t)
        .expect("the fillet fits")
        .line_to(Point2::new(0.0, 2.5), t)
        .expect("the far side")
        .line_to(Start, t)
        .expect("the seam closes")
        .loop_
}

/// The points a list of joints names, as bits, sorted.
fn junctions(vertices: &[Point2<f64>], joints: &[usize]) -> Vec<[u64; 2]> {
    let mut at: Vec<[u64; 2]> = joints
        .iter()
        .map(|&j| [vertices[j].x.to_bits(), vertices[j].y.to_bits()])
        .collect();
    at.sort_unstable();
    at
}

#[test]
fn a_reversed_constructed_loop_keeps_its_joints_at_the_same_junctions() {
    let c = filleted();
    let r = c.reversed();
    assert_eq!(
        c.constructed_joints().len(),
        2,
        "the fixture: the fillet's two tangent joints"
    );
    assert_eq!(
        junctions(r.vertices(), r.constructed_joints()),
        junctions(c.vertices(), c.constructed_joints()),
        "the reversed loop's constructed joints are the same points"
    );
    assert_eq!(
        r.reversed().constructed_joints(),
        c.constructed_joints(),
        "reversing twice gives the joints back"
    );
    let validate = |lp: ConstructedLoop<f64>| {
        ConstructedProfile::new(SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .expect("the loop validates by construction")
    };
    let (forward, back) = (validate(c), validate(r));
    let tangent = |p: &profile::ValidatedProfile<f64>| {
        let lp = p.regions()[0].outer();
        junctions(lp.vertices(), lp.tangent_joints())
    };
    assert_eq!(
        tangent(&back),
        tangent(&forward),
        "validation decides the same tangent junctions either way round"
    );
}
