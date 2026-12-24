//! **M6-3 Leg F acceptance: `tube_along_arc`** — the world-coordinate
//! tube/torus door (the Ev-ratified rider, #175 thread).
//!
//! The pins, per the binding spec (§6): a tube-door donut against the
//! revolve-door donut — same census, same tier-3 outcome; volume
//! exact by Pappus (`2π²Rr²`, bracket-pinned against the certified
//! enclosure); and **`minor_radius` stored bit-exact** — the 56-ulp
//! reconstruction drift is retired FOR THIS DOOR, and the retirement
//! is pinned with `==`, not a tolerance. No cross-door bit-identity
//! contract exists (module docs): the census and certified statements
//! match; the bits need not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Surface;
use geom_core::Tol;
use geom_core::{Point2, Point3, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::tube_frame;
use sweep::{Revolution, RevolveAxis, TubeError, TubeWindow, revolve, tube_along_arc};
use topo::Body;

const R: f64 = 2.0;
const MINOR: f64 = 0.5;

fn tube_donut() -> Body<f64> {
    tube_along_arc::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            Tol::witness(),
        ),
        R,
        TubeWindow::Full,
        MINOR,
        Tol::witness(),
    )
    .expect("the tube-door donut builds")
    .body
    .into_body()
}

/// The revolve-door donut of the same torus (the corpus `donut()`
/// construction: a bulge-encoded circle profile about the y-axis).
fn revolve_donut() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(R - MINOR, 0.0), 1.0),
        (Point2::new(R + MINOR, 0.0), 1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve::<f64>(&vp, axis, Revolution::Full, Tol::witness())
        .expect("the revolve donut builds")
        .body
        .into_body()
}

fn census(body: &Body<f64>) -> (usize, usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
        body.solids().count(),
    )
}

/// Census + tier parity with the revolve door, and both tier-3 green.
#[test]
fn tube_donut_matches_the_revolve_donut() {
    let tube = tube_donut();
    let rev = revolve_donut();
    assert_eq!(
        census(&tube),
        census(&rev),
        "same census through both doors"
    );
    for (name, body) in [("tube", &tube), ("revolve", &rev)] {
        assert_eq!(topo::validate(body), Ok(()), "{name} tier 1");
        assert_eq!(topo::validate_closed(body), Ok(()), "{name} tier 2");
        assert_eq!(
            topo::validate_geometric(body, Tol::witness()),
            Ok(()),
            "{name} tier 3"
        );
    }
}

/// The 56-ulp drift, retired for this door: the stored torus surface's
/// `minor_radius` (and major, centre, axis, u_ref) IS the input, bit
/// for bit.
#[test]
fn tube_minor_radius_is_stored_bit_exact() {
    let tube = tube_donut();
    let mut tori = 0usize;
    for (fk, _) in tube.faces() {
        let Surface::Torus { frame, ring } = tube.face_surface(fk).expect("surface resolves")
        else {
            continue;
        };
        let major_radius = ring.major_radius();
        let minor_radius = ring.minor_radius();
        let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        tori += 1;
        assert!(minor_radius.to_bits() == MINOR.to_bits(), "minor bit-exact");
        assert!(major_radius.to_bits() == R.to_bits(), "major bit-exact");
        assert_eq!(
            (center.x, center.y, center.z),
            (0.0, 0.0, 0.0),
            "centre verbatim"
        );
        assert_eq!((axis.x, axis.y, axis.z), (0.0, 1.0, 0.0), "axis verbatim");
        assert_eq!(
            (u_ref.x, u_ref.y, u_ref.z),
            (1.0, 0.0, 0.0),
            "u_ref verbatim"
        );
    }
    assert!(tori >= 1, "the tube body stores torus walls");
    // And the revolve door's reconstruction really is the thing this
    // door retires: its minor MAY drift by ulps (the 56-ulp lily
    // finding's class). Measured on THIS fixture's parameters
    // (R = 2, r = 0.5) the bulge-1 reconstruction happens to be
    // exact — 0 ulps (the review's measurement, adopted) — which is
    // precisely why the retirement is a CONTRACT pin on the tube
    // door (`==` above), not an inequality against the revolve's
    // value: the revolve's drift is input-dependent and its size is
    // the revolve's own business.
    let rev = revolve_donut();
    let rev_minor = rev
        .faces()
        .find_map(|(fk, _)| match rev.face_surface(fk) {
            Ok(Surface::Torus { ring, .. }) => Some(ring.minor_radius()),
            _ => None,
        })
        .expect("the revolve donut stores a torus");
    // Not asserting drift != 0 (a future exact profile lane may close
    // it); asserting the TUBE door cannot drift is the pin above.
    let _ = rev_minor;
}

