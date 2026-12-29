//! Point projection acceptance (M5 PR 4 spec §b, C2.1): closed-form
//! foot points on known loci, the D9 determinism pin, the typed
//! refusal, and the REQUIRED planted fixture — a mis-seeded Newton
//! that converges to the wrong branch of a closed curve, its carried
//! distance FAILING the consumer's band, which is exactly how a bad
//! projection cannot launder a bad cache.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::num::NonZeroUsize;
use geom::{NurbsCurve2, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3};

const SQRT2_2: f64 = core::f64::consts::FRAC_1_SQRT_2;
const RADIUS: f64 = 2.5;

fn center() -> Point3<f64> {
    Point3::new(-0.5, 4.0, 1.25)
}

/// The §7.3 full circle in the xy-plane about `center()` (radius 2.5):
/// the wrong-branch fixture wants a closed curve with an unambiguous
/// antipode, so the frame is axis-aligned on purpose.
fn nurbs_circle() -> NurbsCurve3<f64> {
    let c = center();
    let p = |cx: f64, cy: f64| Point3::new(c.x + RADIUS * cx, c.y + RADIUS * cy, c.z);
    let control = vec![
        p(1.0, 0.0),
        p(1.0, 1.0),
        p(0.0, 1.0),
        p(-1.0, 1.0),
        p(-1.0, 0.0),
        p(-1.0, -1.0),
        p(0.0, -1.0),
        p(1.0, -1.0),
        p(1.0, 0.0),
    ];
    let weights = vec![1.0, SQRT2_2, 1.0, SQRT2_2, 1.0, SQRT2_2, 1.0, SQRT2_2, 1.0];
    let knots = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    NurbsCurve3::new(knots, control, weights).unwrap()
}

/// A quarter arc (first 90° of the circle): the open-curve fixture for
/// the domain-end clamp.
fn quarter_arc() -> NurbsCurve3<f64> {
    let c = center();
    let p = |cx: f64, cy: f64| Point3::new(c.x + RADIUS * cx, c.y + RADIUS * cy, c.z);
    let control = vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
    let weights = vec![1.0, SQRT2_2, 1.0];
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsCurve3::new(knots, control, weights).unwrap()
}

#[test]
fn projection_onto_a_circle_matches_the_closed_form() {
    let curve = nurbs_circle();
    let c = center();
    // Points inside and outside, at a few angles away from seams.
    for (dx, dy, off) in [
        (1.0f64, 0.5, 1.5),
        (-0.7, 0.9, 0.75),
        (0.3, -1.1, 3.0),
        (-1.0, -0.2, 0.4),
    ] {
        let n = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = (dx / n, dy / n);
        let p = Point3::new(c.x + ux * off, c.y + uy * off, c.z);
        let proj = curve.project(p).best.unwrap();
        // Closed form: distance = |off − R|, foot = c + û·R.
        assert!(
            (proj.distance - (off - RADIUS).abs()).abs() < 1e-9,
            "distance {} vs {}",
            proj.distance,
            (off - RADIUS).abs()
        );
        let foot_expect = Point3::new(c.x + ux * RADIUS, c.y + uy * RADIUS, c.z);
        assert!(proj.foot.distance(foot_expect) < 1e-8);
        // The best iterate of an interior foot is stationary.
        let (_, d1, _) = curve.ders(proj.t);
        let orthogonality = d1.dot(proj.foot - p).abs();
        assert!(
            orthogonality <= 1e-11 * d1.norm() * proj.distance.max(1e-30),
            "orthogonality {orthogonality} at t = {}",
            proj.t
        );
    }
}

#[test]
fn projection_onto_a_line_is_exact_and_2d_rides_the_same_machinery() {
    // Degree-1 line x ∈ [0, 4] on y = 1: foot of (1.5, 3) is (1.5, 1).
    let knots = KnotVector::clamped(vec![0.0, 0.0, 4.0, 4.0], 1).unwrap();
    let control = vec![Point2::new(0.0, 1.0), Point2::new(4.0, 1.0)];
    let curve = NurbsCurve2::new(knots, control, vec![1.0, 1.0]).unwrap();
    let proj = curve.project(Point2::new(1.5, 3.0)).best.unwrap();
    assert!((proj.distance - 2.0).abs() < 1e-12);
    assert!((proj.foot.x - 1.5).abs() < 1e-12 && (proj.foot.y - 1.0).abs() < 1e-12);
}

#[test]
fn projection_is_deterministic_bit_for_bit() {
    let curve = nurbs_circle();
    let p = Point3::new(1.7, 2.9, 1.25);
    let (ra, rb) = (curve.project(p), curve.project(p));
    let (a, b) = (ra.best.unwrap(), rb.best.unwrap());
    assert_eq!(a.t.to_bits(), b.t.to_bits());
    assert_eq!(a.distance.to_bits(), b.distance.to_bits());
    assert_eq!((ra.stop, ra.iterations), (rb.stop, rb.iterations));
}

