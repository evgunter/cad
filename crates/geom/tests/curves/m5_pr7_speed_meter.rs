//! M5 PR 7: the **certified speed meter** a rung-3 carrier's span needs
//! (C12.3).
//!
//! Certification's check 2 states a span's length in metres by
//! multiplying its parameter extent by a per-carrier meter: `1` for a
//! line, the radius for a circle, the **minor** semi-axis for an
//! ellipse — each a conservative lower bound on `‖dP/dt‖`. Since PR 6710
//! `Body::split_edge`'s interiority reads the split point's chord
//! instead, and its children read this meter at check 2. A fitted SSI
//! carrier had no such meter and poisoned; this is it, and the rows
//! below pin the three things a consumer relies on: it is a genuine
//! lower bound, it is honest (non-positive, not optimistic) when the
//! curve gives it nothing to stand on, and it is TOTAL — a structural
//! violation poisons rather than inventing a scale.
//!
//! **A lower bound's loose direction is DOWNWARD**, and `speed >= m`
//! never sees it: a meter of 1e-300 satisfies every soundness clause
//! in this file forever. `the_meter_lower_bounds_the_real_speed` also
//! states how much the assembly may give away; the derivation of that
//! number, and the population it was measured against, are on the
//! method. The other rows here return `m / true_min` and use it for
//! scale-covariance rather than for tightness, which is a different
//! claim: **a ratio used for covariance bounds nothing.**
//!
//! **M7: rational carriers now state a real bound.** The original
//! third row asserted that a rational carrier poisons. It no longer
//! does: `speed_lower_bound` grew a second arm, a quotient-rule
//! assembly over the homogeneous control net (its derivation lives on
//! the method). The rows below re-derive that claim from scratch
//! rather than deleting it — real *and* sound on ordinary and
//! adversarial rational carriers, non-positive where the speed truly
//! collapses, poison where the structure is illegal, and one row that
//! states the conservative frontier out loud instead of hiding it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// `!(m > 0.0)` is deliberate everywhere below: the refusal rows accept
// EITHER a non-positive bound or poison, and `m <= 0.0` would let a NaN
// through as a pass. Same NaN-catching idiom as the kernel's own weight
// validation.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use geom::NurbsCurve3;
use geom_core::Point3;
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::spline::Knots;
use test_utils::tightness::Meter;

#[test]
fn the_meter_lower_bounds_the_real_speed() {
    // A gently curved cubic advancing steadily in +x.
    let pts: Vec<Point3<f64>> = (0..=40)
        .map(|i| {
            let t = f64::from(i) / 40.0;
            Point3::new(t, 0.15 * (t * 6.0).sin(), 0.05 * t * t)
        })
        .collect();
    let c = NurbsCurve3::<f64>::interpolate(&pts, 3).unwrap();
    let m = c.speed_lower_bound().get();
    assert!(
        m > 0.0,
        "a monotone carrier must have a positive meter: {m}"
    );
    let (mut lo, mut hi, mut t_lo) = (f64::INFINITY, 0.0f64, 0.0f64);
    for i in 0..=200 {
        let t = f64::from(i) / 200.0;
        let s = c.deriv(t).norm();
        if s < lo {
            lo = s;
            t_lo = t;
        }
        hi = hi.max(s);
    }
    // **What the floor proves and where it stops.** `interpolate`
    // parameterizes by chord length over [0, 1], so the MEAN speed is
    // the data polyline's length, which is at least the 1 m the curve
    // crosses in x. That argument does not reach the MINIMUM; what
    // carries the last step is that chord-length parameterization makes
    // the speed nearly constant, which this row measures rather than
    // assumes. So `1.0` is a derived floor for the mean and an
    // empirical one for the minimum, and it is stated as both.
    let variation = hi / lo;
    assert!(
        variation < 1.01,
        "the floor below leans on this carrier's speed being nearly constant \
         (chord-length parameterization), and it measures 1.00102 here; this run \
         has it varying by {variation} over [{lo}, {hi}], so the chord-length \
         premise no longer carries the floor"
    );
    // The ceiling, in the form a lower bound takes. The comparison
    // population is the INTEGRAL arm — this carrier is polynomial, so
    // the quotient-rule arm the rational rows below exercise is not
    // what is being measured, and its give-aways are not comparable.
    // Over the nineteen integral-arm carriers in this file and
    // `m8_14_long_turn_meter` the give-away runs 0.02% to 4.00%,
    // bottoming out at the helices (0.9600 of the true minimum) with
    // `arc_curl_6.0` next at 3.66%; this carrier gives away 0.61%. The
    // admitted 10% therefore sits 2.5x ABOVE the worst the arm actually
    // produces — the slack that keeps the guard off the legitimate
    // population, in the shape `mesh/tests/budget_meter.rs`'s
    // `RATIO_FLOOR` uses. (The rational rows below run 2.8% to 14.25%,
    // and `quintic_net([1.0, 0.5, 2.0, 0.5, 2.0, 1.0])` reaches 32.4%
    // — a different arm, and two of them are already inside the 10%
    // this row forbids, which is why they are not the population.)
    //
    // `1.0` is the give-away at which THIS meter has degenerated:
    // `speed_lower_bound` reports a non-positive metre-per-parameter
    // when it gives up (`a_rational_carrier_whose_speed_collapses_
    // still_refuses`), and a give-away of 1 puts the floor at zero,
    // which that answer already meets.
    Meter::new("gently curved cubic", m, lo)
        .truth_at_least(
            1.0,
            "this carrier crosses a full unit in x under chord-length \
             parameterization, so its speed cannot sit near zero",
        )
        .dominates_up_to(
            1e-12,
            &format!(
                "the meter and `deriv` are two evaluation paths for the same \
                 derivative at magnitudes near 1, so this is a rounding budget \
                 of about 4e3 ulps; the sampled minimum is at t = {t_lo}"
            ),
        )
        .gives_away_at_most(
            0.1,
            1.0,
            "the per-span hull is no longer tracking the true speed",
        );
}

