//! **A ring run that passes a slit of its own operand takes the tie's
//! order.** The slab `[−1, 3] × [−1, 5] × [−0.5, 1]` less a prism whose
//! edge lies on its top holds that edge, `x ∈ [0.5, 1.5]` at `y = 2`, as a
//! zero-area ring of the top: two coincident edges. Two lumps touching
//! along the same line over `x ∈ [0, 0.5]` pierce the top at the ring's
//! end, two cones along one ray. The run a join closes there goes out
//! along the ring's one edge and back along the other, besides the edge
//! its chord goes back along. The slit's two edges are the operand's, and
//! no join minted them. Where the lumps reach past the ring's end and stop
//! inside it, each of the ring's two edges is divided there, and the two
//! vertices sit at one place on two point keys.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{Pose, poses};
use geom_core::Tol;
use topo::{
    AtRestBody, Body, BooleanResult, intersect, subtract, union, validate_geometric,
    validate_pseudomanifold,
};

fn t() -> Tol {
    Tol::witness()
}

/// The prism over the `(y, z)` triangle with one corner on the line
/// `y = 2, z = 1` and the other two at `p` and `q` from it, over `x`.
fn wedge(pose: &Pose, p: (f64, f64), q: (f64, f64), x: (f64, f64)) -> AtRestBody<f64> {
    let at = |d: (f64, f64)| (2.0 + d.0, 1.0 + d.1);
    prism(pose, &[at((0.0, 0.0)), at(p), at(q)], x)
}

fn prism(pose: &Pose, profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let mut b = Body::<f64>::new();
    prism_ops(
        &mut b,
        profile,
        x,
        |y, z, x| pose.at([x, y, z]),
        FaceGeometry::Certified,
        t(),
    );
    describe_as_intersections(&mut b, t());
    finished("a prism", b, t())
}

/// One slit slab against two lumps touching along its line, and what the
/// closed form says of them.
struct Scene {
    label: &'static str,
    /// The void's two corners, and its span.
    void: [(f64, f64); 2],
    slit: (f64, f64),
    /// Each lump's two corners.
    lumps: [[(f64, f64); 2]; 2],
    span: (f64, f64),
    /// `|slab|`, `|lumps|` and `|slab ∩ lumps|`.
    volumes: (f64, f64, f64),
}

const SCENES: [Scene; 2] = [
    Scene {
        label: "up to the slit's end",
        void: [(0.0, -0.5), (0.5, -0.5)],
        slit: (0.5, 1.5),
        lumps: [[(0.0, 0.8), (-0.8, -0.8)], [(0.0, -0.6), (0.6, 0.0)]],
        span: (0.0, 0.5),
        volumes: (36.0 - 0.125, 0.16 + 0.09, 0.08 + 0.09),
    },
    Scene {
        label: "past the slit's end, stopping inside it",
        void: [(-0.5, -0.5), (0.5, -0.5)],
        slit: (0.0, 1.0),
        lumps: [[(0.8, -0.8), (0.0, 0.8)], [(-0.6, 0.6), (-0.6, -0.6)]],
        span: (0.5, 1.5),
        volumes: (36.0 - 0.25, 0.32 + 0.36, 0.16 + 0.18),
    },
];

/// Every op of the slit slab and the two lumps builds, in both orders, at
/// the closed form's volume, tier 3 and 3′.
fn builds_in_every_op(s: &Scene) {
    for pose in [&poses()[0], &poses()[2]] {
        let body = |what: &str, r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
            Ok(BooleanResult::Body(b)) => b,
            other => panic!("{}, {}: {what}: builds, got {other:?}", s.label, pose.label),
        };
        let block = prism(
            pose,
            &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
            (-1.0, 3.0),
        );
        let void = wedge(pose, s.void[0], s.void[1], s.slit);
        let slab = body("the slab", subtract(&block, &void, t())).body;
        let [first, second] = s.lumps.map(|[p, q]| wedge(pose, p, q, s.span));
        let lumps = body("the lumps", union(&first, &second, t())).body;
        let (vs, vl, vi) = s.volumes;
        for (op, r, want) in [
            ("slab ∪ lumps", union(&slab, &lumps, t()), vs + vl - vi),
            ("lumps ∪ slab", union(&lumps, &slab, t()), vs + vl - vi),
            ("slab ∖ lumps", subtract(&slab, &lumps, t()), vs - vi),
            ("lumps ∖ slab", subtract(&lumps, &slab, t()), vl - vi),
            ("slab ∩ lumps", intersect(&slab, &lumps, t()), vi),
            ("lumps ∩ slab", intersect(&lumps, &slab, t()), vi),
        ] {
            let what = format!("{}, {}: {op}", s.label, pose.label);
            let r = body(op, r);
            assert_eq!(validate_geometric(&r.body, t()), Ok(()), "{what}: tier 3");
            assert_eq!(
                validate_pseudomanifold(&r.body, r.contacts(), t()),
                Ok(()),
                "{what}: tier 3′"
            );
            let v = topo::test_support::pinned_volume("the result", &r.body, t()).volume;
            assert!((v - want).abs() < 1e-9, "{what}: volume {v}, want {want}");
        }
    }
}

/// The run goes out along one of the slit's edges and back along the other.
#[test]
fn two_lumps_touching_up_to_a_slits_end_build_in_every_op() {
    builds_in_every_op(&SCENES[0]);
}

/// The slit's two edges are divided at one place on two point keys.
#[test]
fn two_lumps_touching_from_inside_a_slit_past_its_end_build_in_every_op() {
    builds_in_every_op(&SCENES[1]);
}