/// THE planted wrong-branch fixture (spec §b, required): a
/// deliberately mis-seeded Newton on the closed circle converges to
/// the ANTIPODAL stationary point — orthogonality is satisfied there
/// (it is a genuine stationary point of the distance), so the value
/// that fails the consumer's band is the carried DISTANCE. The honest
/// default seeding finds the near branch; the foot parameter alone,
/// stripped of its distance, could not tell the two apart — carrying
/// it is C2.1's whole point.
#[test]
fn planted_wrong_branch_fixture_fails_the_band_through_the_carried_distance() {
    let curve = nurbs_circle();
    let c = center();
    // P just outside the circle near θ = 0 (t ≈ 0): true distance 0.5.
    let p = Point3::new(c.x + RADIUS + 0.5, c.y, c.z);
    let honest = curve.project(p).best.unwrap();
    assert!((honest.distance - 0.5).abs() < 1e-9);

    // Mis-seed at the antipode (t = 0.5, θ = π): Newton stays on the
    // far branch — a stationary point, so it CONVERGES, with a tiny
    // orthogonality residual and a distance of 2R + 0.5.
    let wrong = curve.project_from_seed(p, 0.5).best.unwrap();
    assert!(
        (wrong.distance - (2.0 * RADIUS + 0.5)).abs() < 1e-9,
        "wrong-branch distance {}",
        wrong.distance
    );

    // The consumer's band (say ε = 1e-3 on the nearness residual vs
    // the expected 0.5 offset): the honest projection passes, the
    // wrong-branch one FAILS — the bad projection cannot launder.
    let band = 1e-3;
    assert!((honest.distance - 0.5).abs() <= band);
    assert!((wrong.distance - 0.5).abs() > band);
}

#[test]
fn poisoned_input_is_a_typed_refusal_never_a_foot_point() {
    let curve = nurbs_circle();
    let p = Point3::new(f64::NAN, 0.0, 0.0);
    let run = curve.project(p);
    assert!(run.best.is_none(), "poison holds no best iterate: {run:?}");
}

/// **The form is the home's, by name.** `geom::bracket_mid` is
/// `lo + ½(hi − lo)` and not `geom::mid_param`'s `½(lo + hi)`: at an
/// infinite point the first is NaN, which
/// `an_overflowing_residual_refuses_rather_than_reporting_an_infinite_foot`
/// reads as projection's refusal, and the second is that infinity.
#[test]
fn bracket_mid_is_nan_at_an_infinite_point_where_mid_param_is_not() {
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        assert!(geom::bracket_mid((x, x)).is_nan(), "bracket_mid({x}, {x})");
        assert_eq!(geom::mid_param(x, x), x, "mid_param({x}, {x})");
    }
}

/// An **overflowing residual refuses**, and the inputs that produce
/// one are all finite.
///
/// `NurbsCurve3::new` validates counts and weight positivity, never
/// coordinate magnitude, so a control net at 1e200 is a legal curve
/// reachable through the public door. Its squared distance to a point
/// at the origin overflows to `+∞`, and the Newton loop reads that
/// residual through `crate::projection_policy::mid`, which reads its
/// bracket through [`geom::bracket_mid`] — `x + ½(x − x)`, which is NaN
/// at `±∞`. A NaN distance is never held, so the run hands back no
/// iterate instead of a foot at infinite distance.
///
/// That is the intended posture (an overflowed residual is not an
/// honest answer) and it is a **behaviour change** against the
/// `f64`-only form this lift replaced, which returned
/// `Ok { distance: inf }`. This row exists so the change cannot
/// silently revert: `mid` is what makes it happen, and nothing else in
/// the suite reaches an overflowing residual.
#[test]
fn an_overflowing_residual_refuses_rather_than_reporting_an_infinite_foot() {
    let huge = 1.0e200;
    let control = vec![
        Point3::new(huge, huge, huge),
        Point3::new(2.0 * huge, huge, huge),
    ];
    let curve = NurbsCurve3::new(
        KnotVector::unit_segment(NonZeroUsize::MIN),
        control,
        vec![1.0, 1.0],
    )
    .expect("a degree-1 segment with unit weights is a valid curve");

    // Finite inputs throughout: the curve's own coordinates and the
    // query point are all representable.
    assert!(
        curve
            .control()
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
    );
    let p = Point3::new(0.0, 0.0, 0.0);
    assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());

    // The residual itself is what overflows.
    let d = curve.eval(0.0) - p;
    assert!(d.dot(d).is_infinite(), "the fixture must overflow");

    let run = curve.project(p);
    assert!(
        run.best.is_none(),
        "an overflowed residual holds no best iterate: {run:?}"
    );
}

