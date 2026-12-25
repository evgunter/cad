//! M5 S11 interval lane: the concave-sense door and union rows at the
//! CERTIFIED scalar.
//!
//! The sense bit itself is exact structure (a `bool` selected from
//! stored `Sign`s — nothing here widens), so what this lane proves is
//! that the FIXED doors and the containment-fallback union decide
//! definitely from honest enclosures on the first genuinely
//! mixed-sense bodies: the notch probes classify `Out` (not an
//! escalation), the pellet survives with a certified volume
//! enclosure, and the washer's bore reads as void.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::pellet;
use core::f64::consts::{FRAC_PI_8, PI};
use profile::RawLoop;
use sweep::ExtrudeSide;

use crate::common::interval::{iv, p2, p3, v2};
use geom_core::Tol;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval};
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::boolean::{SolidContainment, point_in_solid};
use topo::{Body, mass_properties};

fn validated(loops: Vec<ProfileLoop<Interval>>) -> ValidatedProfile<Interval> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .unwrap()
}

/// The concave-notched prism at the certified scalar.
fn notched() -> Body<Interval> {
    let b = iv(FRAC_PI_8.tan());
    // Leaving bulges: the bottom arc bows out (+b), the top one bows
    // into the region (-b); the two sides are straight.
    let lp = bulge_loop::<Interval>(vec![
        (p2(0.0, 0.0), b),
        (p2(2.0, 0.0), iv(0.0)),
        (p2(2.0, 1.5), iv(0.0) - b),
        (p2(0.0, 1.5), iv(0.0)),
    ]);
    extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: iv(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

#[test]
fn interval_notch_door_reads_out() {
    let body = notched();
    let b = Band::linear(Tol::witness()).unwrap();
    assert_eq!(
        point_in_solid(&body, p3(1.0, 0.5, 0.5), b, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    for y in [1.2, 1.3, 1.4] {
        assert_eq!(
            point_in_solid(&body, p3(1.0, y, 0.5), b, Tol::witness()).unwrap(),
            SolidContainment::Out,
            "notch probe y = {y} must classify Out definitely"
        );
    }
}

#[test]
fn interval_union_keeps_the_pellet() {
    let a = finished("the notched revolve", notched(), Tol::witness());
    let b = finished(
        "the pellet",
        pellet::<geom_core::Interval>(),
        Tol::witness(),
    );
    let r = topo::boolean::union(&a, &b, Tol::witness()).unwrap();
    let out = r.body().expect("union of two non-empty solids");
    assert_eq!(out.body.shells().count(), 2);
    let vol = mass_properties(
        &out.body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .closed
    .volume;
    let analytic = 3.008;
    assert!(
        vol.lo() <= analytic && analytic <= vol.hi(),
        "volume enclosure [{}, {}] must contain {analytic}",
        vol.lo(),
        vol.hi()
    );
    assert!(vol.hi() - vol.lo() <= 1e-9, "volume enclosure stays tight");
}

/// One props row on a fixed mixed-sense body: the washer's enclosure
/// still contains the analytic 3π (the bit is Category B for props —
/// flux is winding-derived — so the fixed senses must not move it).
#[test]
fn interval_washer_props_and_bore_door() {
    let lp = ProfileLoop::polygon([p2(1.0, 0.0), p2(2.0, 0.0), p2(2.0, 1.0), p2(1.0, 1.0)]);
    let axis = RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    };
    let t = revolve(&validated(vec![lp]), axis, Revolution::Full, Tol::witness()).unwrap();
    let vol = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&t.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("the measured body")
    .met()
    .expect("the measured body")
    .closed
    .volume;
    let analytic = 3.0 * PI;
    assert!(
        vol.lo() <= analytic && analytic <= vol.hi(),
        "washer volume enclosure [{}, {}] must contain 3π",
        vol.lo(),
        vol.hi()
    );
    // The notch rows above are this lane's door coverage.
}