#[test]
fn a_carrier_that_doubles_back_now_meters_its_speed() {
    // FLIPPED (M8-14, #222): this row used to assert a non-positive
    // meter, because "no single direction bounds this curve's velocity
    // from below" — which was true of the ARM (one global chord), not
    // of the curve: the meter's contract is SPEED, never injectivity,
    // and this loop's speed never drops. The integral arm now runs a
    // per-span scan joined with the global chord (derivation on
    // `speed_lower_bound`), so the honest answer is positive — and
    // still a genuine lower bound. The refusal this row really
    // guarded — a carrier whose speed COLLAPSES — is pinned in
    // `m8_14_long_turn_meter::a_genuine_cusp_still_refuses`.
    let pts: Vec<Point3<f64>> = (0..=40)
        .map(|i| {
            let t = f64::from(i) / 40.0;
            let a = std::f64::consts::TAU * t;
            Point3::new(a.cos(), a.sin(), 0.0)
        })
        .collect();
    let c = NurbsCurve3::<f64>::interpolate(&pts, 3).unwrap();
    let m = c.speed_lower_bound().get();
    assert!(
        m > 0.0,
        "a closed loop's speed never drops, so the per-span meter must be \
         positive, got {m}"
    );
    for i in 0..=400 {
        let t = f64::from(i) / 400.0;
        let s = c.deriv(t).norm();
        assert!(
            s >= m - 1e-12,
            "meter {m} exceeds the real speed {s} at t = {t}"
        );
    }
}

/// Both halves of the contract at once: the bound is REAL (strictly
/// positive) and SOUND (never above the densely sampled true minimum
/// speed). Returns `bound / true_min` — how much the conservative
/// assembly gives away.
fn assert_real_and_sound(name: &str, c: &NurbsCurve3<f64>) -> f64 {
    let m = c.speed_lower_bound().get();
    assert!(m > 0.0, "{name}: the rational meter must be real, got {m}");
    let mut lo = f64::INFINITY;
    for i in 0..=4000 {
        let t = f64::from(i) / 4000.0;
        let s = c.deriv(t).norm();
        assert!(
            s >= m - 1e-12,
            "{name}: meter {m} exceeds the real speed {s} at t = {t}"
        );
        if s < lo {
            lo = s;
        }
    }
    m / lo
}

/// An exact quarter circle of radius `r` — the plainest rational
/// carrier the kernel actually mints (an arc's weights are the arc,
/// not an artifact to be removed).
fn rational_arc(r: f64) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let w = 0.5f64.sqrt();
    NurbsCurve3::new(
        kv,
        vec![
            Point3::new(r, 0.0, 0.0),
            Point3::new(r, r, 0.0),
            Point3::new(0.0, r, 0.0),
        ],
        vec![1.0, w, 1.0],
    )
    .unwrap()
}

