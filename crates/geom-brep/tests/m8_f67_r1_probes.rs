//! M8-F67 blinded-review probes (unit r1): the typed-margin fold-in
//! attacked where the shipped twins do not reach.
//!
//! - The arc-length lower-bound claim re-derived and EXECUTED for a
//!   RATIONAL carrier and a multi-span non-rational carrier (the
//!   shipped twins only exercise a degree-1 unit-weight segment).
//! - Poison and backwards-span behaviour driven END-TO-END through
//!   the certify gate and both pcurve lanes (fitted and iso), not
//!   just the `param_rate_gate` unit.
//! - The pcurve gate's own reparametrization invariance, sampled at
//!   `Probe` through the iso lane.
//!
//! **The nightly executes this suite; the PR gate only builds it.** It is
//! rostered in `scripts/gates/probe-suite-census.sh` (`RUN_FLOOR`) and run
//! under the DEFAULT selection by `scripts/k_probe_sweep.sh` in the
//! nightly's dev-probe row, whose tally is floored by `--check-executed`,
//! so a red here reds the nightly. The PR gate compiles it (`clippy
//! --all-features`) and runs none of it, so a PR can merge green over a red
//! here. By hand:
//! `cargo test -p geom-brep --features probe --test all -- m8_f67_r1_probes::`.

#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_1_SQRT_2;
use geom_core::Real;
use geom_core::spline::Knots;
use std::sync::Arc;

use crate::shared::fixture;
use crate::shared::tol::band;
use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_brep::keys::SurfaceKey;
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, FittedLane, NurbsLane, Pcurve,
    PcurveCache, PcurveCertifyError, PcurveCheck, SurfacePair,
};
use geom_core::k_stats::{self, Probe};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Vec3};
use slotmap::SlotMap;

/// Chord-sum arc length of a `Curve3<f64>` over `[d0, d1]` — a LOWER
/// bound on the true arc length at every sample count, so a metered
/// comparand at or below it is certainly a lower bound too.
fn chord_sum(c: &Curve3<f64>, d0: f64, d1: f64, n: usize) -> f64 {
    let mut acc = 0.0;
    let mut prev = c.eval(d0);
    for i in 1..=n {
        #[allow(clippy::cast_precision_loss)]
        let t = d0 + (d1 - d0) * (i as f64) / (n as f64);
        let p = c.eval(t);
        acc += prev.distance(p);
        prev = p;
    }
    acc
}

/// The rational quarter circle of radius 2 in the `z = 0` plane,
/// authored over the knot domain `[0, s]` — the same locus at every
/// `s`, so `s` is the reparametrization knob.
fn quarter_circle(s: f64) -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, s, s, s], 2).expect("knots");
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
        ],
        vec![1.0, FRAC_1_SQRT_2, 1.0],
    )
    .expect("the rational arc builds");
    Curve3::Nurbs(Arc::new(n))
}

/// A curved multi-span non-rational degree-2 net over `[0, 2s]`.
fn wiggle(s: f64) -> Curve3<f64> {
    let k =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, s, 2.0 * s, 2.0 * s, 2.0 * s], 2).expect("knots");
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, -0.5, 0.5),
            Point3::new(3.0, 0.5, 0.0),
        ],
        vec![Real::one(); 4],
    )
    .expect("the net builds");
    Curve3::Nurbs(Arc::new(n))
}

fn speed_bound(c: &Curve3<f64>) -> f64 {
    let Curve3::Nurbs(n) = c else {
        panic!("the probes' carriers are nets by construction")
    };
    n.speed_lower_bound().get()
}

