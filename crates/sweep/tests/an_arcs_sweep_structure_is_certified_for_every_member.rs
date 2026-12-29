//! **An arc's sweep structure is decided once, for every member (C6).**
//! The skin's arc conversion (`sweep::segment_curve`) reads its
//! structure off the sweep and the endpoints: that the sweep is not
//! zero, how many sub-arcs it takes (one reaches `(π/2)(1 + η)`,
//! η = 1/16), whether the arc ends where it starts, and that it is short
//! of a turn (an arc between two points) or one turn (an arc back to its
//! start). At a point scalar they are read off the values; at an
//! enclosure scalar they are certified over their brackets, and a
//! bracket that straddles a breakpoint refuses typed with its margin.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::test_support::RawEnds as _;
use geom_core::{Arc2, Interval, Point2, Real};
use sweep::{ArcSweepDecision, SegmentError, SketchSegment, segment_curve};

/// The arc of radius 1 about the origin from `(1, 0)` sweeping `sweep`,
/// between two points (`to_itself` false: its end is `(−1, 0)`, a
/// point apart from its start, whatever the sweep) or back to its start.
fn arc<T: Real>(sweep: T, to_itself: bool) -> SketchSegment<T> {
    let a = Point2::new(T::one(), T::zero());
    let b = if to_itself {
        a
    } else {
        Point2::new(-T::one(), T::zero())
    };
    SketchSegment::Arc {
        a,
        b,
        arc: Arc2 {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::one(),
            sweep,
        },
    }
}

fn sub_arcs(sweep: f64, to_itself: bool) -> usize {
    let c = segment_curve(arc(sweep, to_itself)).expect("the arc converts");
    (c.control().len() - 1) / 2
}

/// **`k·π/2` counts `k`, and η moves only what lies just past it.** At
/// `f64`: a quarter turn is one sub-arc, and so is a sweep 6% past it;
/// 7% past it is two; a half turn two, three quarters three, a full turn
/// four. Red where the ceiling is `π/2` itself (6% past a quarter would
/// count two) or where η is wider than it says.
#[test]
fn a_multiple_of_a_quarter_turn_counts_its_multiple() {
    for (sweep, to_itself, want) in [
        (FRAC_PI_2, false, 1),
        (FRAC_PI_2 * 1.06, false, 1),
        (FRAC_PI_2 * 1.07, false, 2),
        (PI, false, 2),
        (1.5 * PI, false, 3),
        (TAU, true, 4),
    ] {
        assert_eq!(sub_arcs(sweep, to_itself), want, "sweep {sweep}");
    }
}

fn undecided(got: Result<geom::NurbsCurve3<Interval>, SegmentError>, which: ArcSweepDecision) {
    match got {
        Err(SegmentError::ArcSweepUndecided { which: w, margin }) => {
            assert_eq!(w, which);
            let geom_core::ErrorTextReading::Enclosure { lo, hi } =
                margin.diagnostic_f64_for_error_text()
            else {
                panic!("an enclosure margin, got {margin:?}");
            };
            assert!(
                lo <= 0.0 && 0.0 <= hi,
                "{which:?}: margin [{lo}, {hi}] straddles"
            );
        }
        other => panic!(
            "{which:?}: expected the undecided refusal, got {:?}",
            other.map(|_| ())
        ),
    }
}

fn convert(lo: f64, hi: f64, to_itself: bool) -> Result<geom::NurbsCurve3<Interval>, SegmentError> {
    segment_curve(arc(Interval::from_bounds(lo, hi), to_itself))
}

/// **Each sweep decision refuses undecided over a straddling bracket,
/// with its margin.** At `Interval`: a sweep around the sub-arc
/// breakpoint `(π/2)(17/16)`; one from 0; one around a full turn between
/// two points; one around a half turn back to its start. A narrower box
/// clear of the count's breakpoint lifts that refusal, and the arc
/// converts to its one sub-arc. Red where any
/// of the four decisions is read off the value channel alone.
#[test]
fn a_sweep_decision_some_members_break_refuses_undecided_with_its_margin() {
    let q = FRAC_PI_2 * (17.0 / 16.0);
    undecided(
        convert(q * 0.99, q * 1.01, false),
        ArcSweepDecision::SubArcCount,
    );
    undecided(convert(-0.1, 0.2, false), ArcSweepDecision::NonZero);
    undecided(
        convert(TAU - 0.1, TAU + 0.1, false),
        ArcSweepDecision::TurnBetweenPoints,
    );
    undecided(
        convert(PI - 0.1, PI + 0.1, true),
        ArcSweepDecision::TurnToItself,
    );
    let lifted = convert(FRAC_PI_2 * 0.99, FRAC_PI_2 * 1.05, false);
    let lifted = lifted.expect("a narrower box lifts the count");
    assert_eq!(lifted.control().len(), 3, "one sub-arc");
}

