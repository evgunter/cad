//! The witness's two sides on the one in-lane class off a torus's axis
//! that the kernel can rest on its locus: a sphere centred on a torus's
//! spine is tangent to it along a whole MERIDIAN circle
//! (`geom_brep::tangent_certificate_lane`'s docs). Limb 2 bounds the
//! witness within ε of both surfaces there, so every reading is definite
//! and the table stops at the drift gate: the circle is off the torus's
//! axis, where the relative curvature's drift bound has no argument. A
//! witness lifted definitely off the locus is a measured miss at a
//! sample, and is ruled out.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};
use topo::boolean::contact_verify::tangent_locus_relation;
use topo::contact::{TangentRow, TangentRuling, TangentVerdict, Uncertified};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Torus `R = 1`, `r = 0.2` about z; the sphere of radius `0.2` on its
/// spine at `(1, 0, 0)`; the meridian circle there, lifted radially by
/// `lift`.
fn meridian(lift: f64) -> (Surface<f64>, Surface<f64>, Curve3<f64>) {
    let torus = Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    };
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.2, geom_core::Tol::witness()),
    };
    let circle = Curve3::circle(
        Point3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(0.2 + lift),
        Vec3::new(1.0, 0.0, 0.0),
    );
    (torus, sphere, circle)
}

fn read(lift: f64) -> TangentVerdict {
    let (torus, sphere, circle) = meridian(lift);
    let whole = core::f64::consts::TAU;
    // The ball rests in the tube's hollow: the torus face looks into
    // it (its material outside the tube), the ball's out of the ball,
    // so the two materials touch from outside along the meridian.
    tangent_locus_relation(&torus, false, &sphere, true, &circle, 0.0, whole, band())
}

/// The drift gate, the torus named.
const GATED: TangentVerdict =
    TangentVerdict::NotCertifiable(Uncertified::DriftUnargued(geom::SurfaceKind::Torus));

#[test]
fn the_exact_meridian_stops_at_the_drift_gate() {
    let out = read(0.0);
    assert_eq!(
        out, GATED,
        "on the locus the witness clears and every reading is definite"
    );
}

#[test]
fn a_meridian_lifted_inside_the_zero_band_stops_at_the_drift_gate() {
    // Lifted off both surfaces alike, so the touch, their limb-2 bounds
    // summed, reads twice the lift.
    let out = read(0.3 * band().zero());
    assert_eq!(out, GATED, "a sample within ε is not a miss");
}

#[test]
fn a_meridian_lifted_beyond_the_band_is_ruled_out_at_its_sample() {
    let out = read(3.0 * band().escalate());
    let TangentVerdict::Ruled(TangentRuling::Row { row, .. }) = out else {
        panic!("a sample definitely off the surface is a miss: {out:?}");
    };
    assert_eq!(
        row,
        TangentRow::Off(geom_brep::PairSide::First),
        "the sample is the miss"
    );
}

/// The drift gate's refusal rests on DEFINITE readings (each sample on
/// the surface, limb 2 within the band, the coaxiality defect decided past
/// it), so it is no escalation and stays off the frame's escalation log:
/// a node that builds past an unglued pair must not read to the driver as
/// undecided. The readings stay on the verdict log.
#[test]
fn the_drift_gate_refusal_is_not_on_the_escalation_log() {
    let bracket = geom_core::k_stats::Bracket::open();
    let out = read(0.0);
    let log = bracket.finish();
    assert_eq!(out, GATED);
    assert!(
        log.escalations.is_empty(),
        "no escalation on the log: {:?}",
        log.escalations
    );
    for name in [
        topo::ContactVerifyRead::OffFirst.erased(),
        topo::ContactVerifyRead::Touch.erased(),
        geom_brep::TangentRead::DriftCoaxial.erased(),
    ] {
        assert!(
            log.verdicts.iter().any(|v| v.predicate == name),
            "{name} decided and recorded"
        );
    }
}

/// **No reading at the shared point masks a later one.** A great circle
/// of the sphere turned 0.3 rad about the point it shares with the
/// torus's meridian: at that point the sample lies on both surfaces, and
/// further round the circle stands definitely off the torus. Started on the shared point or off it,
/// the table reads every sample and the measured miss answers.
#[test]
fn a_sample_on_both_surfaces_does_not_mask_a_later_ruling() {
    let (torus, sphere, _) = meridian(0.0);
    let alpha: f64 = 0.3;
    let turned = Curve3::circle(
        Point3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, alpha.cos(), alpha.sin()),
        geom_core::Size::fixture(0.2),
        Vec3::new(1.0, 0.0, 0.0),
    );
    for start in [0.0, 1.0] {
        let out = tangent_locus_relation(
            &torus,
            true,
            &sphere,
            false,
            &turned,
            start,
            start + core::f64::consts::TAU,
            band(),
        );
        assert!(
            matches!(out, TangentVerdict::Ruled(_)),
            "started at {start}: the circle leaves the torus: {out:?}"
        );
    }
}
