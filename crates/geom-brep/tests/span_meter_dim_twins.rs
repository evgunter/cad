//! Dimensional pins for the NURBS carrier's metric rate — the one
//! quantity `certify`'s span check and the pcurve lanes' interval
//! checks both meter with.
//!
//! D4's ε semantics require every `classify` comparand to be a LENGTH
//! (max deviation from specified geometry at a single point). A
//! carrier's speed lower bound is metres PER PARAMETER UNIT, not
//! metres, so gating it directly compared a rate against a metre band:
//! the verdict then depended on how the net happened to be
//! parametrized, which is not a property of the geometry at all. The
//! gated quantity is now the length that rate subtends over the net's
//! own knot domain — a lower bound on its arc length.
//!
//! Three claims, one per row below:
//!
//! - the margin IS the carrier's arc length (measured, not asserted
//!   by construction);
//! - it scales LINEARLY with the model (mm twin vs metre twin, ratio
//!   exactly 1000) — the D4 point-deviation claim;
//! - it is REPARAMETRIZATION-INVARIANT: the same locus authored over
//!   a doubled knot domain (`t → 2t`) answers the identical margin,
//!   while the bare rate answers half. That pair is what separates a
//!   length from a rate; the scale twin alone cannot, because a rate
//!   over a fixed domain scales linearly too.
//!
//! The fourth row is the weakening attack the metering closes: a
//! carrier whose true arc length lies INSIDE the band while its bare
//! rate is decisively positive. The old comparand certified it; the
//! length escalates it, and the row is sized in units of the run's own
//! ε so its posture is the same at every ε in the hosted matrix.
//!
//! **The nightly executes this suite; the PR gate only builds it.** It is
//! rostered in `scripts/gates/probe-suite-census.sh` (`RUN_FLOOR`) and run
//! under the DEFAULT selection by `scripts/k_probe_sweep.sh` in the
//! nightly's dev-probe row, whose tally is floored by `--check-executed`,
//! so a red here reds the nightly. The PR gate compiles it (`clippy
//! --all-features`) and runs none of it, so a PR can merge green over a red
//! here. By hand:
//! `cargo test -p geom-brep --features probe --test all -- span_meter_dim_twins::`.

#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3 as p, v3};
use crate::shared::tol::band;
use geom::Surface;
use geom::{Curve3, NurbsCurve3};
use geom_brep::keys::SurfaceKey;
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, NurbsLane, SurfacePair,
};
use geom_core::Sign;
use geom_core::Tol;
use geom_core::k_stats::{self, MarginSample, Probe, SampleOutcome};
use geom_core::spline::KnotVector;
use geom_core::test_support::twins::{Pairing, Twins};
use slotmap::SlotMap;

/// The `x = 0` and `y = 0` planes: two analytic charts whose
/// intersection locus is exactly the `z` axis, which is the class a
/// NURBS carrier certifies under (`EdgeDescription::Intersection`).
fn axis_planes() -> (Surface<Probe>, Surface<Probe>) {
    (
        Surface::Plane {
            frame: geom::Frame::new(p(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)),
        },
        Surface::Plane {
            frame: geom::Frame::new(p(0.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(1.0, 0.0, 0.0)),
        },
    )
}

/// The `z`-axis segment `0 → length`, authored as a degree-1 net over
/// the knot domain `[0, domain]`. The locus depends only on `length`;
/// `domain` is pure parametrization, so the pair `(length, domain)`
/// is exactly the scale/reparametrization knob these rows turn. The
/// net's speed lower bound is `length / domain`.
fn axis_segment(length: f64, domain: f64) -> Curve3<Probe> {
    let k = KnotVector::clamped(vec![0.0, 0.0, domain, domain], 1).expect("carrier knots");
    let n = NurbsCurve3::new(
        geom_core::spline::Knots::from(k).fixture_at(geom_core::Real::from_f64),
        vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, length)],
        vec![Probe(1.0); 2],
    )
    .expect("the carrier builds");
    Curve3::Nurbs(std::sync::Arc::new(n))
}

/// Certifies the segment against the axis planes through `Probe`'s
/// certified NURBS lane (the door a spline carrier between two
/// analytic surfaces needs) and returns the `geom_brep::CertifyRead::NurbsSpanMeter` sample
/// alongside the certification's own verdict.
/// Exactly one such sample fires per certification — the row asserts
/// that too.
fn span_meter_sample(
    length: f64,
    domain: f64,
) -> (MarginSample, Result<EdgeCurve<Probe>, CertifyError>) {
    let (px, py) = axis_planes();
    let mut arena: SlotMap<SurfaceKey, Surface<Probe>> = SlotMap::with_key();
    let s1 = arena.insert(px);
    let s2 = arena.insert(py);
    let carrier = axis_segment(length, domain);
    let witness = carrier.eval(Probe(domain * 0.5));
    let (start, end) = (carrier.eval(Probe(0.0)), carrier.eval(Probe(domain)));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(witness),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: Probe(0.0),
        param_end: Probe(domain),
    };
    k_stats::start_recording();
    let got = EdgeCurve::certify(
        spec,
        start,
        end,
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(Probe(1.0))),
        band(),
        NurbsLane::certified(),
    );
    let samples = k_stats::take_samples();
    let mut hits: Vec<MarginSample> = samples
        .into_iter()
        .filter(|s| s.predicate == geom_brep::CertifyRead::NurbsSpanMeter.erased())
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "the span meter is gated exactly once per certification: {hits:?}"
    );
    (hits.pop().expect("one sample"), got)
}

