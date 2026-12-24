//! **A sphere meridian span past the winding bound refuses at the
//! parse** (issue 1601). Certification bounds every edge's stored
//! span `0 < Δt ≤ τ` (`geom_brep::IntervalSpan::Winding`, banded at the linear
//! band with the carrier radius as the lever), and the closed form's
//! pole fold rests on that bound: its membership test has an empty
//! zero set only while the span is at most a period. A span the
//! certified world cannot produce is not a datum the closed form may
//! answer, so the sphere parse re-decides the bound per meridian arc
//! as `geom_brep::MeridianRead::SpanWinding` — the same margin, the same band,
//! the same lever as certification — and refuses typed, on every
//! consumer. The doors (the shape and branch doors) refuse under that
//! name as `SpanUncertified`; the flux lane and the material sign, which
//! read the sphere's loops and ask the bound of every arc at the arc's
//! own radius, refuse under `geom_brep::SphereFaceRead::ArcSpanWinding` as
//! `SphereLoop` — a meridian's radius is the sphere's, so the margin is
//! the same number under either name.
//!
//! Every offset below is derived from the run's own `Band`, never from
//! an ε literal: this file is on CI's `eps ∈ {default, 1e-6, 1e-12}`
//! matrix and runs on the interval lane.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom::Surface;
use geom_brep::props::{
    LoopEdge, PropsError, boundary_material_sign, curved_face, require_iso_rectangle,
    require_one_chart_branch,
};
use geom_core::Tol;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};

const PI: f64 = core::f64::consts::PI;
const TAU: f64 = core::f64::consts::TAU;
/// The sphere under every row: R = 10 mm about +Z at the origin.
const RS: f64 = 0.010;
/// The winding decide the doors refuse under.
const NAME: geom_brep::MeridianRead = geom_brep::MeridianRead::SpanWinding;
/// The forward decide the doors refuse under.
const FORWARD: geom_brep::MeridianRead = geom_brep::MeridianRead::SpanForward;
/// The winding decide the flux lane and the material sign refuse under.
const ARC_NAME: geom_brep::SphereFaceRead = geom_brep::SphereFaceRead::ArcSpanWinding;
/// The forward decide the flux lane and the material sign refuse under.
const ARC_FORWARD: geom_brep::SphereFaceRead = geom_brep::SphereFaceRead::ArcSpanForward;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn f<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
fn sphere<T: Real>() -> Surface<T> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(f(0.0), f(0.0), f(0.0)),
            Vec3::new(f(0.0), f(0.0), f(1.0)),
            Vec3::new(f(1.0), f(0.0), f(0.0)),
        ),
        radius: geom::Radius::fixture_at(RS, geom_core::Tol::witness()),
    }
}
/// The meridian great circle at azimuth `u`; its parameter is the
/// latitude on the `u` side, so `t = π/2` is the north pole.
fn great<T: Real>(u: f64, t0: f64, t1: f64, a: u32, b: u32) -> LoopEdge<T> {
    let carrier = Curve3::circle(
        Point3::new(f(0.0), f(0.0), f(0.0)),
        Vec3::new(f(u.sin()), f(-u.cos()), f(0.0)),
        geom_core::Size::fixture(f(RS)),
        Vec3::new(f(u.cos()), f(u.sin()), f(0.0)),
    );
    let (lo, hi, forward) = if t0 < t1 {
        (t0, t1, true)
    } else {
        (t1, t0, false)
    };
    LoopEdge::hand_built(carrier, f(lo), f(hi), forward, a, b)
}
/// The meridian great circle at azimuth 0 with `t0` and `t1` stored
/// VERBATIM — no sorting — so a reversed span is stated as such.
fn great_raw(t0: f64, t1: f64, a: u32, b: u32) -> LoopEdge<f64> {
    let carrier = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(RS),
        Vec3::new(1.0, 0.0, 0.0),
    );
    LoopEdge::hand_built(carrier, t0, t1, true, a, b)
}
/// A rimless pair on one great circle: the arc `[t0, t0 + dt]` and
/// the complementary arc back to `t0 + 4π`, so the two spans sum to
/// two periods. Its two arcs are one great circle run twice, which the
/// flux lane and the material sign refuse at the junctions' cusp premise
/// once every span is admitted ([`is_admitted_then_one_curve`]).
fn pair<T: Real>(t0: f64, dt: f64) -> Vec<LoopEdge<T>> {
    vec![
        great(0.0, t0, t0 + dt, 0, 1),
        great(0.0, t0 + dt, t0 + 4.0 * PI, 1, 0),
    ]
}
/// A span past the bound whose north pole is δ inside it — the shape
/// MESH-11's review measured folding short on 36 of 400 spans.
fn saturated<T: Real>(delta: f64) -> Vec<LoopEdge<T>> {
    pair(PI / 2.0 - delta, TAU + 2.0 * delta)
}
fn is_winding_refusal<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> bool {
    matches!(r, Err(PropsError::SpanUncertified { what }) if *what == NAME.key())
        || matches!(r, Err(PropsError::SphereLoop { what }) if *what == ARC_NAME.key())
}
fn is_forward_refusal<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> bool {
    matches!(r, Err(PropsError::SpanUncertified { what }) if *what == FORWARD.key())
        || matches!(r, Err(PropsError::SphereLoop { what }) if *what == ARC_FORWARD.key())
}
/// **The pair passed every span decide and was refused at its junctions**
/// (`geom_brep::SphereFaceRead::LoopCusp`): its two arcs are one great circle run
/// twice, a census Zero, read after every arc's span. A span the parse
/// admits reads as this refusal; one it refuses or escalates reads as
/// that first.
fn is_admitted_then_one_curve<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> bool {
    matches!(r, Err(PropsError::SphereLoop { what }) if *what == geom_brep::SphereFaceRead::LoopCusp.key())
        || matches!(
            r,
            Err(PropsError::Escalated { cause, .. })
                if cause.predicate == Some(geom_brep::SphereFaceRead::LoopCusp.erased())
        )
}
fn is_winding_escalation<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> bool {
    matches!(
        r,
        Err(PropsError::Escalated { cause, .. })
            if cause.predicate == Some(NAME.erased()) || cause.predicate == Some(ARC_NAME.erased())
    )
}