/// CLAIM 1, rational arm: `domain × speed_lower_bound` is a genuine
/// arc-length lower bound, and the product is invariant under the
/// `t → 2t` reparametrization while the bare rate splits by 2.
#[test]
fn rational_metered_length_is_an_arc_length_lower_bound_and_reparam_invariant() {
    let c1 = quarter_circle(1.0);
    let b1 = speed_bound(&c1);
    assert!(b1 > 0.0, "a healthy rational arc states a positive bound");
    let metered = 1.0 * b1;
    let chords = chord_sum(&c1, 0.0, 1.0, 4096);
    // chord_sum underestimates the true arc length (pi here), so this
    // is the strict test of the lower-bound claim.
    assert!(
        metered <= chords,
        "domain x bound {metered:e} exceeds the chord-sum arc length {chords:e}"
    );
    let c2 = quarter_circle(2.0);
    let b2 = speed_bound(&c2);
    let metered2 = 2.0 * b2;
    assert!(
        ((metered - metered2) / metered).abs() < 1e-14,
        "the metered length must be reparametrization-invariant: {metered:e} vs {metered2:e}"
    );
    assert!(
        (b1 / b2 - 2.0).abs() < 1e-12,
        "the bare rate must split the twins: {b1:e} vs {b2:e}"
    );
}

/// CLAIM 1, non-rational multi-span arm: same statement for a curved
/// two-span degree-2 net.
#[test]
fn multispan_metered_length_is_an_arc_length_lower_bound_and_reparam_invariant() {
    let c1 = wiggle(1.0);
    let b1 = speed_bound(&c1);
    assert!(b1 > 0.0, "a healthy net states a positive bound");
    let metered = 2.0 * b1;
    let chords = chord_sum(&c1, 0.0, 2.0, 4096);
    assert!(
        metered <= chords,
        "domain x bound {metered:e} exceeds the chord-sum arc length {chords:e}"
    );
    let c2 = wiggle(2.0);
    let metered2 = 4.0 * speed_bound(&c2);
    assert!(
        ((metered - metered2) / metered).abs() < 1e-14,
        "the metered length must be reparametrization-invariant: {metered:e} vs {metered2:e}"
    );
}

// ---- End-to-end poison / backwards-span probes (f64 lane). ----

fn axis_planes_f64() -> (Surface<f64>, Surface<f64>) {
    (
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        },
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        },
    )
}

fn degenerate_net() -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let p = Point3::new(0.0, 0.0, 1.0);
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![p, p],
        vec![Real::one(); 2],
    )
    .expect("the degenerate net builds");
    Curve3::Nurbs(Arc::new(n))
}

/// A carrier on [`quarter_cylinder_wall`]'s `u = 0` ruling, `(1, 0, z)`,
/// the iso line the pcurve-lane probes state: on its chart, so a lane's
/// own refusal stands rather than ending by the carrier's incidence read
/// (a refused certificate on a spline chart ends by that read).
fn ruling_segment_f64(length: f64) -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, length)],
        vec![Real::one(); 2],
    )
    .expect("the carrier builds");
    Curve3::Nurbs(Arc::new(n))
}

/// The degenerate net collapsed to a point of [`quarter_cylinder_wall`]'s
/// `u = 0` ruling: its speed is a poison meter, and it is on its chart.
fn degenerate_net_on_the_wall() -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let p = Point3::new(1.0, 0.0, 1.0);
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![p, p],
        vec![Real::one(); 2],
    )
    .expect("the degenerate net builds");
    Curve3::Nurbs(Arc::new(n))
}

fn axis_segment_f64(length: f64) -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 0.0, length)],
        vec![Real::one(); 2],
    )
    .expect("the carrier builds");
    Curve3::Nurbs(Arc::new(n))
}

