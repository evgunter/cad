//! M2 PR 7 e2e review — interval lane: the review shapes (beyond the
//! implementer's acceptance set) at the certified interval scalar.
//! The enclosure must CONTAIN the reviewer's independently derived
//! closed form and be tight (width ≤ 1e-9 relative) — Q1: the
//! enclosure IS the certified bound, so containment failure is
//! unsoundness, not inaccuracy.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2};
use profile::RawLoop;
use sweep::ExtrudeSide;

use crate::common::interval::{p2, v2};
use geom_core::Tol;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Real};
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::Body;

fn v(x: f64, y: f64, b: f64) -> (Point2<Interval>, Interval) {
    (p2(x, y), Interval::from_f64(b))
}

fn validated(loops: Vec<ProfileLoop<Interval>>) -> ValidatedProfile<Interval> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(geom_core::Tol::witness())
        .unwrap()
}

fn axis_y() -> RevolveAxis<Interval> {
    RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    }
}

fn assert_encloses(what: &str, enclosure: Interval, analytic: f64) {
    let (lo, hi) = (enclosure.lo(), enclosure.hi());
    assert!(
        lo <= analytic && analytic <= hi,
        "{what}: enclosure [{lo}, {hi}] must contain {analytic} (UNSOUND if not)"
    );
    assert!(
        hi - lo <= 1e-9 * analytic.abs().max(1.0),
        "{what}: enclosure width {} not tight",
        hi - lo
    );
}

fn check(body: &Body<Interval>, what: &str, volume: f64, area: f64) {
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("interval mass properties must compute");
    assert_encloses(
        &format!("{what} volume"),
        props.enclosure.closed.volume,
        volume,
    );
    assert_encloses(
        &format!("{what} area"),
        props.enclosure.closed.surface_area,
        area,
    );
}

/// Frustum shell (see the f64 review suite for the derivations).
#[test]
fn frustum_interval_encloses_reviewer_forms() {
    let lp = ProfileLoop::polygon([p2(1.0, 0.0), p2(2.0, 0.0), p2(1.0, 1.0)]);
    let t = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap();
    check(
        &t.body,
        "frustum",
        4.0 * PI / 3.0,
        (5.0 + 3.0 * SQRT_2) * PI,
    );
}

#[test]
fn cup_interval_encloses_reviewer_forms() {
    let lp = ProfileLoop::polygon([
        p2(0.0, 0.0),
        p2(2.0, 0.0),
        p2(2.0, 2.0),
        p2(1.5, 2.0),
        p2(1.5, 0.5),
        p2(0.0, 0.5),
    ]);
    let t = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap();
    check(&t.body, "cup", 4.625 * PI, 20.5 * PI);
}

#[test]
fn quarter_donut_interval_encloses_reviewer_forms() {
    let lp = bulge_loop(vec![v(2.0, -0.5, 1.0), v(2.0, 0.5, 1.0)]);
    let t = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(Interval::from_f64(FRAC_PI_2)),
        Tol::witness(),
    )
    .unwrap();
    check(&t.body, "quarter donut", PI * PI / 4.0, PI * PI + PI / 2.0);
}

#[test]
fn dome_wedge_interval_encloses_reviewer_forms() {
    let b = (PI / 8.0).tan();
    let lp = bulge_loop(vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, b), v(0.0, 1.0, 0.0)]);
    let t = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(Interval::from_f64(FRAC_PI_2)),
        Tol::witness(),
    )
    .unwrap();
    check(&t.body, "dome wedge", PI / 6.0, 5.0 * PI / 4.0);
}

#[test]
fn major_arc_prism_interval_encloses_reviewer_forms() {
    let b = (3.0 * PI / 8.0).tan();
    let lp = bulge_loop(vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, b), v(0.0, -1.0, 0.0)]);
    let t = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: Interval::from_f64(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    check(&t.body, "pac-man prism", 0.75 * PI, 3.0 * PI + 2.0);
}

#[test]
fn two_hole_plate_interval_encloses_reviewer_forms() {
    let outer = ProfileLoop::polygon([p2(-3.0, -3.0), p2(3.0, -3.0), p2(3.0, 3.0), p2(-3.0, 3.0)]);
    let round = bulge_loop(vec![v(-0.5, 0.0, 1.0), v(-2.5, 0.0, 1.0)]);
    let square = ProfileLoop::polygon([p2(0.5, -1.0), p2(2.5, -1.0), p2(2.5, 1.0), p2(0.5, 1.0)]);
    let t = extrude(
        &validated(vec![outer, round, square]),
        Extrusion::Distance {
            depth: Interval::from_f64(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    check(&t.body, "two-hole plate", 32.0 - PI, 96.0);
}
