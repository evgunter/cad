//! **Two lofts of square sections, one standing on the other.** Each side
//! wall is a spline surface, and the rim that two walls share is straight:
//! a side row of both, and so their edge, as a round rim is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, RigidMotion, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{finished, stacked_at};
use topo::test_support::pinned_volume;
use topo::{AtRestBody, BooleanError, BooleanResult};

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through centred squares of these half-widths at `zs`,
/// quadratic along `z`.
fn loft(halves: [f64; 3], zs: [f64; 3]) -> AtRestBody<f64> {
    let sections = halves.map(|h| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let at = |(x, y): (f64, f64)| (Point2::new(h * x, h * y), 0.0);
        vec![bulge_loop(corners.map(at).to_vec())]
    });
    let lofted = sweep::loft_body::<f64>(&sections, &stacked_at(&zs), 2, tol()).expect("it lofts");
    finished("the loft", lofted.body.into_body(), tol())
}

/// The volume of the loft of half-widths `1, 1 + d, 1` over a unit of
/// height: its middle section halves the loft's parameter, so its half-width
/// at height `s` is `1 + 4d·s(1 − s)`, and `4∫(1 + 4d·s(1 − s))² ds` is this.
fn barrel_volume(d: f64) -> f64 {
    4.0 * (1.0 + 4.0 * d / 3.0 + 8.0 * d * d / 15.0)
}

/// `got` is a closed body of `faces` faces and volume `want`.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, faces: usize, want: f64) {
    let body = match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    assert_eq!(body.faces().count(), faces, "{what}: faces");
    let v = pinned_volume(what, &body, tol());
    assert!(
        (v.volume - want).abs() <= v.volume_pad + 1e-12,
        "{what}: {} against {want} within {:e}",
        v.volume,
        v.volume_pad
    );
    let mesh = mesh::tessellate(&body, 5e-3, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: mesh {e:?}"));
}

/// Every op of `low` and `high`, bodies of these volumes that meet in one
/// square alone, in both orders: the union is their eight walls and two
/// caps, a difference is what it is taken from, and nothing is common.
fn stacked(what: &str, (low, l): (&AtRestBody<f64>, f64), (high, h): (&AtRestBody<f64>, f64)) {
    for (order, a, b, va) in [("low, high", low, high, l), ("high, low", high, low, h)] {
        let what = |op| format!("{what}, {op} of {order}");
        let run = |op: Op| op(a, b, tol());
        holds(&what("union"), run(topo::union), 10, l + h);
        holds(&what("difference"), run(topo::subtract), 6, va);
        let common = run(topo::intersect);
        assert!(
            matches!(common, Ok(BooleanResult::Empty)),
            "{}: {common:?}",
            what("intersection")
        );
    }
}

/// The two walls at each side of the rim meet at a crease.
#[test]
fn two_square_lofts_stacked_at_a_crease_unite() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.2, 1.0], [1.0, 1.5, 2.0]);
    stacked(
        "a crease",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The upper loft is turned over, so its walls' charts run along the rim
/// against the lower ones'.
#[test]
fn a_square_loft_turned_over_unites_with_the_one_below() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let up = loft([1.0, 1.2, 1.0], [-2.0, -1.5, -1.0]).into_body();
    let over = topo::transform_rigid(&up, &RigidMotion::half_turn_x()).unwrap();
    let high = finished("the loft turned over", over, tol());
    stacked(
        "turned over",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The walls run on from one another within 1.5° of smoothly. Their middle
/// sections do not halve the lofts' parameters, so the union is held to the
/// two volumes as measured.
#[test]
fn two_square_lofts_stacked_almost_smoothly_unite() {
    let low = loft([0.7, 0.9, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.0, 0.9], [1.0, 1.5, 2.0]);
    let volume = |what, b| pinned_volume(what, b, tol()).volume;
    let (l, h) = (volume("low", &low), volume("high", &high));
    stacked("almost smooth", (&low, l), (&high, h));
}

/// The walls run on into one another smoothly but for `d` of the upper
/// loft's middle half-width, from nothing through a rounding to a hundredth
/// of ε. The corner edges of the two then meet at the rim's vertices at an
/// angle no reading tells from none, and each op reads them there alike: a
/// difference is what it is taken from, and nothing is common. The union
/// reads the same meetings, and is not refused at one.
#[test]
fn square_lofts_a_rounding_off_smooth_meet_at_the_rim_alone() {
    let low = loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]);
    let hair = 1e-2 * tol().eps();
    for d in [0.0, 1e-16, -1e-16, 1e-15, -1e-15, hair, -hair] {
        let high = loft([1.0, 0.8 + d, 1.0], [1.0, 1.5, 2.0]);
        let (l, h) = (barrel_volume(0.2), barrel_volume(d - 0.2));
        for (order, a, b, va) in [("low, high", &low, &high, l), ("high, low", &high, &low, h)] {
            let what = |op| format!("{op} of {order} at {d:e}");
            holds(&what("difference"), topo::subtract(a, b, tol()), 6, va);
            let common = topo::intersect(a, b, tol());
            assert!(
                matches!(common, Ok(BooleanResult::Empty)),
                "{}: {common:?}",
                what("intersection")
            );
            let union = topo::union(a, b, tol());
            assert!(
                !matches!(union, Err(BooleanError::CurvedPierceEscalated { .. })),
                "{}: {union:?}",
                what("union")
            );
        }
    }
}

/// The upper loft's section at the rim is wider by 100 ε, so no wall's row
/// is within ε of the other's: every op refuses, in both orders.
#[test]
fn square_lofts_whose_rims_are_apart_refuse() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0 + 100.0 * tol().eps(), 1.2, 1.0], [1.0, 1.5, 2.0]);
    for (order, a, b) in [("low, high", &low, &high), ("high, low", &high, &low)] {
        let got = topo::union(a, b, tol());
        assert!(got.is_err(), "union of {order}: {got:?}");
    }
}
