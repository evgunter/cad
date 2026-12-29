//! **Two pieces of one operand that overlap from one corner**, against a
//! block's corner there: both cut the block's face in the same wedge, where two
//! struts of one code tie at both ends ([`super::strut_tree`]). The operand's
//! own gate accepts it, and the Boolean refuses it, over a box and at its
//! members.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::props::AtRestPolicy;
use crate::test_support::finished;
use crate::test_support_fixtures::{FaceGeometry, brick, describe_as_intersections, prism_ops};
use geom_core::test_support::fixture;
use geom_core::test_support::members::{Off, off};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

/// A slanted block on the corner at the origin, whose section by `z = 0`
/// leaves the corner between `u` and `v`: its edges there are `low`, below the
/// plane, and `2u - low` and `2v - low`, above it.
fn piece<T: Decide + AtRestPolicy>(u: Vec3<T>, v: Vec3<T>, low: [f64; 3]) -> Body<T> {
    let tol = Tol::witness();
    let c = fixture::<T>;
    let down = Vec3::new(c(low[0]), c(low[1]), c(low[2]));
    let (one, two) = (u * c(2.0) - down, v * c(2.0) - down);
    let at = |x: f64, y: f64, z: f64| {
        Point3::new(T::zero(), T::zero(), T::zero()) + one * c(x) + two * c(y) + down * c(z)
    };
    let mut body = Body::<T>::new();
    let foot = if low[2] < 0.0 {
        [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)]
    } else {
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
    };
    prism_ops(
        &mut body,
        &foot,
        (0.0, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

fn pair<T: Decide + AtRestPolicy>(p: T, turn: Off, lows: [[f64; 3]; 2], away: bool) -> Body<T> {
    let c = fixture::<T>;
    // Both well inside the quadrant of the block's corner.
    let x = Vec3::new(c(1.0), c(0.2), c(0.0));
    let mut body = piece(x, Vec3::new(c(0.2), c(1.0), c(0.0)), lows[0]);
    let s = c(if away { -1.0 } else { 1.0 });
    let low = if away {
        [-lows[1][0], -lows[1][1], lows[1][2]]
    } else {
        lows[1]
    };
    let other = piece(x * s, Vec3::new(off(p, turn), c(1.0), c(0.0)) * s, low);
    crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
    body
}

/// What the Boolean makes of a block's corner and the pair: whether it builds.
macro_rules! builds {
    ($t:ty, $p:expr, $turn:expr, $lows:expr, $away:expr) => {{
        let tol = Tol::witness();
        let two = finished("the pair", pair::<$t>($p, $turn, $lows, $away), tol);
        let side = (0.0, 3.0);
        let block = brick::<$t>(side, side, (-3.0, 0.0), tol);
        let block = finished("the block", block, tol);
        crate::boolean::union(&block, &two, tol).is_ok()
    }};
}

/// Two pieces that only touch at the corner build, so the pose is refused for
/// the overlap.
#[test]
fn a_boolean_refuses_pieces_that_overlap_from_one_corner() {
    let eps = Tol::witness().eps();
    let lows = [[0.6, 0.6, -1.0], [0.2, 0.2, -1.0]];
    // The second piece's one edge along the first's, in the band beside it, and
    // well inside.
    for at in [0.0, 5.0 * eps, 0.1] {
        let half = 0.04 * eps;
        let turn = (0.2, at, 1.0);
        let over = Interval::from_bounds(-half, half);
        assert!(!builds!(Interval, over, turn, lows, false), "at {at:e}");
        for p in [-half, half] {
            assert!(!builds!(f64, p, turn, lows, false), "at {at:e}, {p:e}");
        }
    }
    let still = (0.2, 0.0, 0.0);
    assert!(builds!(f64, 0.0, still, lows, true), "touching alone");
}
