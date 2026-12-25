//! The curved pierce RING lane at the CERTIFIED scalar — the two-arm pattern for the lane's new decide sites.
//!
//! Three predicates are new or newly reached here and all three are
//! metered as LENGTHS (the root-span gaps, the chart certificate, and
//! the discriminant's half-chord depth), so the lane's honesty depends
//! on the enclosures being tight rather than lucky: `topo::FaceNormalRead::OnChart` (the
//! point-on-chart certificate behind the per-point outward normal),
//! the span's reading of a wall root against its ends
//! (`geom_brep::curve_pair::Span::place_param`, once
//! `bool_wall_root_in_span`), and
//! `geom_brep::EdgeFacePose::Disc` reached from an EDGE rather than a ray for
//! the first time.
//!
//! Both arms are pinned: the pierce arm must build as it does at `f64`
//! (the lane BUILDS at the certified scalar rather than escalating out
//! of it), and both arms must answer with a volume — asserted with an
//! explicit WIDTH bound, because an
//! enclosure that contains the truth and spans a metre would pass a
//! containment check while saying nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::interval::{iv, p2, p3};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{Extrusion, extrude};
use topo::{AtRestBody, BooleanError};

/// The `f64` suite's pipe at the certified scalar: radius 1 about `z`,
/// `z ∈ [−2, 2]`, built through the same public doors so the two
/// lanes differ in the SCALAR and in nothing else. Every coordinate is
/// dyadic, so the operands' enclosures are points and the margins below
/// are the lane's own width rather than the fixture's.
fn pipe() -> AtRestBody<Interval> {
    let tol = Tol::witness();
    let lp = profile::circle(p2(0.0, 0.0), iv(1.0), tol).unwrap();
    let plane = SketchPlane::xy_at(p3(0.0, 0.0, -2.0));
    let vp = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let pipe = extrude(
        &vp,
        Extrusion::Distance {
            depth: iv(4.0),
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    finished("the pipe", pipe, tol)
}

/// **The build arm.** The bar's crossings are found at the certified
/// scalar too, the pierce rings join, and the union builds as the `f64`
/// lane's does: its volume enclosure holds the closed form — the pipe
/// and the bar less the bar's height times the strip `|y| ≤ ¼` of the
/// unit disc — and is narrow enough to be a claim. An escalation here
/// would mean the enclosures, not the geometry, decided the lane.
///
/// Every coordinate here is dyadic — `±1.125` and `±0.25` exactly — so the enclosures stay
/// points and this row measures the LANE rather than the fixture.
#[test]
fn the_ring_lane_builds_at_the_certified_scalar() {
    let tol = Tol::witness();
    let out = topo::union(
        &pipe(),
        &finished(
            "the bar",
            brick::<geom_core::Interval>((-1.125, 1.125), (-0.25, 0.25), (-0.25, 0.25), tol),
            tol,
        ),
        tol,
    )
    .unwrap_or_else(|e: BooleanError| panic!("the ring lane refused: {e:?}"));
    let body = &out.body().expect("a body").body;
    let v = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the measured body")
        .met()
        .expect("the measured body")
        .closed
        .volume;
    let strip = |y: f64| y * (1.0 - y * y).sqrt() + y.asin();
    let truth = PI * 4.0 + 2.25 * 0.5 * 0.5 - 0.5 * (strip(0.25) - strip(-0.25));
    assert!(
        v.lo() <= truth && truth <= v.hi(),
        "the enclosure must contain the truth: {v:?} vs {truth}"
    );
    assert!(
        v.hi() - v.lo() < 1e-6,
        "the enclosure must be a claim, not a shrug: width {}",
        v.hi() - v.lo()
    );
}

/// **The clearance arm, with a width bound.** A bar definitely clear of
/// the wall still answers, and the enclosure of the answer has to be
/// narrow enough to be a claim: the truth is inside it AND the interval
/// is under a micrometre wide.
#[test]
fn a_clear_bar_still_answers_and_the_enclosure_is_narrow() {
    let tol = Tol::witness();
    let topo::BooleanResult::Body(out) = topo::union(
        &pipe(),
        &finished(
            "the bar",
            brick::<geom_core::Interval>((1.5, 2.5), (-0.25, 0.25), (-0.25, 0.25), tol),
            tol,
        ),
        tol,
    )
    .expect("no crossing to route") else {
        panic!("two clear solids union into a two-shell body");
    };
    assert_eq!(out.body.shells().count(), 2);
    let v = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the measured body")
        .met()
        .expect("the measured body")
        .closed
        .volume;
    let truth = PI * 4.0 + 1.0 * 0.5 * 0.5;
    assert!(
        v.lo() <= truth && truth <= v.hi(),
        "the enclosure must contain the truth: {v:?} vs {truth}"
    );
    assert!(
        v.hi() - v.lo() < 1e-6,
        "the enclosure must be a claim, not a shrug: width {}",
        v.hi() - v.lo()
    );
}
