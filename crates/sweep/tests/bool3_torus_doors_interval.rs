//! Issue 1011, the torus half: the torus containment doors at the
//! CERTIFIED scalar.
//!
//! The point of the lane is that the arm's margins are honest
//! enclosures rather than `f64` luck. A ray's crossings of a torus are
//! counted by its side of the tube at each place where its distance to it
//! turns, and an enclosure of the distance is of the whole box of rays at
//! once: squares of what may be zero go through `powi`, and each place is a
//! stretch that holds the turn of every member.
//!
//! Probes are dyadic where the geometry allows, so the enclosures are
//! points and every margin decides definitely.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::interval::{iv, p2, p3, v2};
use geom_core::Tol;
use geom_core::{Band, Interval};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::boolean::{SolidContainment, point_in_solid};

/// The donut at the certified scalar: a circle of radius 0.25 about
/// `(1, 0)` revolved fully about the y axis — `R = 1`, `r = 0.25`, both
/// dyadic, so the torus's own data are exact intervals and every margin
/// below is the arm's arithmetic rather than the fixture's.
fn donut() -> topo::Body<Interval> {
    let lp = bulge_loop(vec![(p2(1.0, -0.25), iv(1.0)), (p2(1.0, 0.25), iv(1.0))]);
    let vp = Profile::new(SketchPlane::<Interval>::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    };
    revolve(&vp, axis, Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

#[test]
fn interval_torus_doors_classify_in_out_and_the_hole() {
    let body = donut();
    let b = Band::linear(Tol::witness()).unwrap();
    // Interior: the tube's spine circle, on the chart seam and a quarter
    // turn off it, and a dyadic point inside the tube off the midplane.
    for q in [p3(1.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), p3(1.125, 0.125, 0.0)] {
        assert_eq!(
            point_in_solid(&body, q, b, Tol::witness()).unwrap(),
            SolidContainment::In,
            "interior at {q:?}"
        );
    }
    // The HOLE — the four-crossing ray, whose two nearer crossings are
    // what makes this `Out`. A count that had lost the near pair would
    // answer `In` here.
    assert_eq!(
        point_in_solid(&body, p3(0.0, 0.0, 0.0), b, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
    // Exterior: past the outer equator, above the tube, and far away.
    for q in [p3(1.5, 0.0, 0.0), p3(1.0, 0.5, 0.0), p3(4.0, 2.5, 1.5)] {
        assert_eq!(
            point_in_solid(&body, q, b, Tol::witness()).unwrap(),
            SolidContainment::Out,
            "exterior at {q:?}"
        );
    }
    // The boundary: the outer and inner equators, both dyadic.
    for q in [p3(1.25, 0.0, 0.0), p3(0.75, 0.0, 0.0)] {
        assert_eq!(
            point_in_solid(&body, q, b, Tol::witness()).unwrap(),
            SolidContainment::OnBoundary,
            "boundary at {q:?}"
        );
    }
}
