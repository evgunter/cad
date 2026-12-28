//! **A notch beside a tangent ruling reads its run** (PR 9314, delta
//! review 3 of the at-rest shared run, end to end): the two poses whose
//! face boundaries the first-exit reading (`geom_brep::FaceRun::of_chart`)
//! must read along part of the locus and across a seam.
//!
//! - A rod notched along part of the ruling it touches: the unit rod about
//!   the origin, less the box over `x, y ∈ [0, 2]`, `z ∈ [0.4, 0.6]`, so
//!   over that stretch its wall's boundary lies along the ruling
//!   `x = 1, y = 0` on the `y > 0` side, against a half rod about `(2, 0)`
//!   holding `y ≥ 0`, tangent outside along that ruling. The pair shares a
//!   strip on the `y > 0` side beside the notch and none over it: the run
//!   reads from Zero to the half rod's reach, its two ends decide apart,
//!   and every op refuses typed (`TangencyUnsupported`, the run
//!   straddling). The rod with no notch builds, and the union records the
//!   half rod's edge lying in the rod's wall.
//! - A rod seamed on the ruling (its one vertex at azimuth 0), its bottom
//!   rim notched just past the seam on either side (over azimuth about
//!   `(0.1, 0.3)` or `(−0.3, −0.1)`, up to `z = 0.8`), in a plate's bore of
//!   radius `1 + δ` about `(−δ, 0)`, tangent inside along `x = 1`, at δ ten
//!   thousand bands. The ops build as the unnotched rod's do: the
//!   intersections empty, the subtractions sound at tier 3′, the unions
//!   built, their tier 3′ left to the cross-solid backstop
//!   (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
//!   This row reads what the boolean does with such a rim; it is not the
//!   guard of a notch read on its own side of the seam, which the
//!   geom-brep pins on `FaceRun::of_chart` hold (`each_step_is_placed_round_the_turn_on_its_own`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Affine3, Arc2, Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common::differential::every_op_both_orders;

fn tol() -> Tol {
    Tol::witness()
}

/// `loops` extruded from `z = z0` up by `h`.
fn extruded(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), loops)
        .validate(tol())
        .unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let placed = Affine3::translation(Vec3::new(0.0, 0.0, z0));
    let body =
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&placed, tol())).unwrap();
    topo::test_support::finished("an operand", body, tol())
}

/// An arc of radius `r` about `c` from azimuth `a`, sweeping `sweep`.
fn arc(c: (f64, f64), r: f64, a: f64, sweep: f64) -> (Point2<f64>, Segment<f64>) {
    (
        Point2::new(c.0 + r * a.cos(), c.1 + r * a.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(c.0, c.1),
            radius: r,
            sweep,
        }),
    )
}

/// `body` less the box over `x`, `y`, `z`.
fn notched(body: &AtRestBody<f64>, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let brick = topo::test_support::finished(
        "the notch",
        sweep::test_support::brick::<f64>(x, y, z, tol()),
        tol(),
    );
    match topo::subtract(body, &brick, tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the notch cuts the rod: {other:?}"),
    }
}

#[test]
fn a_rod_notched_along_part_of_the_ruling_refuses_its_straddling_run() {
    let rod = extruded(
        vec![RawLoop::new([arc((0.0, 0.0), 1.0, PI, TAU)])],
        0.0,
        1.0,
    );
    let half = extruded(
        vec![RawLoop::new([
            arc((2.0, 0.0), 1.0, 0.0, PI),
            (Point2::new(1.0, 0.0), Segment::Line),
        ])],
        0.0,
        1.0,
    );
    let notch = notched(&rod, (0.0, 2.0), (0.0, 2.0), (0.4, 0.6));
    for (op, r, _) in every_op_both_orders(&notch, &half, (0.0, 0.0, 0.0), tol()) {
        assert!(
            matches!(r, Err(BooleanError::TangencyUnsupported)),
            "the notched rod and the half rod, {op}: the run straddles and refuses: {r:?}"
        );
    }
    for (op, r, _) in every_op_both_orders(&rod, &half, (0.0, 0.0, 0.0), tol()) {
        let r = r.unwrap_or_else(|e| panic!("the rod and the half rod, {op}: builds: {e:?}"));
        if op.contains('∪') {
            let records = r.body().map(|b| b.contacts().edge_face().count());
            assert_eq!(
                records,
                Some(1),
                "the rod and the half rod, {op}: the half rod's edge lies in the rod's wall"
            );
        }
    }
}

#[test]
fn a_rod_seamed_on_the_ruling_reads_a_rim_notch_on_its_own_side() {
    let d = 1e4 * geom_core::Band::linear(tol()).unwrap().escalate();
    let rod = extruded(
        vec![RawLoop::new([arc((0.0, 0.0), 1.0, 0.0, TAU)])],
        0.0,
        1.0,
    );
    let square = RawLoop::polygon([
        Point2::new(-3.0, -3.0),
        Point2::new(3.0, -3.0),
        Point2::new(3.0, 3.0),
        Point2::new(-3.0, 3.0),
    ]);
    let plate = extruded(
        vec![square, RawLoop::new([arc((-d, 0.0), 1.0 + d, PI, TAU)])],
        0.0,
        1.0,
    );
    for (what, rod) in [
        (
            "past the seam",
            notched(&rod, (0.8, 1.2), (0.1, 0.3), (-1.0, 0.8)),
        ),
        (
            "across the seam",
            notched(&rod, (0.8, 1.2), (-0.3, -0.1), (-1.0, 0.8)),
        ),
    ] {
        for (op, r, _) in every_op_both_orders(&rod, &plate, (0.0, 0.0, 0.0), tol()) {
            match (op, r) {
                ("A ∩ B" | "B ∩ A", Ok(BooleanResult::Empty)) => {}
                ("A ∖ B" | "B ∖ A", Ok(BooleanResult::Body(b))) => assert!(
                    topo::validate_pseudomanifold(&b.body, b.contacts(), tol()).is_ok(),
                    "a rim notched {what}, {op}: sound at tier 3′"
                ),
                ("A ∪ B" | "B ∪ A", Ok(BooleanResult::Body(_))) => {}
                (op, r) => panic!("a rim notched {what}, {op}: {r:?}"),
            }
        }
    }
}