/// The margin IS the carrier's arc length — a metre, measured.
#[test]
fn the_span_meter_margin_is_the_carrier_arc_length() {
    let (sample, got) = span_meter_sample(1.0, 1.0);
    let (outcome, margin) = (sample.outcome, sample.margin);
    got.expect("a unit segment on the axis certifies");
    assert!(
        matches!(outcome, SampleOutcome::Definite(Sign::Positive)),
        "a 1 m carrier is decisively positive against every supported band: {outcome:?}"
    );
    assert!(
        (margin - 1.0).abs() < 1e-15,
        "margin {margin:e} is not the 1 m arc length"
    );
}

/// The D4 point-deviation claim: the margin scales LINEARLY with the
/// model. A scale-quadratic comparand answers 1e6 here.
#[test]
fn the_span_meter_margin_scales_linearly_with_the_model() {
    let (mm, a) = span_meter_sample(1e-3, 1.0);
    let (m, b) = span_meter_sample(1.0, 1.0);
    a.expect("mm twin certifies");
    b.expect("metre twin certifies");
    let twins = Twins {
        predicate: geom_brep::CertifyRead::NurbsSpanMeter.erased(),
        small: &[mm],
        large: &[m],
    };
    let pairs = twins.decisive_pairs(Pairing::Site, |_| true);
    assert_eq!(pairs.len(), 1, "both twins decide their meter: {pairs:?}");
    let ratio = pairs[0].1 / pairs[0].0;
    assert!(
        (ratio / 1e3 - 1.0).abs() < 1e-12,
        "margin must scale linearly with the model: ratio {ratio:e}"
    );
}

/// **The fold-in's own proof.** Same locus, doubled knot domain: the
/// metered length is invariant, while the bare rate the gate used to
/// classify halves. A rename could not produce this row.
#[test]
fn the_span_meter_margin_is_reparametrization_invariant() {
    let (unit, a) = span_meter_sample(1.0, 1.0);
    let (o1, once) = (unit.outcome, unit.margin);
    let (doubled, b) = span_meter_sample(1.0, 2.0);
    let (o2, twice) = (doubled.outcome, doubled.margin);
    a.expect("the unit-domain twin certifies");
    b.expect("the doubled-domain twin certifies");
    assert_eq!(o1, o2, "the twins must classify identically");
    assert!(
        (once - twice).abs() < 1e-15,
        "the same locus must answer the same length: {once:e} vs {twice:e}"
    );
    // The comparand that is NOT invariant: the bare rate, recovered
    // from the recorded length by the domain it was metered over.
    let (rate_once, rate_twice) = (once / 1.0, twice / 2.0);
    assert!(
        (rate_once / rate_twice - 2.0).abs() < 1e-12,
        "the bare rate must SPLIT these twins ({rate_once:e} vs {rate_twice:e}) — \
         otherwise this row proves nothing about the fold-in"
    );
}

/// **The weakening attack.** A carrier whose arc length is `3ε` — in
/// band at every ε — authored over a domain small enough that its
/// bare rate is decisively positive (`3ε / 1e-6`, ≥ 3e-6 at the
/// tightest supported ε). The rate-gated predicate certified this
/// span; the length-gated one escalates it, and the escalation names
/// the meter, not the span direction.
///
/// Posture, asserted not assumed: Escalated at every ε row, because
/// the fixture is sized in units of the run's own ε.
#[test]
fn a_sub_band_carrier_escalates_on_its_meter_not_its_span() {
    let eps = Tol::witness().get().eps;
    let (length, domain) = (3.0 * eps, 1e-6);
    let (sample, got) = span_meter_sample(length, domain);
    let (outcome, margin) = (sample.outcome, sample.margin);
    let b = band();
    // The bare rate — what the old comparand classified — is decisive.
    let rate = length / domain;
    assert!(
        rate > b.escalate(),
        "the attack only bites if the RATE clears the band: {rate:e} vs {:e}",
        b.escalate()
    );
    assert!(
        matches!(outcome, SampleOutcome::Indeterminate),
        "the true arc length {margin:e} lies inside Band {{ {:e}, {:e} }} and must \
         escalate — anything else is the weakening this fold-in closes: {outcome:?}",
        b.zero(),
        b.escalate()
    );
    match got {
        Err(CertifyError::Escalated { cause, .. }) => {
            assert_eq!(
                cause.predicate,
                Some(geom_brep::CertifyRead::NurbsSpanMeter.erased()),
                "the escalation must name the METER: {cause:?}"
            );
            assert!(
                !cause.margin.is_invalid(),
                "an in-band length is indeterminate, not invalid: {cause:?}"
            );
        }
        other => panic!(
            "a carrier shorter than the band must escalate on its meter, not \
             certify: {other:?}"
        ),
    }
}

/// The other half of "decides it correctly": the SAME tiny domain
/// with an honest length certifies. The gate refuses short carriers,
/// not short parametrizations.
#[test]
fn a_short_domain_with_an_honest_length_still_certifies() {
    let (sample, got) = span_meter_sample(1e-3, 1e-6);
    let (outcome, margin) = (sample.outcome, sample.margin);
    got.expect("a millimetre carrier over a 1e-6 knot domain certifies");
    assert!(
        matches!(outcome, SampleOutcome::Definite(Sign::Positive)),
        "a 1 mm carrier clears every supported band: {outcome:?}"
    );
    assert!(
        (margin - 1e-3).abs() < 1e-18,
        "margin {margin:e} is not the 1 mm arc length"
    );
}
