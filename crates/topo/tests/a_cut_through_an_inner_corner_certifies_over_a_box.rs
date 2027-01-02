//! **A vertex whose section leaves along two opposite rays certifies over a
//! box.** An L is split by the plane that passes the edge at its inner corner
//! and goes on into the solid on both sides: on the floor and the lid the
//! plane's trace runs straight on through the corner. And three wedges that
//! touch on a line in a slab's top are united and met with the slab. And two bricks that touch
//! along a line are united with a wedge that has the line flat in its side.
//!
//! Each takes the record of its members whole and leaves nothing open. Red with
//! the zero sine of two germs on one line left on the record as a refusal
//! (`GermOrderRead::Side`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Recorded, detached};
use geom_core::{Decide, Interval, Point3, Sym, Tol, Vec3};
use topo::test_support as fx;
use topo::{AtRestPolicy, Body, BooleanResult};

type Boxed = Sym<Interval>;

/// The prism over `corners` between two heights.
fn prism<T: Decide + AtRestPolicy>(corners: &[(f64, f64)], [low, high]: [T; 2]) -> T::Finished {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let mut body = Body::<T>::new();
    let map = |x, y, z| Point3::new(k(x), k(y), if z == 0.0 { low } else { high });
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, corners, (0.0, 1.0), map, faces, tol);
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("a prism", body, tol)
}

/// What the split of an L through its inner edge records, the plane leaning
/// `lean` off the wall there.
fn inner_corner<T: Decide + AtRestPolicy>(lean: T) -> Recorded {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let corners = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (0.0, 1.0),
    ];
    let body = prism(&corners, [k(0.0), k(2.0)]);
    let normal = Vec3::new(-lean, k(1.0), k(0.0));
    let plane = fx::split_plane(Point3::new(k(2.0), k(1.0), k(0.0)), normal, tol);
    let (built, run) = detached(|| topo::split(&body, &plane, tol).map(|_| ()));
    built.unwrap_or_else(|e| panic!("the split: {e:?}"));
    run.recorded().clone()
}

/// What three wedges on the line `(2, 1)` record, united and met with the slab
/// whose top the line is in, the last wedge `longer` than its half metre past
/// the others.
fn three_wedges<T: Decide + geom_core::Bounds + AtRestPolicy>(longer: T) -> Recorded {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        [k(0.0), k(6.0)],
    );
    let short = [k(0.0), k(1.0)];
    let wedges = [
        prism(&[(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)], short),
        prism(&[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], short),
        prism(
            &[(2.0, 1.0), (2.75, 0.5), (2.75, 1.25)],
            [k(0.5), k(1.5) + longer],
        ),
    ];
    let whole = |made: Result<BooleanResult<T>, _>| match made {
        Ok(BooleanResult::Body(built)) => built.body,
        other => panic!("a body, got {:?}", other.map(|_| "none")),
    };
    let [a, b, c] = &wedges;
    let (_, run) = detached(|| {
        let lump = whole(topo::union(&whole(topo::union(a, b, tol)), c, tol));
        whole(topo::intersect(&lump, &slab, tol))
    });
    run.recorded().clone()
}

/// What two bricks that touch along the `z` axis record, united and cut by a wedge
/// with that line flat in its side along (¼, 1), which it is sheared back along; the
/// bricks `taller` than their metre.
fn pinch_line_in_a_side<T: Decide + geom_core::Bounds + AtRestPolicy>(taller: T) -> Recorded {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let tall = [k(0.5), k(1.5) + taller];
    let bricks = [(0.0, 1.0), (-1.0, 0.0)]
        .map(|(low, high)| prism(&[(low, low), (high, low), (high, high), (low, high)], tall));
    let (side, far) = ((0.25, 1.0), (-1.0, -0.25));
    let mut wedge = Body::<T>::new();
    let back = |x: f64, y: f64, z: f64| {
        let along = 0.5 * (z - 0.5);
        Point3::new(k(x - side.0 * along), k(y - side.1 * along), k(z))
    };
    let faces = fx::FaceGeometry::Certified;
    let corners = [(0.0, 0.0), side, far];
    fx::prism_ops(&mut wedge, &corners, (0.5, 1.0), back, faces, tol);
    fx::describe_as_intersections(&mut wedge, tol);
    let wedge = fx::finished("the wedge", wedge, tol);
    let [a, b] = &bricks;
    let (_, run) = detached(|| {
        let pair = match topo::union(a, b, tol) {
            Ok(BooleanResult::Body(built)) => built.body,
            other => panic!("the pair, got {:?}", other.map(|_| "none")),
        };
        topo::union(&pair, &wedge, tol).unwrap_or_else(|e| panic!("the union: {e:?}"));
    });
    run.recorded().clone()
}

/// `drive` over `at ± half`, against three members.
fn certifies(
    drive: impl Fn(Boxed) -> Recorded,
    member: impl Fn(f64) -> Recorded,
    (at, half): (f64, f64),
) {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (rules, retry) = (
        geom_core::SymRules::shipped(),
        geom_core::SymRetry::kept_atom(),
    );
    let (lo, hi) = (at - half, at + half);
    let (over, _) = geom_core::sym::with_session_retry(budget, rules, retry, || {
        let over = Interval::from_bounds(lo, hi);
        drive(Boxed::param_over(
            geom_core::ParamSymbol::new(1),
            over,
            lo,
            hi,
        ))
    });
    assert_eq!(over.escalations, vec![], "the box leaves nothing open");
    for x in [lo, at, hi] {
        let one = member(x);
        assert_eq!(one.escalations, vec![], "the member at {x}");
        let parts = one.verdicts.iter().zip(&over.verdicts);
        let parts = parts.enumerate().find(|(_, (a, b))| a != b);
        assert!(
            one.verdicts == over.verdicts && one.marks == over.marks,
            "the member at {x} parts at {parts:?} of {} and {}",
            one.verdicts.len(),
            over.verdicts.len()
        );
    }
}

#[test]
fn a_cut_through_an_inner_corner_certifies_over_a_box() {
    certifies(inner_corner, inner_corner, (0.15, 1e-3));
}

#[test]
fn three_wedges_on_a_line_in_a_slabs_top_certify_over_a_box() {
    certifies(three_wedges, three_wedges, (0.0, 1e-3));
}

/// Red with the refusal of two directions that run the same way
/// (`GermOrderRead::Order`) left on the record where a tie orders them.
#[test]
fn a_line_flat_in_a_side_certifies_over_a_box() {
    // At the least band a wider box leaves a corner's wedge open (`LinkRead::Wedge`).
    let half = (1e3 * Tol::witness().eps()).min(1e-6);
    certifies(pinch_line_in_a_side, pinch_line_in_a_side, (0.0, half));
}