/// **An arc at `Interval` holds its weight as an enclosure (C6).** Its
/// middle weight `cos(Δ/2)` is wider than a point from rounding alone at a
/// point sweep, and by the family over a box. Every member's curve, built
/// at `f64`, has its weight in it and its points in the enclosure's. Red
/// where the weight is one number, or is a member's.
#[test]
fn an_arc_at_interval_holds_every_members_weight() {
    for (lo, hi) in [(FRAC_PI_2, FRAC_PI_2), (1.2, 1.4)] {
        let held = convert(lo, hi, false).expect("the arc converts at Interval");
        let w = held.held_weights();
        assert!(held.point_weights().is_none(), "[{lo}, {hi}]: {w:?}");
        for sweep in [lo, 0.5 * (lo + hi), hi] {
            let member = segment_curve(arc(sweep, false)).expect("the member converts");
            let (weight, at) = (member.weights()[1], &w[1]);
            assert!(
                at.lo() <= weight && weight <= at.hi(),
                "sweep {sweep}: weight {weight} outside {at:?}"
            );
            for (q, p) in held.control().iter().zip(member.control()) {
                for (q, p) in [(q.x, p.x), (q.y, p.y)] {
                    assert!(
                        q.lo() <= p && p <= q.hi(),
                        "sweep {sweep}: {p} outside {q:?}"
                    );
                }
            }
        }
    }
}

/// **The turn checks read the true 2π's bracket, at both ends of the
/// one turn an arc back to its start may make.** At `Interval`:
/// - `T::tau()` itself between two points refuses undecided: the true
///   2π lies in its bracket, so some member is a full turn. Red where
///   the check reads `f64`'s `TAU` (below the true 2π, so the sweep
///   reads a turn or more, definite) or tests `hi` against the
///   bracket's top.
/// - A sweep around 3π back to its start refuses undecided: red where
///   only the half-turn side is checked.
/// - A sweep from `π`'s bracket's top back to its start refuses
///   undecided: the true π may be that top. Red where the half-turn
///   side compares against the bracket's bottom.
#[test]
fn the_turn_checks_read_the_true_turns_bracket_at_both_ends() {
    undecided(
        segment_curve(arc(Interval::tau(), false)),
        ArcSweepDecision::TurnBetweenPoints,
    );
    undecided(
        convert(3.0 * PI - 0.1, 3.0 * PI + 0.1, true),
        ArcSweepDecision::TurnToItself,
    );
    let pi_top = Interval::pi().hi();
    undecided(convert(pi_top, 3.3, true), ArcSweepDecision::TurnToItself);
}

/// **Whether an arc ends where it starts is decided for every member.**
/// At `Interval`: an arc from `(1, 0)` to an end whose box holds `(1, 0)`
/// and points apart from it refuses undecided, with the endpoints'
/// distance as its margin, rather than reading as an arc back to its
/// start (which a quarter turn is not, definite). The same end at a
/// point apart converts. Red where the branch is
/// read off `structure_positive` alone.
#[test]
fn whether_an_arc_ends_where_it_starts_is_decided_for_every_member() {
    let iv = Interval::from_bounds;
    let with_end = |b: Point2<Interval>| SketchSegment::Arc {
        a: Point2::new(Interval::one(), Interval::zero()),
        b,
        arc: Arc2 {
            centre: Point2::new(Interval::zero(), Interval::zero()),
            radius: Interval::one(),
            sweep: Interval::from_f64(FRAC_PI_2),
        },
    };
    match segment_curve(with_end(Point2::new(iv(0.9, 1.1), iv(-0.1, 0.1)))) {
        Err(SegmentError::ArcSweepUndecided {
            which: ArcSweepDecision::Endpoints,
            margin,
        }) => {
            let geom_core::ErrorTextReading::Enclosure { lo, hi } =
                margin.diagnostic_f64_for_error_text()
            else {
                panic!("an enclosure margin, got {margin:?}");
            };
            assert!(lo <= 0.0 && 0.0 < hi, "margin [{lo}, {hi}] reaches zero");
        }
        other => panic!("an end some members share: {:?}", other.map(|_| ())),
    }
    segment_curve(with_end(Point2::new(iv(0.0, 0.0), iv(1.0, 1.0))))
        .expect("an end apart from the start");
}

/// **A sweep some of whose members are unbounded leaves its count
/// undecided**, not degenerate: `[1, +∞]` has finite members. A sweep
/// with no finite member is degenerate for every one. Red where the
/// whole bracket reads degenerate for its top alone.
#[test]
fn a_sweep_unbounded_above_leaves_its_count_undecided() {
    match convert(1.0, f64::INFINITY, false) {
        Err(SegmentError::ArcSweepUndecided {
            which: ArcSweepDecision::SubArcCount,
            ..
        }) => {}
        other => panic!("[1, inf]: {:?}", other.map(|_| ())),
    }
    match convert(f64::INFINITY, f64::INFINITY, false) {
        Err(SegmentError::Degenerate { .. }) => {}
        other => panic!("[inf, inf]: {:?}", other.map(|_| ())),
    }
}