// ---------------------------------------------------------------------
// One bound, every consumer
// ---------------------------------------------------------------------

/// **The flux lane.** CERT-1's `3π + π` pair used to measure `2πR²`
/// through a clamp whose zero set was not empty; a 3π span is not an
/// arc certification produces and the closed form now refuses it by
/// the bound's own name rather than answering over an uncertified
/// premise.
#[test]
fn the_flux_lane_refuses_a_span_past_the_winding_bound() {
    let r = curved_face(
        &sphere::<f64>(),
        &pair::<f64>(0.0, 3.0 * PI),
        geom_brep::FaceSense::ALONG,
        band(),
    );
    assert!(is_winding_refusal(&r), "{r:?}");
}

/// **The material sign** shares the parse and refuses before it can
/// answer `Unencoded` for the rimless pair.
#[test]
fn the_material_sign_refuses_a_span_past_the_winding_bound() {
    let r = boundary_material_sign(&sphere::<f64>(), &pair::<f64>(0.0, 3.0 * PI), band());
    assert!(is_winding_refusal(&r), "{r:?}");
}

/// **The shape door** shares the parse too: a rimless band is a chart
/// rectangle, but not one stated over a span no edge may carry.
#[test]
fn the_shape_door_refuses_a_span_past_the_winding_bound() {
    let r = require_iso_rectangle(&sphere::<f64>(), &pair::<f64>(0.0, 3.0 * PI), band());
    assert!(is_winding_refusal(&r), "{r:?}");
}

/// **The branch door** does not run the parse; it decides the span
/// itself, before the pole test, so the refusal it reports is the
/// bound's and not `NotOneChartBranch` for a pole the span happens to
/// contain twice.
#[test]
fn the_branch_door_refuses_a_span_past_the_winding_bound() {
    let r = require_one_chart_branch(&sphere::<f64>(), &pair::<f64>(0.0, 3.0 * PI), band());
    assert!(is_winding_refusal(&r), "{r:?}");
}