fn certify_axis(carrier: Curve3<f64>, t0: f64, t1: f64) -> Result<EdgeCurve<f64>, CertifyError> {
    let (px, py) = axis_planes_f64();
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let s1 = arena.insert(px);
    let s2 = arena.insert(py);
    let witness = carrier.eval((t0 + t1) * 0.5);
    let (start, end) = (carrier.eval(t0), carrier.eval(t1));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(witness),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::certify(
        spec,
        start,
        end,
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
}

/// CLAIM 2, certify gate: a poison meter escalates `Invalid` naming
/// `geom_brep::CertifyRead::NurbsSpanMeter` — never a silent pass, never `IntervalNotForward`.
#[test]
fn certify_poison_meter_escalates_invalid_at_the_meter() {
    match certify_axis(degenerate_net(), 0.0, 1.0) {
        Err(CertifyError::Escalated { cause, .. }) => {
            assert_eq!(
                cause.predicate,
                Some(geom_brep::CertifyRead::NurbsSpanMeter.erased()),
                "{cause:?}"
            );
            assert!(cause.margin.is_invalid(), "{cause:?}");
        }
        other => panic!("a poison meter must escalate at the meter: {other:?}"),
    }
}

/// CLAIM 2, certify gate: a backwards span on a HEALTHY carrier stays a
/// span that does not run forward (at this minting door, the caller's:
/// `StatedInterval`) — the two failure modes remain distinct.
#[test]
fn certify_backwards_span_stays_interval_not_forward() {
    match certify_axis(axis_segment_f64(1.0), 1.0, 0.0) {
        Err(CertifyError::StatedInterval {
            refused: geom_brep::StatedSpan::Forward(_),
        }) => {}
        other => panic!("a backwards span must stay one that does not run forward: {other:?}"),
    }
}

/// The rational quarter-cylinder wall (the m7_8 fixture, verbatim).
fn quarter_cylinder_wall() -> Surface<f64> {
    Surface::Nurbs(Arc::new(fixture::quarter_cylinder_wall()))
}

/// CLAIM 2, iso lane: the poison meter refuses AT THE METER
/// (`geom_brep::PcurveInterval::Meter`, `Invalid`), end-to-end through
/// `PcurveCache::certify`, not just at the helper.
#[test]
fn iso_lane_poison_meter_escalates_invalid_end_to_end() {
    let iso = Pcurve::IsoLine {
        line: geom_brep::ChartLine::column(0.0),
        at0: 0.0,
        rate: 1.0,
    };
    let got = PcurveCache::certify(
        iso,
        0.0,
        1.0,
        &degenerate_net_on_the_wall(),
        &quarter_cylinder_wall(),
        band(),
    );
    match got {
        Err(PcurveCertifyError::Escalated {
            check: PcurveCheck::ParamSpan,
            cause,
            ..
        }) => {
            assert_eq!(
                cause.predicate,
                Some(geom_brep::PcurveInterval::Meter.erased()),
                "{cause:?}"
            );
            assert!(cause.margin.is_invalid(), "{cause:?}");
        }
        other => panic!("the iso lane must refuse a poison meter at the meter: {other:?}"),
    }
}

/// CLAIM 2, iso lane: a healthy carrier with a backwards span stays
/// `IntervalNotForward` — distinguishable from the poison refusal.
#[test]
fn iso_lane_backwards_span_stays_interval_not_forward() {
    let iso = Pcurve::IsoLine {
        line: geom_brep::ChartLine::column(0.0),
        at0: 0.0,
        rate: 1.0,
    };
    let got = PcurveCache::certify(
        iso,
        1.0,
        0.0,
        &ruling_segment_f64(1.0),
        &quarter_cylinder_wall(),
        band(),
    );
    match got {
        Err(PcurveCertifyError::IntervalNotForward) => {}
        other => panic!("a backwards span must stay IntervalNotForward: {other:?}"),
    }
}

/// CLAIM 2, fitted lane: the poison meter refuses at the meter through
/// `PcurveCache::admit_fit`, the fit's door (check 1 passes on the spline chart,
/// so check 2's gate is the deciding site).
#[test]
fn fitted_lane_poison_meter_escalates_invalid_end_to_end() {
    let ik = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("image knots");
    let image = NurbsCurve2::new(
        ik,
        vec![Point2::new(0.0, 0.0), Point2::new(0.0, 1.0)],
        vec![1.0; 2],
    )
    .expect("the image builds");
    let wall = quarter_cylinder_wall();
    let got = PcurveCache::admit_fit(
        image,
        0.0,
        1.0,
        &degenerate_net_on_the_wall(),
        &wall,
        band(),
        FittedLane::certified(),
    );
    match got {
        Err(PcurveCertifyError::Escalated {
            check: PcurveCheck::ParamSpan,
            cause,
            ..
        }) => {
            assert_eq!(
                cause.predicate,
                Some(geom_brep::PcurveInterval::Meter.erased()),
                "{cause:?}"
            );
            assert!(cause.margin.is_invalid(), "{cause:?}");
        }
        other => panic!("the fitted lane must refuse a poison meter at the meter: {other:?}"),
    }
}

// ---- The pcurve gate's own reparametrization twin, at Probe. ----

fn probe_segment(length: f64, domain: f64) -> Curve3<Probe> {
    let k = KnotVector::clamped(vec![0.0, 0.0, domain, domain], 1).expect("knots");
    let n = NurbsCurve3::new(
        Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![
            Point3::new(Probe(0.0), Probe(0.0), Probe(0.0)),
            Point3::new(Probe(0.0), Probe(0.0), Probe(length)),
        ],
        vec![Real::one(); 2],
    )
    .expect("the carrier builds");
    Curve3::Nurbs(Arc::new(n))
}

/// CLAIM 1 extension to the F6 sites: the iso lane's
/// `geom_brep::PcurveInterval::Meter` AND `geom_brep::PcurveInterval::Forward` margins are
/// both invariant under `t → 2t`.
#[test]
fn iso_lane_gate_and_span_margins_are_reparametrization_invariant() {
    let wall: Surface<Probe> = {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("u knots");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("v knots");
        let control: Vec<Point3<Probe>> = [
            (1.0, 0.0, 0.0),
            (1.0, 0.0, 1.0),
            (1.0, 1.0, 0.0),
            (1.0, 1.0, 1.0),
            (0.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
        ]
        .iter()
        .map(|&(x, y, z)| Point3::new(Probe(x), Probe(y), Probe(z)))
        .collect();
        let w = FRAC_1_SQRT_2;
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                Knots::from(ku).fixture_at(geom_core::Real::from_f64),
                Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                [1.0, 1.0, w, w, 1.0, 1.0].map(Probe).to_vec(),
            )
            .expect("wall"),
        ))
    };
    let margins = |domain: f64| {
        let iso = Pcurve::IsoLine {
            line: geom_brep::ChartLine::column(Probe(0.0)),
            at0: Probe(0.0),
            rate: Probe(1.0),
        };
        k_stats::start_recording();
        // The certification may fail past check 2 (the carrier is not
        // on the wall); the gate and span samples land first, which is
        // all this row reads.
        let _ = PcurveCache::certify(
            iso,
            Probe(0.0),
            Probe(domain),
            &probe_segment(1.0, domain),
            &wall,
            band(),
        );
        let samples = k_stats::take_samples();
        let get = |read: geom_brep::PcurveInterval| {
            samples
                .iter()
                .find(|s| s.predicate == read.erased())
                .unwrap_or_else(|| panic!("{read:?} must fire"))
                .margin
        };
        (
            get(geom_brep::PcurveInterval::Meter),
            get(geom_brep::PcurveInterval::Forward),
        )
    };
    let (gate1, fwd1) = margins(1.0);
    let (gate2, fwd2) = margins(2.0);
    assert!(
        (gate1 - gate2).abs() < 1e-15,
        "the gate margin must be invariant: {gate1:e} vs {gate2:e}"
    );
    assert!(
        (fwd1 - fwd2).abs() < 1e-15,
        "the forward margin must be invariant: {fwd1:e} vs {fwd2:e}"
    );
    assert!(
        (gate1 - 1.0).abs() < 1e-15 && (fwd1 - 1.0).abs() < 1e-15,
        "both margins ARE the 1 m subtended length: {gate1:e}, {fwd1:e}"
    );
}