/// A shallow quadratic net whose middle weight is the dial.
fn weighted_net(w1: f64) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsCurve3::new(
        kv,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.5, 0.3, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        ],
        vec![1.0, w1, 1.0],
    )
    .unwrap()
}

/// A degree-5 single-span net; the weights are the dial.
fn quintic_net(weights: Vec<f64>) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        5,
    )
    .unwrap();
    NurbsCurve3::new(
        kv,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.2, 0.1, 0.0),
            Point3::new(0.4, -0.1, 0.05),
            Point3::new(0.6, 0.1, -0.05),
            Point3::new(0.8, -0.1, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        ],
        weights,
    )
    .unwrap()
}

#[test]
fn a_rational_carrier_states_a_real_lower_bound() {
    // FLIPPED from `a_rational_carrier_poisons_rather_than_claiming_a_
    // bound` (M5 PR 7 → M7). The convex-hull argument is still about
    // the control net of a NON-rational derivative, and a rational
    // curve's derivative is still not a convex combination of any net
    // — so the bound is no longer read off one. It is the quotient-rule
    // assembly documented at `speed_lower_bound`'s rational arm:
    // `C′ = (Ã′ − (C − c)·w′)/w` with `Ã = A − c·w`, every ingredient a
    // hull of HOMOGENEOUS coefficients over the span, divided by the
    // weight hull's MAXIMUM (a lower bound wants the largest
    // denominator, not the min-weight floor an upper bound wants).
    // The claim is the same one the integral arm makes, and it is
    // checked the same way: real, and never above the true speed.
    //
    // The exact curve the retired poison row used, first.
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.5, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    ];
    let c = NurbsCurve3::<f64>::new(kv, control, vec![1.0, 0.5, 1.0]).unwrap();
    assert_real_and_sound("the retired poison row", &c);

    // And the carrier the kernel actually mints, at two scales — the
    // meter is a rate, so the ratio must not move with the radius.
    let big = assert_real_and_sound("quarter circle r = 1", &rational_arc(1.0));
    let small = assert_real_and_sound("quarter circle r = 0.05", &rational_arc(0.05));
    assert!(
        (big - small).abs() < 1e-9,
        "the bound must be scale-covariant: {big} vs {small}"
    );
}

#[test]
fn the_rational_meter_survives_adversarial_weights() {
    // Extreme ratios (0.01 … 100 against unit end weights), a weight a
    // hair off the non-positive boundary, and higher degrees. Every
    // row states a real, sound bound.
    for w1 in [0.01, 0.1, 10.0, 100.0, 1e-6] {
        assert_real_and_sound(&format!("w1 = {w1}"), &weighted_net(w1));
    }

    // Degree 3, two spans, weights spanning 0.5 … 3.
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let c = NurbsCurve3::<f64>::new(
        kv,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.25, 0.2, 0.1),
            Point3::new(0.5, -0.1, 0.0),
            Point3::new(0.75, 0.2, -0.1),
            Point3::new(1.0, 0.0, 0.0),
        ],
        vec![1.0, 2.0, 0.5, 3.0, 1.0],
    )
    .unwrap();
    assert_real_and_sound("degree 3, two spans", &c);

    assert_real_and_sound("degree 5", &quintic_net(vec![1.0, 0.5, 2.0, 0.5, 2.0, 1.0]));

    // A high degree with alternating extreme weights, which the
    // piece assembly meters at every ratio tried.
    for (lo, hi) in [(0.01, 100.0), (0.001, 1000.0)] {
        assert_real_and_sound(
            &format!("degree 5, alternating {lo}/{hi} weights"),
            &quintic_net(vec![1.0, lo, hi, lo, hi, 1.0]),
        );
    }
}