/// Volume exact by Pappus: `V = 2π²Rr²`, to the rounding of the torus
/// face's closed form, whose pad is 0 and counts none of it: a whole
/// donut's flux sums a few terms of its own size, a few ulps.
#[test]
fn tube_donut_volume_is_pappus_exact() {
    let tube = topo::test_support::finished("tube", tube_donut(), Tol::witness());
    let props = topo::mass_properties(
        &tube,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("mass properties");
    let exact = 2.0 * PI * PI * R * MINOR * MINOR;
    let pad = props.enclosure.volume_pad;
    assert!(
        (props.enclosure.volume - exact).abs() <= pad + 4.0 * f64::EPSILON * exact,
        "V = {} ± {pad} must be Pappus {exact} to four ulps",
        props.enclosure.volume
    );
}

/// A window builds the wedge (caps present), and the degenerate and
/// full-range window doors refuse typed.
///
/// The door has no frame refusals left: the spine frame arrives as an
/// `RigidMotion`, decided at its mint, so a non-unit axis and a
/// reference off perpendicular are no longer refusals at all — the
/// two rows below say what the mint does with each instead.
#[test]
fn tube_window_and_refusal_doors() {
    let wedge = tube_along_arc::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            Tol::witness(),
        ),
        R,
        TubeWindow::Arc { t0: 0.25, t1: 1.75 },
        MINOR,
        Tol::witness(),
    )
    .expect("the wedge builds")
    .body;
    assert_eq!(topo::validate_closed(&wedge), Ok(()), "wedge tier 2");
    assert_eq!(
        topo::validate_geometric(&wedge, Tol::witness()),
        Ok(()),
        "wedge tier 3"
    );
    assert_eq!(wedge.faces().count(), 4, "two walls + two caps");

    let build = |axis: Vec3<f64>, u_ref: Vec3<f64>, window| {
        tube_along_arc::<f64>(
            tube_frame(Point3::new(0.0, 0.0, 0.0), axis, u_ref, Tol::witness()),
            R,
            window,
            MINOR,
            Tol::witness(),
        )
    };
    // **A non-unit axis is no longer a refusal**: the frame mint
    // normalizes it, so the body is the one the unit axis builds, face
    // for face and number for number.
    let scaled = topo::test_support::finished(
        "scaled",
        build(Vec3::unit_y() * 1.5, Vec3::unit_x(), TubeWindow::Full)
            .expect("a scaled axis names the same spine")
            .body,
        Tol::witness(),
    );
    let unit = topo::test_support::finished(
        "unit",
        build(Vec3::unit_y(), Vec3::unit_x(), TubeWindow::Full)
            .expect("the unit axis builds")
            .body,
        Tol::witness(),
    );
    assert_eq!(scaled.faces().count(), unit.faces().count());
    assert_eq!(
        topo::test_support::pinned_volume("mass properties", &scaled, Tol::witness())
            .volume
            .to_bits(),
        topo::test_support::pinned_volume("mass properties", &unit, Tol::witness())
            .volume
            .to_bits(),
        "the normalized axis builds the same torus, bit for bit"
    );
    // **A reference ON the axis line still refuses** — it names no
    // radial — and it refuses at the FRAME MINT, under the direction
    // door's own vocabulary, before the tube door is reached.
    assert_eq!(
        geom_core::RigidMotion::from_axis_and_reference(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_y(),
            geom_core::test_support::StandIn::Reading,
            geom_core::Band::linear(Tol::witness()).expect("the witness band"),
        )
        .unwrap_err(),
        geom_core::OrthonormalizeError {
            axis: geom_core::OrthoAxis::V,
            error: geom_core::UnitVec3Error::Degenerate,
        }
    );
    assert!(matches!(
        build(
            Vec3::unit_y(),
            Vec3::unit_x(),
            TubeWindow::Arc { t0: 1.0, t1: 1.0 }
        ),
        Err(TubeError::DegenerateWindow)
    ));
    assert!(matches!(
        build(
            Vec3::unit_y(),
            Vec3::unit_x(),
            TubeWindow::Arc {
                t0: 0.0,
                t1: core::f64::consts::TAU
            }
        ),
        Err(TubeError::FullRangeWindow)
    ));
    // A tube circle reaching the axis (R = 0.4 < r) refuses through
    // the SHARED revolve decide — the no-fork claim, executed: the
    // circle's inner vertex, at `R − r = −0.1`, lies across the axis.
    let reaching = tube_along_arc::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            Tol::witness(),
        ),
        0.4,
        TubeWindow::Full,
        MINOR,
        Tol::witness(),
    );
    assert!(
        matches!(
            reaching,
            Err(TubeError::Revolve(sweep::RevolveError::VertexCrossesAxis {
                vertex_index: 1,
                ..
            }))
        ),
        "{:?}",
        reaching.map(|_| "built")
    );
}

