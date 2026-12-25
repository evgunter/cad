//! Rows of two faces that stand clear of each other ([`super::stand_clear`]),
//! whatever Door 1 reads of their carriers ([`super::door_one`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, PrismOps, describe_as_intersections, plant_disc_face, prism_ops,
};
use geom_core::Interval;

const EPS: f64 = 1e-9;
const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
/// [`SQUARE`] halved along a diagonal.
const HALF: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
/// Beside the cut of [`HALF`], 0.3 off it.
const BESIDE: [(f64, f64); 2] = [(0.7, 0.95), (0.75, 0.95)];

fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}

/// `outline` a metre high, and a block over `x` and `y`, its underside over
/// the plane of the other's top by `heights` at its two ends along `x`.
fn block_over<T: crate::props::AtRestPolicy>(
    outline: &[(f64, f64)],
    [x, y]: [(f64, f64); 2],
    [near, far]: [T; 2],
) -> (Body<T>, [PrismOps; 2]) {
    let tol = Tol::witness();
    let at = T::from_f64;
    let mut body = Body::<T>::new();
    let under = prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        |x, y, z| Point3::new(at(x), at(y), at(z)),
        FaceGeometry::Certified,
        tol,
    );
    let height = |u: f64| if u == x.0 { near } else { far };
    let over = prism_ops(
        &mut body,
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        (0.0, 1.0),
        |x, y, z| {
            let foot = at(1.0) + height(x);
            Point3::new(at(x), at(y), if z == 0.0 { foot } else { at(2.0) })
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    (body, [under, over])
}

/// Door 1's name for `fa` and `fb`, and how many escalations it leaves.
fn read<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (fa, fb): (FaceKey, FaceKey),
) -> (&'static str, usize) {
    let geo = snapshot(body);
    let mut balls = FaceBalls::of_a_search(body, band());
    let (one, log) = k_stats::detached(|| door_one(&mut balls, &geo, fa, fb));
    let name = match one {
        DoorOne::One { .. } => "one",
        DoorOne::Undecided(_) => "undecided",
        DoorOne::Neither => "neither",
        DoorOne::Unread => "unread",
    };
    (name, log.recorded().escalations.len())
}

/// The top of the lower solid and the underside of the block, in both orders.
fn both_orders<T: crate::props::AtRestPolicy>(
    outline: &[(f64, f64)],
    over: [(f64, f64); 2],
    heights: [T; 2],
) -> [(&'static str, usize); 2] {
    let (body, [low, high]) = block_over(outline, over, heights);
    let (top, foot) = (low.seed.face, high.bottom.face);
    [(top, foot), (foot, top)].map(|pair| read(&body, pair))
}

/// `lo` to `hi`, in ε.
fn over_box(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo * EPS, hi * EPS)
}

/// **Two faces that stand clear are neither carrier's, and leave nothing**:
/// one leaning over the other by more than the band at every point they
/// share, and one beside the other, on its plane or through it. Red where
/// what Door 1 left undecided stays on the record.
#[test]
fn two_faces_that_stand_clear_leave_nothing() {
    let leaning = [(-1.0, 2.0), (0.4, 0.6)];
    let point = |h: f64| h * EPS;
    let clear = [("neither", 0); 2];
    assert_eq!(both_orders(&SQUARE, leaning, [5.0, 22.0].map(point)), clear);
    let heights = [over_box(5.0, 5.0), over_box(21.0, 24.0)];
    assert_eq!(both_orders(&SQUARE, leaning, heights), clear);

    assert_eq!(both_orders(&HALF, BESIDE, [point(5.0); 2]), clear);
    for (lo, hi) in [(-60.0, 60.0), (-3.0, 3.0), (4.0, 6.0)] {
        let heights = [over_box(lo, hi); 2];
        assert_eq!(both_orders(&HALF, BESIDE, heights), clear, "{lo}..{hi}");
    }
}

/// **A face that touches the other's rim in the gap is left undecided**: it
/// is past the rim by nothing and over the plane by less than the band. Red
/// where a zero, or a height in the gap, reads clear.
#[test]
fn a_face_along_the_rim_in_the_gap_is_left_undecided() {
    let beside = [(1.0, 2.0), (0.25, 0.75)];
    let left = |read: [(&str, usize); 2]| {
        assert!(
            read.iter().all(|&(one, n)| one == "undecided" && n > 0),
            "{read:?}"
        );
    };
    left(both_orders(&SQUARE, beside, [5.0 * EPS; 2]));
    left(both_orders(&SQUARE, beside, [over_box(4.0, 6.0); 2]));
}

/// **A face with a curved edge is read clear by the separation reading**,
/// since its corners do not bound it: a disc beside the other face, on its
/// plane at the nominal and through it over the box. At the nominal Door 1
/// decides one carrier, and is not asked again.
#[test]
fn a_disc_beside_a_face_is_clear_over_the_box() {
    fn disc<T: crate::props::AtRestPolicy>(height: T) -> (&'static str, usize) {
        let at = T::from_f64;
        let (mut body, [low, high]) = block_over(&HALF, BESIDE, [height; 2]);
        let foot = body
            .proven_face(high.bottom.face)
            .outer()
            .half_edges()
            .next()
            .unwrap()
            .key();
        let centre = Point3::new(at(0.825), at(0.85), at(1.0) + height);
        let disc = plant_disc_face(&mut body, foot, centre, at(0.05), Tol::witness());
        read(&body, (low.seed.face, disc.face))
    }
    assert_eq!(disc(0.0), ("one", 0));
    assert_eq!(disc(over_box(-60.0, 60.0)), ("neither", 0));
}