/// **The 36-of-400 class, closed by refusal on every span**, not by
/// folding it right: each `2π + 2δ` span of the review's sweep refuses
/// under the one name at the flux lane and at the branch door.
#[test]
fn every_saturated_span_of_the_review_sweep_refuses() {
    let bd = band();
    let mut n = 0;
    for k in 1..=400 {
        let delta = 0.001 * f64::from(k) + 1e-7 * f64::from(k * k);
        if delta >= 1.0 {
            break;
        }
        n += 1;
        let edges = saturated::<f64>(delta);
        let fc = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, bd);
        let door = require_one_chart_branch(&sphere::<f64>(), &edges, bd);
        assert!(is_winding_refusal(&fc), "δ = {delta}: flux lane {fc:?}");
        assert!(
            is_winding_refusal(&door),
            "δ = {delta}: branch door {door:?}"
        );
    }
    assert!(n >= 400, "the sweep must cover the review's 400 spans");
}

/// **The forward half of the bound, at every consumer.** Certification
/// bounds a span from below too (`geom_brep::IntervalSpan::Forward`: `Δt`
/// definitely positive, else `IntervalNotForward`), and a decide on
/// the headroom `τ − Δt` alone cannot see a REVERSED span — stored
/// `[3π, 0]` has headroom `τ + 3π`, definitely `Positive`, and would
/// reach the fold with `dt = −3π`, which answers half the hemisphere
/// pair. The parse decides `Δt` itself, metered at the sphere radius,
/// under `geom_brep::MeridianRead::SpanForward`, and every consumer refuses
/// under that one name — the multi-wrap reversed span and a short one
/// (`[π/2, 0]`, within a period in magnitude) alike.
#[test]
fn a_reversed_span_refuses_at_every_consumer() {
    let bd = band();
    let multi_wrap = vec![
        great_raw(3.0 * PI, 0.0, 0, 1),
        great_raw(3.0 * PI, 4.0 * PI, 1, 0),
    ];
    let short = vec![
        great_raw(PI / 2.0, 0.0, 0, 1),
        great_raw(PI / 2.0, TAU, 1, 0),
    ];
    for (label, edges) in [("[3π, 0]", &multi_wrap), ("[π/2, 0]", &short)] {
        let fc = curved_face(&sphere::<f64>(), edges, geom_brep::FaceSense::ALONG, bd);
        assert!(is_forward_refusal(&fc), "{label}: flux lane {fc:?}");
        let ms = boundary_material_sign(&sphere::<f64>(), edges, bd);
        assert!(is_forward_refusal(&ms), "{label}: material sign {ms:?}");
        let sd = require_iso_rectangle(&sphere::<f64>(), edges, bd);
        assert!(is_forward_refusal(&sd), "{label}: shape door {sd:?}");
        let door = require_one_chart_branch(&sphere::<f64>(), edges, bd);
        assert!(is_forward_refusal(&door), "{label}: branch door {door:?}");
    }
}

// ---------------------------------------------------------------------
// The band: certification's own
// ---------------------------------------------------------------------

