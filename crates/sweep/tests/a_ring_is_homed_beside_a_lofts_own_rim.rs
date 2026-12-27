//! **A ring on a loft's wall is homed beside the loft's own rim**: a round
//! rod that goes in through one cap of a loft and out through the other, and
//! breaks through its side, whose chords wall off a piece of the wall that
//! runs along a cap's rim. The rim is a circle described on the cap's plane, and the
//! wall reads it by its own chart row.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

/// A circle of two arcs about `(x, y)`.
fn round(r: f64, (x, y): (f64, f64)) -> profile::ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(x + r, y), 1.0),
        (Point2::new(x - r, y), 1.0),
    ])
}

fn plane(origin: Point3<f64>, u: Vec3<f64>) -> SketchPlane<f64> {
    sketch_from_axes(origin, u, Vec3::new(0.0, 1.0, 0.0), Tol::witness())
}

/// The loft between two circles that are not over each other, and the
/// leaning rod.
fn loft_and_rod() -> [AtRestBody<f64>; 2] {
    let tol = Tol::witness();
    let level = |z| plane(Point3::new(0.0, 0.0, z), Vec3::new(1.0, 0.0, 0.0));
    let loft = sweep::loft_body::<f64>(
        &[
            vec![round(0.015, (0.003, 0.0035))],
            vec![round(0.0115, (0.0, 0.0))],
        ],
        &[level(0.0), level(0.045)],
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap();
    let (x, z) = (Vec3::new(0.96, 0.0, -0.28), Vec3::new(0.28, 0.0, 0.96));
    let from = Point3::new(-0.0045, 0.0105, 0.0225) - z * 0.1;
    let rod = extruded(plane(from, x), vec![round(0.00375, (0.0, 0.0))], 0.2, tol);
    [at_rest(&loft.body, tol), at_rest(&rod, tol)]
}

/// The body's volume with its pad.
fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (read.volume, read.volume_pad)
}

/// **Every operation of the loft and the rod builds in every order the join
/// takes its segments in**: each order started elsewhere and each run back
/// builds as many faces, edges and vertices, valid at tier 3, and in the first of
/// them the volumes add up: each operand is its difference and the common part,
/// and the union the two less the common part once. An order says which piece of the wall is walled off while
/// a ring waits, and so whether the piece holds the rim.
///
/// Red against: a reader that takes of a spline wall's edges only its
/// sections, where some orders refused `RingIslandUnread` in each operation.
#[test]
fn a_rod_through_a_lofts_caps_and_side_homes_its_rings_in_every_order() {
    let tol = Tol::witness();
    let [loft, rod] = loft_and_rod();
    let sites = topo::test_support::boolean_segment_sites(BooleanOp::Subtract, &loft, &rod, tol)
        .unwrap()
        .unwrap();
    let count = sites.1.len();
    let forward = (0..count).map(|from| (0..count).map(|i| (i + from) % count).collect());
    let back = (0..count).map(|from| (0..count).rev().map(|i| (i + from) % count).collect());
    let turns: Vec<Vec<usize>> = forward.chain(back).collect();
    let mut cells = None;
    for order in turns {
        topo::join_segments_in_order(Some(order.clone()));
        let made = |what: &str, r: Result<BooleanResult<f64>, BooleanError>| {
            let body = r
                .unwrap_or_else(|e| panic!("{what}, {order:?}: {e:?}"))
                .body()
                .unwrap()
                .body
                .clone();
            assert_eq!(
                topo::validate_geometric(&body, tol),
                Ok(()),
                "{what}, {order:?}: tier 3"
            );
            body
        };
        let less = made("loft less rod", topo::subtract(&loft, &rod, tol));
        let rest = made("rod less loft", topo::subtract(&rod, &loft, tol));
        let common = made("their common part", topo::intersect(&loft, &rod, tol));
        let whole = made("their union", topo::union(&loft, &rod, tol));
        let now = [&less, &rest, &common, &whole].map(|body| {
            [
                body.faces().count(),
                body.edges().count(),
                body.vertices().count(),
            ]
        });
        if cells.is_none() {
            let [less, rest, common, whole] = [&less, &rest, &common, &whole].map(volume);
            let (vl, vr) = (volume(&loft), volume(&rod));
            let sum = |parts: &[(f64, f64)], want: &[(f64, f64)], what: &str| {
                let of =
                    |v: &[(f64, f64)]| v.iter().fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
                let (is, want) = (of(parts), of(want));
                assert!(
                    (is.0 - want.0).abs() <= is.1 + want.1,
                    "{what}: {is:?} against {want:?}"
                );
            };
            sum(&[less, common], &[vl], "the loft");
            sum(&[rest, common], &[vr], "the rod");
            sum(&[whole, common], &[vl, vr], "the union");
            assert!(common.0 > 0.05 * PI * 0.00375_f64.powi(2) * 0.045);
        }
        assert_eq!(*cells.get_or_insert(now), now, "{order:?}: the cells");
    }
    topo::join_segments_in_order(None);
}