#[test]
fn a_rational_carrier_whose_speed_collapses_still_refuses() {
    // The honest half of the flip — the rational analogue of
    // `a_carrier_that_doubles_back_reports_a_non_positive_meter`. Both
    // fixtures below have a GENUINE stationary point, and each proves
    // it in the row rather than asserting it in a comment: the sampled
    // minimum speed is required to collapse before the meter is asked
    // anything. No assembly may manufacture a positive
    // metre-per-parameter for a curve that stops, and the refusal
    // machinery (certification's `geom_brep::CertifyRead::NurbsSpanMeter`, which each split
    // child's span is read against) reads exactly this and escalates.
    //
    // 1. A cubic whose two legs are exactly ANTI-PARALLEL across a
    //    repeated interior control point. For a cubic the homogeneous
    //    velocity is `(1−t)²·A + t²·B` in the legs `A = P₁ − P₀` and
    //    `B = P₃ − P₂`, which vanishes exactly when `B ∝ −A` — here
    //    `B = −A/2`, so the curve genuinely stops (and the endpoints
    //    still differ, so this is not the turn-around case below).
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let stationary = NurbsCurve3::<f64>::new(
        kv,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.5, 0.5, 0.0),
        ],
        vec![1.0, 0.6, 2.0, 1.0],
    )
    .unwrap();

    // 2. The exact turn-around: a net whose ends coincide really does
    //    stop and reverse.
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let turn_around = NurbsCurve3::<f64>::new(
        kv,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.5, 1.0, 0.0),
            Point3::new(0.0, 0.0, 0.0),
        ],
        vec![1.0, 0.5, 1.0],
    )
    .unwrap();

    for (name, c) in [
        ("anti-parallel legs", &stationary),
        ("turn-around", &turn_around),
    ] {
        // The fixture must EARN the name: sample densely and require
        // the true minimum speed to have collapsed. A fixture that
        // merely turns sharply would refuse from hull conservatism,
        // which is a different property and has its own row.
        let mut lo = f64::INFINITY;
        for i in 0..=40_000 {
            let t = f64::from(i) / 40_000.0;
            let s = c.deriv(t).norm();
            if s < lo {
                lo = s;
            }
        }
        assert!(
            lo < 1e-4,
            "{name}: this row pins a GENUINE speed collapse, but the fixture's true \
             minimum speed is {lo} — re-derive the fixture or move it to the \
             conservatism row"
        );
        let m = c.speed_lower_bound().get();
        assert!(
            !(m > 0.0),
            "{name}: a carrier that stops has no positive speed bound, got {m}"
        );
    }
}

#[test]
fn the_conservative_frontier_is_stated_not_hidden() {
    // Where the assembly gives up while the CURVE IS FINE. The row
    // below refuses with a comfortably positive true minimum speed, so
    // what it pins is the schedules' conservatism, not a property of
    // the geometry — stated out loud so the frontier moves visibly if
    // `SPEED_PIECE_SPLITS` is ever
    // revisited. Refusing is always sound; it is only ever a usability
    // cost.
    let sharp_turn = {
        // A near-cusp: a repeated interior control point whose legs are
        // NOT anti-parallel, so the curve turns hard but never stops
        // (true minimum speed about 0.042; the same net with its last
        // point at y = 0.2, minimum about 0.086, meters).
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        NurbsCurve3::<f64>::new(
            kv,
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 0.1, 0.0),
            ],
            vec![1.0, 0.6, 2.0, 1.0],
        )
        .unwrap()
    };

    {
        let (name, c, floor) = ("near-cusp", &sharp_turn, 1e-2);
        let m = c.speed_lower_bound().get();
        assert!(
            !(m > 0.0),
            "the stated frontier moved — {name} now meters at {m}. Good news, but \
             re-derive this row (and the schedule constant it pins) rather than \
             deleting it."
        );
        // Sound even where it refuses, and the truth is positive — which
        // is exactly what makes this conservatism rather than collapse.
        let mut lo = f64::INFINITY;
        for i in 0..=4000 {
            let t = f64::from(i) / 4000.0;
            let s = c.deriv(t).norm();
            assert!(
                s >= m - 1e-12,
                "{name}: meter {m} exceeds the real speed {s}"
            );
            if s < lo {
                lo = s;
            }
        }
        assert!(
            lo > floor,
            "{name}: this row pins CONSERVATISM, so the curve must not actually stop \
             — true minimum speed {lo}"
        );
    }
}