/// **The bound is decided at certification's band, with certification's
/// dispositions.** `geom_brep::IntervalSpan::Winding` passes `Zero` and
/// `Positive` headroom and escalates the indeterminate band, so a
/// certified edge's span exceeds τ by at most `zero/R` radians; this
/// decide admits exactly what certification admits, escalates where it
/// escalates, and refuses where it refuses — a span the certified world
/// hands the parse is never refused here, and a span it never hands
/// over never gets an answer.
///
/// The admitted rungs are also the row the helper's doc owes: a span
/// inside the coincidence band above τ REACHES the pole arithmetic
/// (and then the junctions' cusp premise, which refuses the pair as one
/// circle run twice) — the membership edge cosine is within `(zero/2R)²/2` of its half-turn
/// value on such a span, which can reclassify only a pole within
/// `zero/2R` of the span's endpoint, whose margin is in-band on both
/// dispositions.
#[test]
fn the_span_decide_admits_and_refuses_at_certifications_band() {
    let bd = band();
    let t0 = 0.3;
    let admitted = [0.0, 0.5 * bd.zero() / RS, 0.99 * bd.zero() / RS];
    for eta in admitted {
        let edges = pair::<f64>(t0, TAU + eta);
        let fc = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, bd);
        assert!(
            is_admitted_then_one_curve(&fc),
            "τ + {eta:e}: the flux lane admits the span: {fc:?}"
        );
        assert_eq!(
            require_iso_rectangle(&sphere::<f64>(), &edges, bd),
            Ok(()),
            "τ + {eta:e}: a rimless band is a chart rectangle"
        );
        let ms = boundary_material_sign(&sphere::<f64>(), &edges, bd);
        assert!(
            is_admitted_then_one_curve(&ms),
            "τ + {eta:e}: the material sign admits the span: {ms:?}"
        );
        // The span is admitted; what the branch door then refuses is
        // the ARC, for the pole the full turn contains — its own
        // question, its own name.
        assert!(
            matches!(
                require_one_chart_branch(&sphere::<f64>(), &edges, bd),
                Err(PropsError::NotOneChartBranch { edge: 0, .. })
            ),
            "τ + {eta:e}: the span is admitted and the pole test runs"
        );
    }
    let mid = 0.5 * (bd.zero() + bd.escalate()) / RS;
    for eta in [1.01 * bd.zero() / RS, mid, 0.99 * bd.escalate() / RS] {
        let edges = pair::<f64>(t0, TAU + eta);
        let fc = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, bd);
        let door = require_one_chart_branch(&sphere::<f64>(), &edges, bd);
        assert!(is_winding_escalation(&fc), "τ + {eta:e}: flux lane {fc:?}");
        assert!(
            is_winding_escalation(&door),
            "τ + {eta:e}: branch door {door:?}"
        );
    }
    for eta in [1.01 * bd.escalate() / RS, 20.0 * bd.escalate() / RS] {
        let edges = pair::<f64>(t0, TAU + eta);
        let fc = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, bd);
        let door = require_one_chart_branch(&sphere::<f64>(), &edges, bd);
        assert!(is_winding_refusal(&fc), "τ + {eta:e}: flux lane {fc:?}");
        assert!(
            is_winding_refusal(&door),
            "τ + {eta:e}: branch door {door:?}"
        );
    }
}