/// The foot is a function of the query point only through the selected
/// parameter, which a numerical search produced: at `Sym<f64>`, with
/// the query point's `x` a parameter, the foot and its distance carry
/// that parameter as an unknown and so re-value to no claim at all,
/// never to the foot of the stale parameter. The interior query takes
/// an interior run and the one past the end a clamped one.
///
/// The carrier is built inside the session: `revalue` answers `None`
/// for a node the session never interned, so a carrier built outside it
/// would pass this row on any code. The control (a point of the same
/// carrier at a constant parameter re-values to a number) holds that.
#[test]
fn a_selected_parameter_enters_the_foot_as_an_unknown() {
    use geom_core::sym::revalue::revalue;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Real, Sym, SymBudget};
    type S = Sym<f64>;
    let c = center();
    let shift = ParamSymbol::new(1);
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for (label, (bx, by)) in [
        ("interior foot", (3.0 * SQRT2_2, 3.0 * SQRT2_2)),
        ("clamped end", (-3.0, 3.0)),
    ] {
        let ((control, revalued), _) = with_session(budget, || {
            let arc = quarter_arc().fixture_at(S::from_f64);
            let p = Point3::new(
                S::from_f64(c.x + bx) + S::param(shift, 0.0),
                S::from_f64(c.y + by),
                S::from_f64(c.z),
            );
            let proj = arc.project(p).best.unwrap();
            let at = |_: ParamSymbol| Some(0.25);
            (
                revalue(arc.eval(S::from_f64(0.5)).x.node(), &at),
                (
                    revalue(proj.foot.x.node(), &at),
                    revalue(proj.distance.node(), &at),
                ),
            )
        });
        assert!(
            control.is_some(),
            "{label}: the carrier's own nodes re-value, so a None below is the parameter's"
        );
        assert_eq!(
            revalued,
            (None, None),
            "{label}: the foot and its distance re-value through an unknown, not a constant parameter"
        );
    }
}

/// The `Opaque` unknowns the profiled sessions minted.
fn opaques(profile: &geom_core::sym::profile::SymProfile) -> u64 {
    profile.opaque_ids.iter().map(|s| s.len() as u64).sum()
}

/// The seeding sweep's samples are places the code chose
/// (`Real::from_place`), so the session profile counts no unknown for
/// them. Red if a sample enters as a value found by iteration does.
#[test]
fn the_seed_sweep_mints_no_unknown() {
    use geom_core::sym::profile::{start_profile, take_profile};
    use geom_core::sym::with_session;
    use geom_core::{Real, Sym, SymBudget};
    type S = Sym<f64>;
    let c = center();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    start_profile();
    let _ = with_session(budget, || {
        let arc = quarter_arc().fixture_at(S::from_f64);
        arc.project_seed(Point3::new(
            S::from_f64(c.x + 3.0),
            S::from_f64(c.y + 3.0),
            S::from_f64(c.z),
        ))
    });
    let profile = take_profile();
    assert_eq!(
        opaques(&profile),
        0,
        "a sweep sample is a place, not an unknown"
    );
}

/// Each Newton pass mints one unknown for its jet, and the best iterate one
/// more where it is read at the end: its jet on the translated net and its
/// point on the curve are read at one place. Red if the two are read at an
/// unknown each, which would part the foot from the residual it is read by.
#[test]
fn the_newton_jets_mint_one_unknown_each() {
    use geom_core::sym::profile::{start_profile, take_profile};
    use geom_core::sym::with_session;
    use geom_core::{Real, Sym, SymBudget};
    type S = Sym<f64>;
    let c = center();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    start_profile();
    let (steps, _) = with_session(budget, || {
        let arc = quarter_arc().fixture_at(S::from_f64);
        let q = Point3::new(
            S::from_f64(c.x + 3.0),
            S::from_f64(c.y + 1.0),
            S::from_f64(c.z),
        );
        arc.project_from_seed(q, 0.6).iterations
    });
    assert!(steps > 0, "the fixture takes a Newton step");
    assert_eq!(
        opaques(&take_profile()),
        steps as u64 + 1,
        "one unknown a pass and one for the best iterate"
    );
}

/// **A view's ends move with the span it is asked over.** A view of a
/// periodic loop over a span that moves with a parameter, whole turns off
/// the base turn, holds the ends asked for: at another value of the
/// parameter each re-values to where that span ends. Red where an end is
/// stated at the number its value was: a constant, or an unknown that
/// re-values to nothing.
#[test]
fn a_views_ends_move_with_the_span_it_is_asked_over() {
    use geom_core::sym::revalue::revalue;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Real, Sym, SymBudget};
    type S = Sym<f64>;
    let points: Vec<Point3<f64>> = (0..9)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 9.0;
            Point3::new(
                3.0 * Real::cos(a),
                2.0 * Real::sin(a),
                0.2 * Real::sin(2.0 * a),
            )
        })
        .collect();
    let shift = ParamSymbol::new(1);
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let ((asked, ends), _) = with_session(budget, || {
        let fit = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        let lap = geom::Curve3::Periodic(std::sync::Arc::new(fit.fixture_at(S::from_f64)));
        let at = |x: f64| S::from_f64(x) + S::param(shift, 0.0);
        let view = lap.clamped_net((at(5.4), at(5.7))).unwrap().unwrap();
        let (a, b) = view.knot_values().domain();
        let other = |_: ParamSymbol| Some(0.25);
        (
            [5.4, 5.7].map(|x| revalue(at(x).node(), &other)),
            [revalue(a.node(), &other), revalue(b.node(), &other)],
        )
    });
    assert_eq!(asked, [Some(5.65), Some(5.95)], "the span moves");
    assert_eq!(ends, asked, "the view's ends are the span's");
}