/// The certified lane's own row: the `Interval` instantiation's meter
/// must BRACKET the `f64` one for the same carrier. The `f64` lane
/// computes the assembly with nearest rounding, so its answer is a
/// bound up to ~ulp; the interval lane is the one that carries the
/// enclosure, and containment is the property that makes the two
/// readings compatible rather than merely similar.
///
/// Adopted from R1's review probes for PR #306
/// (`kernel/span-review-probes`, `review_span_probe.rs`) — the review
/// noticed the rational arm had no interval-bracket row and wrote one.
#[test]
fn the_interval_meter_brackets_the_f64_meter() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let weights = vec![1.0, 0.05, 1.0];
    let cf = NurbsCurve3::<f64>::new(
        kv.clone(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.5, 0.3, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        ],
        weights.clone(),
    )
    .unwrap();
    let mf = cf.speed_lower_bound().get();
    assert!(mf > 0.0, "the spot carrier meters positively: {mf}");

    let pt = |x: f64, y: f64, z: f64| {
        Point3::new(
            Interval::from_bounds(x, x),
            Interval::from_bounds(y, y),
            Interval::from_bounds(z, z),
        )
    };
    let ci = NurbsCurve3::<Interval>::new(
        Knots::from(kv).fixture_at(geom_core::Real::from_f64),
        vec![pt(0.0, 0.0, 0.0), pt(0.5, 0.3, 0.0), pt(1.0, 0.0, 0.0)],
        weights
            .iter()
            .map(|w| Interval::from_bounds(*w, *w))
            .collect(),
    )
    .unwrap();
    let mi = ci.speed_lower_bound().get();
    assert!(
        mi.lo() <= mf && mf <= mi.hi(),
        "the interval meter [{}, {}] does not bracket the f64 meter {mf}",
        mi.lo(),
        mi.hi()
    );
}

/// **A carrier on non-dyadic knots meters at both scalars**: its `f64`
/// reading is real and under the sampled speed, and the `Interval`
/// reading is real and brackets it. That is all it shows: a meter that
/// took the knot difference as `T::from_f64(hi − lo)` reads this carrier
/// alike. The difference's own enclosure is held by
/// `knot_difference`'s exact row in `geom_core::spline::knots`.
#[test]
fn a_carrier_on_non_dyadic_knots_meters_at_both_scalars() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let knots = vec![0.0, 0.0, 0.0, 0.1, 0.7, 1.0, 1.0, 1.0];
    let ctl = [
        (0.0, 0.0, 0.0),
        (0.3, 0.4, 0.0),
        (0.9, 0.5, 0.1),
        (1.4, 0.1, 0.0),
        (2.0, 0.3, 0.0),
    ];
    let weights = vec![1.0, 0.3, 2.0, 0.6, 1.0];
    let kv = KnotVector::clamped(knots, 2).unwrap();
    let cf = NurbsCurve3::<f64>::new(
        kv.clone(),
        ctl.iter().map(|&(x, y, z)| Point3::new(x, y, z)).collect(),
        weights.clone(),
    )
    .unwrap();
    assert_real_and_sound("non-dyadic", &cf);
    let mf = cf.speed_lower_bound().get();
    let pt = |x: f64| Interval::from_bounds(x, x);
    let ci = NurbsCurve3::<Interval>::new(
        Knots::from(kv).fixture_at(geom_core::Real::from_f64),
        ctl.iter()
            .map(|&(x, y, z)| Point3::new(pt(x), pt(y), pt(z)))
            .collect(),
        weights.iter().map(|w| pt(*w)).collect(),
    )
    .unwrap();
    let mi = ci.speed_lower_bound().get();
    assert!(
        mi.lo() > 0.0 && mi.lo() <= mf && mf <= mi.hi(),
        "the interval meter [{}, {}] must be real and bracket the f64 meter {mf}",
        mi.lo(),
        mi.hi()
    );
}

#[test]
fn an_illegal_rational_carrier_is_still_poison() {
    // A non-positive weight breaks the convex-combination licence the
    // whole assembly stands on — every hull in it would be a lie. The
    // constructor refuses one outright, so the illegal net cannot even
    // be built, and the meter re-checks the same structure itself
    // rather than trusting that.
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.5, 0.3, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    ];
    assert!(NurbsCurve3::<f64>::new(kv, control, vec![1.0, -0.5, 1.0]).is_err());
}

