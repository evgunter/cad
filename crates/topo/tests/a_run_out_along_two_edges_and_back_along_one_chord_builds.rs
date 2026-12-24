//! **A run that goes out along two edges of its operand's and back along
//! one chord past the vertex between them bounds nothing, and the union
//! builds.** A slab's flat top holds the line `y = 2, z = 1`. Three wedges
//! touch along it: one under the top and one on it over `x ∈ [0, 1]`, and a
//! third on it that shares the second's slanted face, from `x = 0.5` on. So
//! their union holds one edge undivided at `x = 0.5` beside others divided
//! there, and a ring run of the slab's goes out in two edges and comes back
//! along one chord.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{Pose, poses};
use geom_core::Tol;
use topo::{AtRestBody, Body, BooleanResult, union, validate_geometric, validate_pseudomanifold};

fn t() -> Tol {
    Tol::witness()
}

/// The prism over the `(y, z)` `profile`, counterclockwise, over `x`.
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

/// `a ∪ b`: its body, tiers 3 and 3′, and its volume against `want`.
fn joined(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, want: f64) -> AtRestBody<f64> {
    match union(a, b, t()) {
        Ok(BooleanResult::Body(r)) => {
            assert_eq!(validate_geometric(&r.body, t()), Ok(()), "{what}: tier 3");
            assert_eq!(
                validate_pseudomanifold(&r.body, r.contacts(), t()),
                Ok(()),
                "{what}: tier 3′"
            );
            let v = topo::test_support::pinned_volume(what, &r.body, t()).volume;
            assert!((v - want).abs() < 1e-6, "{what}: volume {v}, want {want}");
            r.body
        }
        other => panic!("{what}: builds, got {other:?}"),
    }
}

#[test]
fn three_wedges_on_a_slabs_top_one_past_the_others_start_unite_in_both_orders() {
    for (at, pose) in poses().iter().enumerate() {
        let wedge = |p: (f64, f64), q: (f64, f64), x| {
            prism(
                pose,
                &[(2.0, 1.0), (2.0 + p.0, 1.0 + p.1), (2.0 + q.0, 1.0 + q.1)],
                x,
            )
        };
        let under = wedge((-0.8, 0.0), (-0.8, -0.8), (0.0, 1.0));
        let on = wedge((0.6, 0.0), (0.6, 0.6), (0.0, 1.0));
        let third = wedge((0.7, 0.7), (0.0, 0.7), (0.5, 1.5));
        let (vu, vo, vt) = (0.32, 0.18, 0.245);
        let two = joined(&format!("pose {at}: two wedges"), &under, &on, vu + vo);
        let lumps = joined(&format!("pose {at}: the lumps"), &two, &third, vu + vo + vt);
        let slab = prism(
            pose,
            &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
            (-1.0, 3.0),
        );
        // The wedge under the top lies in the slab.
        let want = 36.0 + vo + vt;
        joined(&format!("pose {at}: slab ∪ lumps"), &slab, &lumps, want);
        joined(&format!("pose {at}: lumps ∪ slab"), &lumps, &slab, want);
    }
}