/// **A full-period rim passes the bound.** The flux lane decides the
/// span bound on every arc, rims included (Gauss–Bonnet integrates each
/// span), and a full-period rim — the scaffolding shape every revolve
/// mints — sits AT the bound, which certification admits: the zone two
/// such rims bound, as two loops, measures `2πR²·(sin v₁ − sin v₀)`.
/// The shape door decides it on meridians alone, and admits the rim.
#[test]
fn a_full_period_rim_passes_the_span_bound() {
    let bd = band();
    let rim = |v: f64, t0: f64, t1: f64, forward: bool| {
        LoopEdge::hand_built(
            Curve3::circle(
                Point3::new(0.0, 0.0, RS * v.sin()),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(RS * v.cos()),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            t0,
            t1,
            forward,
            0,
            0,
        )
    };
    let (low, high) = (rim(0.0, 0.0, TAU, true), rim(0.3, 0.0, TAU, false));
    assert_eq!(
        require_iso_rectangle(&sphere::<f64>(), core::slice::from_ref(&low), bd),
        Ok(())
    );
    let loops: [&[LoopEdge<f64>]; 2] = [core::slice::from_ref(&low), core::slice::from_ref(&high)];
    let fc = geom_brep::props::curved_face_loops(
        &sphere::<f64>(),
        &loops,
        geom_brep::FaceSense::ALONG,
        bd,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let exact = TAU * RS * RS * 0.3f64.sin();
    let rel = (fc.area - exact).abs() / exact;
    assert!(rel < 1e-12, "zone area {:e} != {exact:e}", fc.area);
}

// ---------------------------------------------------------------------
// The instrument: certification's own arithmetic beside the parse's
// ---------------------------------------------------------------------

/// A consumer's disposition of one span, read by the decide's name.
#[derive(Debug, PartialEq, Clone)]
enum Disp {
    Admit,
    Escalate,
    Refuse,
    Other(String),
}
fn disp<V: core::fmt::Debug>(r: &Result<V, PropsError>) -> Disp {
    match r {
        Ok(_) => Disp::Admit,
        r if is_admitted_then_one_curve(r) => Disp::Admit,
        Err(PropsError::Escalated { cause, .. })
            if cause.predicate == Some(NAME.erased())
                || cause.predicate == Some(ARC_NAME.erased()) =>
        {
            Disp::Escalate
        }
        Err(PropsError::SpanUncertified { what }) if *what == NAME.key() => Disp::Refuse,
        Err(PropsError::SphereLoop { what }) if *what == ARC_NAME.key() => Disp::Refuse,
        Err(e) => Disp::Other(format!("{e:?}")),
    }
}
/// Certification's own winding decide on the same `(t0, t1)` —
/// `certify.rs`'s check 2 on a circle carrier, its arithmetic
/// verbatim: headroom `(τ − Δt)·r`, `Zero | Positive` admit.
fn certification_disp<T: Decide>(t0: T, t1: T, radius: T, bd: Band) -> Disp {
    let headroom = Margin::metered(T::tau() - (t1 - t0), geom_core::InfSpeed::new(radius));
    match decide(geom_brep::IntervalSpan::Winding, headroom, bd) {
        Ok(Sign::Positive | Sign::Zero) => Disp::Admit,
        Ok(Sign::Negative) => Disp::Refuse,
        Err(_) => Disp::Escalate,
    }
}

/// **The parse's decide IS certification's, rung by rung.** The four
/// consumers against `certify.rs`'s own arithmetic on the same
/// `(t0, t1)`, on a ladder dense around both band edges — the eight
/// `±k·ulp(τ)` rungs on either side of `zero/R` and of `escalate/R`,
/// where a re-spelling of the margin (`τ − (t1 − t0)` against
/// `τ − Δt` with `Δt` formed first) could round to a different sign —
/// at three anchors. Certification decides every edge of the loop, so
/// the expected disposition is the first edge's unless it admits, then
/// the complement's; the branch door answers edge 0's ARC
/// (`NotOneChartBranch`) once the span is admitted, its own question.
fn ladder_against_certification<T: Decide>() {
    let bd = band();
    let z = bd.zero() / RS;
    let e = bd.escalate() / RS;
    let ulp = f64::EPSILON * TAU;
    let mut etas = vec![0.0, 0.5 * z, 0.9 * z, 0.99 * z, 0.999 * z, z];
    for k in 1..=8 {
        let k = f64::from(k);
        etas.extend([z - k * ulp, z + k * ulp, e - k * ulp, e + k * ulp]);
    }
    etas.extend([
        1.001 * z,
        1.01 * z,
        0.5 * (z + e),
        0.99 * e,
        e,
        1.01 * e,
        10.0 * e,
        PI,
    ]);
    let mut mismatches = Vec::new();
    for &eta in &etas {
        for &t0 in &[0.0, 0.3, 1.7] {
            let edges = pair::<T>(t0, TAU + eta);
            let first = certification_disp(edges[0].t0, edges[0].t1, f::<T>(RS), bd);
            let want = if first == Disp::Admit {
                certification_disp(edges[1].t0, edges[1].t1, f::<T>(RS), bd)
            } else {
                first.clone()
            };
            let got = [
                disp(&curved_face(
                    &sphere::<T>(),
                    &edges,
                    geom_brep::FaceSense::ALONG,
                    bd,
                )),
                disp(&boundary_material_sign(&sphere::<T>(), &edges, bd)),
                disp(&require_iso_rectangle(&sphere::<T>(), &edges, bd)),
                disp(&require_one_chart_branch(&sphere::<T>(), &edges, bd)),
            ];
            for (i, g) in got.iter().enumerate() {
                let same = match g {
                    Disp::Other(s) => {
                        i == 3 && s.contains("NotOneChartBranch") && first == Disp::Admit
                    }
                    g => *g == want,
                };
                if !same {
                    mismatches.push(format!(
                        "t0={t0} eta/z={:.6}: certification {want:?}, consumer {i} {g:?}",
                        eta / z
                    ));
                }
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} spans × 3 anchors × 4 consumers:\n{}",
        etas.len(),
        mismatches.join("\n")
    );
}

#[test]
fn the_parse_decide_matches_certifications_arithmetic_rung_by_rung() {
    ladder_against_certification::<f64>();
}

#[test]
fn the_parse_decide_matches_certifications_arithmetic_at_the_interval_scalar() {
    ladder_against_certification::<geom_core::Interval>();
}

/// **On an admitted span every pole folds.** Spans `τ + {0.5, 0.99}·zero/R`,
/// inside the coincidence band above τ, the only overrun the parse
/// admits, with the north pole placed at the span's start, its end, the
/// direction antipodal to its midpoint, across `±1.5·zero/2R` of the
/// start and far inside: the span test reads every direction in a span
/// past τ (the gap's half-chord is negative), so the pole folds wherever
/// it is. The span is one great-circle arc closing on itself, a loop of
/// one arc with no junction for the cusp premise to read, so the flux
/// lane reaches the fold and measures the hemisphere it bounds; and the
/// branch door's answer is its own (the arc contains a pole). A pair of
/// arcs on one circle refuses at its junctions before any pole is folded
/// ([`is_admitted_then_one_curve`]), so it would not reach the fold.
#[test]
fn an_admitted_span_folds_every_pole() {
    let bd = band();
    let z = bd.zero() / RS;
    let exact = 2.0 * PI * RS * RS;
    for eta in [0.5 * z, 0.99 * z] {
        let places = [
            ("antipode", eta / 2.0),
            ("t0", 0.0),
            ("t1", eta),
            ("0.25z", 0.25 * z),
            ("0.5z", 0.5 * z),
            ("0.75z", 0.75 * z),
            ("1.5z", 1.5 * z),
            ("-0.5z", -0.5 * z),
            ("-1.5z", -1.5 * z),
            ("far", 1.0),
        ];
        for (label, s) in places {
            let t0 = PI / 2.0 - s;
            let edges = [great::<f64>(0.0, t0, t0 + TAU + eta, 0, 0)];
            let fc = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, bd)
                .unwrap_or_else(|e| panic!("eta/z={:.2} pole@{label}: {e:?}", eta / z));
            let rel = (fc.area - exact).abs() / exact;
            assert!(
                rel < 1e-12,
                "eta/z={:.2} pole@{label}: area rel {rel:e}",
                eta / z
            );
            let door = require_one_chart_branch(&sphere::<f64>(), &edges, bd);
            assert!(
                matches!(door, Err(PropsError::NotOneChartBranch { .. })),
                "eta/z={:.2} pole@{label}: {door:?}",
                eta / z
            );
        }
    }
}

/// **The interval lane decides the same way.** The margin is
/// `(τ − Δt)·R`, an enclosure of rounding width on any admitted span,
/// so the three dispositions land where the `f64` rows land: the 3π
/// pair refuses at every consumer, a span inside the coincidence band
/// above τ is admitted, and the indeterminate band escalates.
#[test]
fn the_span_decide_holds_at_the_interval_scalar() {
    use geom_core::Interval;
    let bd = band();
    let three_pi = pair::<Interval>(0.0, 3.0 * PI);
    let fc = curved_face(
        &sphere::<Interval>(),
        &three_pi,
        geom_brep::FaceSense::ALONG,
        bd,
    );
    assert!(is_winding_refusal(&fc), "{fc:?}");
    let ms = boundary_material_sign(&sphere::<Interval>(), &three_pi, bd);
    assert!(is_winding_refusal(&ms), "{ms:?}");
    let sd = require_iso_rectangle(&sphere::<Interval>(), &three_pi, bd);
    assert!(is_winding_refusal(&sd), "{sd:?}");
    let door = require_one_chart_branch(&sphere::<Interval>(), &three_pi, bd);
    assert!(is_winding_refusal(&door), "{door:?}");

    let inside = pair::<Interval>(0.3, TAU + 0.5 * bd.zero() / RS);
    let fc = curved_face(
        &sphere::<Interval>(),
        &inside,
        geom_brep::FaceSense::ALONG,
        bd,
    );
    assert!(
        is_admitted_then_one_curve(&fc),
        "a span inside the coincidence band above τ is admitted at interval: {fc:?}"
    );
    assert_eq!(
        require_iso_rectangle(&sphere::<Interval>(), &inside, bd),
        Ok(())
    );
    // The same span as one arc closing on itself has no junction for the
    // cusp premise, so the flux lane folds its poles and measures it.
    let one = [great::<Interval>(
        0.0,
        0.3,
        0.3 + TAU + 0.5 * bd.zero() / RS,
        0,
        0,
    )];
    let fc = curved_face(&sphere::<Interval>(), &one, geom_brep::FaceSense::ALONG, bd);
    assert!(
        fc.is_ok(),
        "a span inside the coincidence band above τ is measured at interval: {fc:?}"
    );

    let mid = pair::<Interval>(0.3, TAU + 0.5 * (bd.zero() + bd.escalate()) / RS);
    let fc = curved_face(&sphere::<Interval>(), &mid, geom_brep::FaceSense::ALONG, bd);
    assert!(is_winding_escalation(&fc), "{fc:?}");
}