/// **The recorded cost of the rational meter's one assembly.** A random
/// degree-2 rational net on which the retired refined-span scan read
/// 0.008833, 2.07× the piece assembly's 0.004256 — the worst of 12 000
/// random rational nets, none of which it flipped from refusal to a
/// positive answer (PR body: the measurement behind dropping it). The
/// pieces still give a sound positive meter here.
#[test]
fn a_degree_two_net_the_refined_scan_read_higher_still_meters() {
    let kv = KnotVector::clamped(
        vec![
            0.0,
            0.0,
            0.0,
            0.8765904702210048,
            2.0031049934219385,
            2.207242093548355,
            2.417476068503517,
            3.040458953263717,
            3.040458953263717,
            3.040458953263717,
        ],
        2,
    )
    .unwrap();
    let control = [
        (0.47042533060786207, 1.8368122137932459, 0.8471070191345498),
        (-0.2786359689427669, -1.1026781083948687, -1.362308809483579),
        (-0.13928010552090742, 1.4262453860626425, 0.9629405596731022),
        (-0.1900937229785984, 1.4543248093512102, 1.031269722454271),
        (-1.2556596330023742, 1.6476863440168557, -1.8518385988427881),
        (0.3243157925096418, -1.721451095336202, 0.5596239356538915),
        (-0.21717040994542858, 1.4076384529133108, 1.350528973580087),
    ];
    let c = NurbsCurve3::<f64>::new(
        kv,
        control
            .iter()
            .map(|&(x, y, z)| Point3::new(x, y, z))
            .collect(),
        vec![
            2.418682293830656,
            0.721487013986017,
            4.454650574995238,
            3.482305738782208,
            4.699800986831008,
            2.3774051196670034,
            1.5430068958036145,
        ],
    )
    .unwrap();
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let ci = c.included::<geom_core::Interval>();
    let (m, mi) = (c.speed_lower_bound().get(), ci.speed_lower_bound().get());
    // The least enclosure ceiling of the speed over a grid: at least the
    // true minimum, so a meter above it is unsound with certainty.
    let (lo, hi) = c.domain();
    let ceiling = (0..=4000)
        .map(|i| {
            let t = lo + (hi - lo) * f64::from(i) / 4000.0;
            ci.deriv(Interval::from_f64(t)).norm().hi()
        })
        .fold(f64::INFINITY, f64::min);
    assert!(
        (0.004_25..0.004_26).contains(&m)
            && mi.lo() > 0.0
            && mi.lo() <= m
            && m <= mi.hi()
            && m <= ceiling,
        "meter {m} / [{}, {}] (the pieces read 0.004256; the retired refined scan read \
         0.008833), speed ceiling {ceiling}",
        mi.lo(),
        mi.hi()
    );
}

/// **A rational carrier meters at every degree.** At degree 28 the
/// quotient's common degree `2p` is the last whose binomials an `f64`
/// holds, and at 29 they enter as enclosures: the same zigzag net
/// meters at each, the `f64` answer inside the `Interval` one, and the
/// bound below the least chord slope sampled off the curve.
#[test]
fn a_rational_carrier_meters_past_degree_28() {
    use geom_core::test_support::RawEnds as _;
    let net = |p: usize| {
        let knots: Vec<f64> = std::iter::repeat_n(0.0, p + 1)
            .chain(std::iter::repeat_n(1.0, p + 1))
            .collect();
        let control = (0..=p)
            .map(|i| Point3::new(i as f64, 0.1 * (i % 2) as f64, 0.0))
            .collect();
        let weights = (0..=p)
            .map(|i| if i % 2 == 0 { 1.0 } else { 1.5 })
            .collect();
        NurbsCurve3::<f64>::new(KnotVector::clamped(knots, p).unwrap(), control, weights).unwrap()
    };
    for p in [28, 29] {
        let c = net(p);
        let m = c.speed_lower_bound().get();
        let mi = c
            .included::<geom_core::Interval>()
            .speed_lower_bound()
            .get();
        let least = (0..400)
            .map(|i| {
                let (a, b) = (f64::from(i) / 400.0, f64::from(i + 1) / 400.0);
                c.eval(a).distance(c.eval(b)) * 400.0
            })
            .fold(f64::INFINITY, f64::min);
        assert!(0.0 < m && m <= least, "degree {p}: {m}, sampled {least}");
        assert!(mi.lo() <= m && m <= mi.hi(), "degree {p}: {m} and {mi:?}");
        assert!(mi.lo() > 0.0, "degree {p}: {mi:?}");
    }
}