/// Sweeps that take three, five and six sub-arcs: one between two
/// points, two back to the start (short of and past the turn, each
/// nearer one turn than none or two). `(sweep, to_itself, sub-arcs)`.
const THIRDS_FIFTHS_SIXTHS: [(f64, bool, usize); 3] =
    [(4.5, false, 3), (1.2 * TAU, true, 5), (1.4 * TAU, true, 6)];

/// **The exact share moves no `f64` joint.** At `f64` the quotient
/// `(k + 1)/m` formed in the scalar is the correctly rounded quotient
/// the rounded share is, so the joint's control point is the arc's
/// point at the rounded share bit for bit. A no-movement pin: it holds
/// the `f64` build still under either spelling of the joint and cannot
/// tell them apart (the row below does, at `Sym`). Red if the joint
/// moves at `f64`.
#[test]
fn the_exact_share_moves_no_f64_joint() {
    for (sweep, to_itself, m) in THIRDS_FIFTHS_SIXTHS {
        let SketchSegment::Arc {
            a, arc: carrier, ..
        } = arc(sweep, to_itself)
        else {
            unreachable!("`arc` builds an arc")
        };
        let c = segment_curve(arc(sweep, to_itself)).expect("the arc converts");
        assert_eq!((c.control().len() - 1) / 2, m, "sweep {sweep}");
        for k in 0..m {
            #[allow(clippy::cast_precision_loss)] // k, m ≤ 6
            let want = carrier.point_from(a, (k + 1) as f64 / m as f64);
            let got = c.control()[2 * k + 2];
            assert_eq!(
                (got.x.to_bits(), got.y.to_bits()),
                (want.x.to_bits(), want.y.to_bits()),
                "sweep {sweep}, joint {k}"
            );
        }
    }
}

/// **At `Sym` a joint is the arc's point at the angle its neighbours
/// are built from.** The tangent points beside joint `k` stand at
/// `(k + ½)·Δ` and `(k + 1½)·Δ` with `Δ = θ/m`; the joint is the arc's
/// point at `(k + 1)·Δ` as a form, for a sweep `θ` that is a parameter,
/// so the difference from that point is the zero form and a theorem.
/// The control: the arc's point at the ROUNDED share `fl((k + 1)/m)` is
/// that point as a form only where the share is dyadic (`3/6`), and at
/// every other joint of three, five and six sub-arcs it is a point at
/// another angle, which no theorem equates.
#[test]
fn a_joint_is_the_arcs_point_at_its_neighbours_angle_at_sym() {
    use geom_core::k_stats::decide;
    use geom_core::predicate::{Band, Margin, Sign};
    use geom_core::sym::revalue::record;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Sym, SymBudget, Tol};
    type S = Sym<f64>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let band = Band::linear(Tol::witness()).expect("a witness band forms");
    // A margin the tier proves zero: decided `Zero` on its form alone.
    let theorem = |m: S| {
        let (sign, read) = record(|| {
            decide(
                geom_core::test_support::StandIn::Reading,
                Margin::of(m),
                band,
            )
        });
        sign == Ok(Sign::Zero) && read.last().is_some_and(|d| d.proven)
    };
    let dyadic = |num: usize, den: usize| {
        let gcd = (1..=num)
            .rev()
            .find(|g| num.is_multiple_of(*g) && den.is_multiple_of(*g));
        (den / gcd.expect("a positive numerator")).is_power_of_two()
    };
    for (sweep, to_itself, m) in THIRDS_FIFTHS_SIXTHS {
        let (rows, _) = with_session(budget, || {
            let theta = S::param(ParamSymbol::new(0x5a6), sweep);
            let SketchSegment::Arc {
                a, arc: carrier, ..
            } = arc(theta, to_itself)
            else {
                unreachable!("`arc` builds an arc")
            };
            let c = segment_curve(arc(theta, to_itself)).expect("the arc converts");
            assert_eq!((c.control().len() - 1) / 2, m, "sweep {sweep}");
            let delta = theta / S::integer(m);
            (0..m - 1)
                .map(|k| {
                    let turned = Arc2 {
                        sweep: delta * S::integer(k + 1),
                        ..carrier
                    };
                    let at = turned.point_from(a, S::one());
                    #[allow(clippy::cast_precision_loss)] // k, m ≤ 6
                    let rounded = carrier.point_from(a, S::from_f64((k + 1) as f64 / m as f64));
                    let got = c.control()[2 * k + 2];
                    (
                        theorem(got.x - at.x) && theorem(got.y - at.y),
                        theorem(rounded.x - at.x) && theorem(rounded.y - at.y),
                    )
                })
                .collect::<Vec<_>>()
        });
        for (k, (exact, rounded)) in rows.into_iter().enumerate() {
            assert!(exact, "sweep {sweep}: joint {k} is its neighbours' point");
            assert_eq!(
                rounded,
                dyadic(k + 1, m),
                "sweep {sweep}: joint {k} at the rounded share"
            );
        }
    }
}