/// **§9.3 interval row:** the tube door at the interval scalar —
/// build, tier 3, and the Pappus volume bracketed enclosure-style.
mod certified {
    use geom_core::interval::Interval;

    use super::*;

    use crate::common::interval::{iv, p3, v3};

    #[test]
    fn the_tube_donut_certifies_and_encloses_pappus_at_interval() {
        let t = tube_along_arc::<Interval>(
            tube_frame(
                p3(0.0, 0.0, 0.0),
                v3(0.0, 1.0, 0.0),
                v3(1.0, 0.0, 0.0),
                Tol::witness(),
            ),
            iv(R),
            TubeWindow::Full,
            iv(MINOR),
            Tol::witness(),
        )
        .expect("the tube builds at Interval");
        assert_eq!(
            topo::validate_geometric(&t.body, Tol::witness()),
            Ok(()),
            "tier 3"
        );
        let m = topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&t.body),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("mass properties");
        let exact = 2.0 * PI * PI * R * MINOR * MINOR;
        let (lo, hi) = (
            geom_core::test_support::RawEnds::lo(m.enclosure.volume)
                - geom_core::test_support::RawEnds::hi(m.enclosure.volume_pad),
            geom_core::test_support::RawEnds::hi(m.enclosure.volume)
                + geom_core::test_support::RawEnds::hi(m.enclosure.volume_pad),
        );
        assert!(lo <= exact && exact <= hi, "Pappus {exact} ∈ [{lo}, {hi}]");
        // Containment alone is monotone in the degrading direction, so
        // the enclosure needs a width. The torus takes the CLOSED-FORM
        // lane, so both quadrature pads are exactly 0 here and the
        // whole bracket is the `Interval` scalar's own: measured
        // 5.7e-14 on a 9.87 m³ body (5.8e-15 relative). The ceiling is
        // 18x that, and it goes red if the scalar's enclosure starts
        // growing through the revolve.
        assert!(
            hi - lo < 1e-12,
            "the certified bracket is {} m³ wide on a {exact} m³ body",
            hi - lo
        );
    }
}
