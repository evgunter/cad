//! **Two shells of one solid that cross at some members of a box**, at the
//! at-rest gate ([`super::validate_geometric`]): a cavity of a block, two of
//! whose corners stand about the block's wall.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    FaceGeometry, brick, describe_as_intersections, identity_map, prism_ops,
};
use crate::{Body, ValidationError};
use geom_core::test_support::members::{Off, off};
use geom_core::{Decide, Interval, Point3, Tol};

/// The block `[0, 4]³` less a cavity from `x = 1` to its wall `x = 4`, where
/// the cavity's one corner stands by `out`.
fn hollow<T: Decide + AtRestPolicy>(p: T, out: Off) -> Body<T> {
    let tol = Tol::witness();
    let side = (0.0, 4.0);
    let mut body = brick::<T>(side, side, side, tol);
    let mut cavity = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(x, y, z);
        if x == 4.0 {
            Point3::new(off(p, out), at.y, at.z)
        } else {
            at
        }
    };
    let foot = [(1.0, 1.0), (4.0, 1.5), (3.0, 3.0), (1.0, 3.0)];
    prism_ops(
        &mut cavity,
        &foot,
        (1.0, 3.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut cavity, tol);
    crate::graft_disjoint_all_keyed(&mut body, &cavity.revert().unwrap()).unwrap();
    body.with_solids_merged_for_tests()
}

/// The gate's word on it.
macro_rules! gate {
    ($p:expr, $out:expr) => {
        super::validate_geometric(&hollow($p, $out), Tol::witness())
    };
}

/// **A box that holds a member the gate refuses is not certified**: the box
/// stands across the place where the `f64` gate turns from passing the cavity
/// to refusing it, its middle short of the turn and one end past it.
#[test]
fn a_box_across_the_turn_of_a_cavity_through_a_wall_is_not_certified() {
    let eps = Tol::witness().eps();
    let refused = |out: f64| match gate!(0.0, (4.0, out, 0.0)) {
        Ok(()) => false,
        Err(found) => {
            assert!(
                matches!(found[..], [ValidationError::ShellWinding { .. }]),
                "{found:?}"
            );
            true
        }
    };
    let (mut passes, mut refuses) = (5.0 * eps, 30.0 * eps);
    assert!(!refused(passes) && refused(refuses), "the premise");
    while refuses - passes > 1e-6 * eps {
        let mid = 0.5 * (passes + refuses);
        *(if refused(mid) {
            &mut refuses
        } else {
            &mut passes
        }) = mid;
    }
    // An edge's end is certified over the box, so a box is no wider than the
    // band's zero.
    for half in [0.001, 0.01, 0.04].map(|w| w * eps) {
        for way in [1.0, -1.0] {
            let middle = (4.0, passes - 0.5 * half, way);
            let member = |p: f64| gate!(p, middle);
            assert_eq!(member(0.0), Ok(()), "the middle, the witness");
            assert!(
                matches!(
                    member(way * half).unwrap_err()[..],
                    [ValidationError::ShellWinding { .. }]
                ),
                "the premise: a member of the box is refused"
            );
            let bracket = geom_core::k_stats::Bracket::open();
            let over = gate!(Interval::from_bounds(-half, half), middle);
            let open = bracket.finish().escalations.len();
            assert!(over.is_err() || open > 0, "±{half:e}: certified");
        }
    }
}
