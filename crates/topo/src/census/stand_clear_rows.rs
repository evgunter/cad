//! Rows of two faces that stand clear of each other ([`super::stand_clear`]),
//! whatever Door 1 reads of their carriers ([`super::door_one`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, PrismOps, arc_cap, describe_as_intersections, identity_map, plant_disc_face,
    prism_ops,
};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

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

/// `read` of a height from `lo` to `hi`, in ε, that is one length at every
/// place it is used.
fn over_box<R>((lo, hi): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (lo * EPS, hi * EPS);
    let slid = || Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
    geom_core::sym::with_session(budget, || read(slid())).0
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
    let read = over_box((21.0, 24.0), |far| {
        both_orders(&SQUARE, leaning, [Sym::from_f64(point(5.0)), far])
    });
    assert_eq!(read, clear);

    assert_eq!(both_orders(&HALF, BESIDE, [point(5.0); 2]), clear);
    for (lo, hi) in [(-60.0, 60.0), (-3.0, 3.0), (4.0, 6.0)] {
        let read = over_box((lo, hi), |h| both_orders(&HALF, BESIDE, [h; 2]));
        assert_eq!(read, clear, "{lo}..{hi}");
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
    left(over_box((4.0, 6.0), |h| {
        both_orders(&SQUARE, beside, [h; 2])
    }));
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
        let foot = high.bottom.he_minus;
        let centre = Point3::new(at(0.825), at(0.85), at(1.0) + height);
        let disc = plant_disc_face(&mut body, foot, centre, at(0.05), Tol::witness());
        read(&body, (low.seed.face, disc.face))
    }
    assert_eq!(disc(0.0), ("one", 0));
    assert_eq!(over_box((-60.0, 60.0), disc), ("neither", 0));
}

/// **The corners of a face with a curved edge do not bound it**: a leaning
/// cap over the other face, its two corners past the band and the arc between
/// them down in the gap. Red where the corners alone say that it is clear.
#[test]
fn a_cap_whose_arc_dips_into_the_gap_is_left_undecided() {
    let (radius, tol) = (0.4, Tol::witness());
    // In ε: the corners, half the radius up the lean, stand 11 over the
    // plane, and the far side of the arc 7.7. The lean is slight enough
    // that whether the planes are parallel is undecided.
    let (middle, lean) = (9.9, 2.2);
    let slope = lean * EPS / radius;
    let along = Vec3::new(1.0, 0.0, slope).normalize();
    let circle = geom::Curve3::circle(
        Point3::new(0.5, 0.5, 1.0 + middle * EPS),
        along.cross(Vec3::unit_y()),
        geom_core::Size::fixture(radius),
        along,
    );
    let sixth = core::f64::consts::FRAC_PI_3;
    let (mut body, cap) = arc_cap(circle, (sixth, 5.0 * sixth), Vec3::unit_y() * 0.0, tol);
    let faces = FaceGeometry::Certified;
    let low = prism_ops(&mut body, &SQUARE, (0.0, 1.0), identity_map, faces, tol);
    for pair in [(low.seed.face, cap), (cap, low.seed.face)] {
        let (one, left) = read(&body, pair);
        assert!(one == "undecided" && left > 0, "{one}, {left}");
    }
}
