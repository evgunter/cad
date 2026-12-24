//! **A scheduled ray set aside leaves nothing on the record**
//! (ERROR-DESIGN E6): a point's side of a solid is one question, its
//! scheduled rays the attempts, so the record holds the side once and
//! no step of any ray, whichever ray answers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Sign, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{AtRestPolicy, Body, SolidContainment};

/// A heat sink's fin, `0.1875 × 0.75 × 0.8125`, one corner of its foot's
/// side wall moved `off` along `y`, which tilts that wall by
/// `off / 0.1875`.
fn fin<T: geom_core::Decide + AtRestPolicy>(off: T, tol: Tol) -> Body<T> {
    let mut body = Body::<T>::new();
    let corners = [
        (0.25, 0.125),
        (0.4375, 0.125),
        (0.4375, 0.875),
        (0.25, 0.875),
    ];
    let map = |x: f64, y: f64, z: f64| {
        let at = |v: f64| T::from_f64(v);
        let y = if (x, y) == corners[1] {
            at(y) + off
        } else {
            at(y)
        };
        Point3::new(at(x), y, at(z))
    };
    prism_ops(
        &mut body,
        &corners,
        (0.1875, 1.0),
        map,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// What placing `q` against the fin answers and records.
fn placed<T: geom_core::Decide + AtRestPolicy>(
    off: T,
    q: [f64; 3],
) -> (SolidContainment, Recorded) {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let body = fin(off, tol);
    let q = Point3::new(T::from_f64(q[0]), T::from_f64(q[1]), T::from_f64(q[2]));
    let scope = Bracket::open();
    let side = topo::point_in_solid(&body, q, band, tol).expect("the point is placed");
    (side, scope.finish())
}

/// **The box's record is its witness's, and so is every member's.** From
/// `(3, 1, 0.25)` the first scheduled ray runs along the tilting wall:
/// over `± ε/16` the wall's rise over the selection's reach is undecided
/// at `Interval`, and from `ε/14` it is in band at the `f64` members at
/// the box's own ends, so each of them answers on a later ray than the
/// nominal does. All read `Out`.
///
/// Red with the walk a ladder: the box holds 51 steps against the
/// witness's 49.
#[test]
fn a_wall_tilting_across_a_rays_band_leaves_one_record() {
    let eps = Tol::witness().eps();
    for q in [[0.3, 0.5, 0.5], [3.0, 1.0, 0.25], [0.0, 0.0, 0.0]] {
        let witness = placed(0.0_f64, q);
        assert!(
            witness
                .1
                .verdicts
                .iter()
                .any(|v| v.predicate == topo::SolidPointRead::Read.erased()),
            "{q:?}: a ray read the side"
        );
        for part in [16.0, 12.0] {
            let half = eps / part;
            for (lane, read) in [
                ("box", placed(Interval::from_bounds(-half, half), q)),
                ("low", placed(-half, q)),
                ("high", placed(half, q)),
            ] {
                assert_eq!(witness, read, "{q:?}, {lane} at eps/{part}");
            }
        }
    }
}

/// **A side that turns is on the record**: the point `(0.35, 0.2, 0.5)`
/// is inside the fin and outside one whose wall is tilted past it, and the
/// two records part at the side's own row as well as at the planes'.
#[test]
fn a_side_that_turns_turns_its_row() {
    let q = [0.35, 0.2, 0.5];
    let side = |log: &Recorded| {
        log.verdicts
            .iter()
            .filter(|v| v.predicate == topo::SolidPointRead::Read.erased())
            .map(|v| v.sign)
            .collect::<Vec<_>>()
    };
    let (inside, here) = placed(0.0_f64, q);
    let (outside, there) = placed(0.5_f64, q);
    assert_eq!(
        (inside, side(&here)),
        (SolidContainment::In, vec![Sign::Negative])
    );
    assert_eq!(
        (outside, side(&there)),
        (SolidContainment::Out, vec![Sign::Positive])
    );
}
