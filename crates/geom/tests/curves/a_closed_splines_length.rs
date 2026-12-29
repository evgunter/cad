//! **A closed spline's length bound is read in its own parameter**
//! (`geom::carrier_speed::length_hi` on a `Curve3::Periodic`): over a
//! stretch anywhere along the loop, either way round, it is no less than
//! the stretch's length and little more.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom/src/curves/periodic_nurbs.rs",
    "crates/geom/src/carrier_speed.rs",
];

use std::sync::Arc;

use geom::carrier_speed::length_hi;
use geom::{Curve3, PeriodicNurbs3};
use geom_core::scalar_map::Included as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real};

/// How far over the stretch's length the bound may read: the pieces'
/// speed sups, and at `Interval` a turn's two copies of one bracket.
const SLACK: f64 = 1.02;

/// A loop whose speed varies along it, on a period and a base knot that
/// are not 1 and 0, so that a parameter read against the wrong turn or
/// the wrong sense meets another speed or none.
fn loop_() -> PeriodicNurbs3<f64> {
    let n = 7;
    let (start, period) = (0.3, 0.7);
    let at = |i: u32| f64::from(i) / f64::from(n);
    let knots = (0..n).map(|i| start + period * at(i)).collect();
    let control = (0..n)
        .map(|i| {
            let a = core::f64::consts::TAU * at(i);
            let a = a + 0.4 * a.sin();
            Point3::new(
                2.0 * a.cos(),
                a.sin() + 0.3 * (2.0 * a).cos(),
                0.5 * (3.0 * a).sin(),
            )
        })
        .collect();
    PeriodicNurbs3::new(3, knots, control, period).unwrap()
}

/// The length of `n` chords along the stretch: below its length, and at
/// 400 by under a part in 10³.
fn chords(c: &Curve3<f64>, a: f64, b: f64, n: u32) -> f64 {
    let at = |i: u32| c.eval(a + (b - a) * f64::from(i) / f64::from(n));
    (0..n).map(|i| at(i).distance(at(i + 1))).sum()
}

/// Each stretch as turns from the base turn's start: inside the base
/// turn, across its end and across its start, past it on either side, a
/// whole turn, more than one, and one that starts turns away.
const STRETCHES: [(&str, f64, f64); 10] = [
    ("inside the base turn", 0.2, 0.55),
    ("the base turn", 0.0, 1.0),
    ("across the turn's end", 0.9, 1.15),
    ("across the turn's start", -0.2, 0.1),
    ("the turn past it", 1.3, 1.7),
    ("the turn before it", -0.8, -0.35),
    ("turns away", 7.4, 7.9),
    ("a whole turn from inside", 0.4, 1.4),
    ("a turn and a half back", -1.7, -0.2),
    ("many turns", -3.2, 5.45),
];

/// Every stretch of [`STRETCHES`] along `loop_`, at `f64` and `Interval`,
/// its bound no less than its chords and at most [`SLACK`] of them.
fn bounded(loop_: PeriodicNurbs3<f64>) {
    let mut wrong = Vec::new();
    let (start, _) = loop_.base_span();
    let period = loop_.period();
    let c = Curve3::Periodic(Arc::new(loop_));
    let ci = c.included::<Interval>();
    for (what, from, to) in STRETCHES {
        let (a, b) = (start + from * period, start + to * period);
        let length = chords(&c, a, b, 400);
        let point = Interval::from_f64;
        // A parameter known to a bracket: the bound holds at each end
        // of it.
        let wide = |t: f64| Interval::from_bounds(t - 1e-9, t + 1e-9);
        for (lane, bound) in [
            ("f64", length_hi(&c, a, b)),
            ("f64, ends exchanged", length_hi(&c, b, a)),
            ("Interval", length_hi(&ci, point(a), point(b)).hi()),
            (
                "Interval, bracketed ends",
                length_hi(&ci, wide(a), wide(b)).hi(),
            ),
        ] {
            if !(length * (1.0 - 1e-12) <= bound && bound <= SLACK * length) {
                wrong.push(format!("{what}, {lane}: {bound:.4} m bounds {length:.4} m"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

#[test]
fn a_closed_splines_length_is_bounded_wherever_its_stretch_lies() {
    bounded(loop_());
}

#[test]
fn a_loop_run_backs_length_is_bounded_wherever_its_stretch_lies() {
    bounded(loop_().reversed());
}

/// A bracket for an end that is wide beside the turn, and no parameter at
/// all: the bound holds at every member, the bracket's reading holds each
/// member's own to rounding (one astride a whole turn too), and poison
/// stays poison.
fn held(loop_: PeriodicNurbs3<f64>) {
    let (start, _) = loop_.base_span();
    let period = loop_.period();
    let c = Curve3::Periodic(Arc::new(loop_));
    let ci = c.included::<Interval>();
    for (a0, a1, b0, b1) in [
        (0.1, 0.4, 0.8, 1.9),
        (-0.3, 1.2, 1.3, 2.6),
        (0.2, 0.9, 0.5, 1.1),
        (0.0, 0.0, 0.9, 1.1),
        (0.3, 0.35, 3.2, 3.4),
    ] {
        let at = |x: f64| start + x * period;
        let bound = length_hi(
            &ci,
            Interval::from_bounds(at(a0), at(a1)),
            Interval::from_bounds(at(b0), at(b1)),
        );
        let part = |x: f64, y: f64, f: f64| x + (y - x) * f;
        for (f, g) in [
            (0.0, 0.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.3, 0.8),
            (0.7, 0.45),
        ] {
            let (a, b) = (part(a0, a1, f), part(b0, b1, g));
            let length = chords(&c, at(a), at(b), 60);
            let own = length_hi(&c, at(a), at(b));
            assert!(
                length <= bound.hi() && bound.lo() <= own + 1e-12 && own <= bound.hi() + 1e-12,
                "[{a}, {b}]: {length} bounded by {own}, its box by {bound:?}"
            );
        }
    }
    assert!(length_hi(&c, f64::NAN, start).is_nan());
    assert!(length_hi(&c, start, f64::INFINITY).is_nan());
}

#[test]
fn a_closed_splines_length_holds_over_a_bracket_and_reads_poison_as_poison() {
    held(loop_());
}

#[test]
fn a_loop_run_backs_length_holds_over_a_bracket_and_reads_poison_as_poison() {
    held(loop_().reversed());
}

/// A loop on a square's corners, on `knots` and `period`.
fn square(knots: Vec<f64>, period: f64) -> PeriodicNurbs3<f64> {
    let control = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    PeriodicNurbs3::new(3, knots, control, period).unwrap()
}

/// **What the base opening leaves between two turns is charged.** On a
/// base knot of 0.9 and a period of `2^53` the opening ends at `2^53`,
/// 0.9 short of a period, so a stretch of 3 across the turn's end is 0.9
/// short without the charge.
#[test]
fn the_seam_between_two_turns_is_charged() {
    let turn = 2f64.powi(53);
    let l = square(vec![0.9, turn / 4.0, turn / 2.0, turn * 0.75], turn);
    assert_eq!(l.base_span().1, turn, "the opening ends short of a period");
    let least = l.speed_lower_bound().get() * 3.0;
    let c = Curve3::Periodic(Arc::new(l));
    let ci = c.included::<Interval>();
    let (a, b) = (turn - 1.0, turn + 2.0);
    let boxed = length_hi(&ci, Interval::from_f64(a), Interval::from_f64(b)).hi();
    let own = length_hi(&c, a, b);
    assert!(least <= own && least <= boxed, "{least} by {own}, {boxed}");
}

/// **At `Interval` a stretch of ulps across a far turn's end is
/// bounded**: the rounding of the turn taken off is charged. At `f64`
/// such a stretch is not claimed.
#[test]
fn a_stretch_of_ulps_across_a_far_turns_end_is_bounded() {
    let (start, turn) = (0.3, 0.7);
    let l = square(vec![start, 0.45, 0.65, 0.8], turn);
    let slowest = l.speed_lower_bound().get();
    let c = Curve3::Periodic(Arc::new(l)).included::<Interval>();
    for k in 1..20 {
        let s = start + f64::from(k) * turn;
        for (a, b) in [
            (s.next_down().next_down(), s.next_up()),
            (s.next_down(), s),
            (s, s.next_up()),
        ] {
            let bound = length_hi(&c, Interval::from_f64(a), Interval::from_f64(b)).hi();
            assert!(
                slowest * (b - a) <= bound,
                "turn {k}: {bound} over [{a:?}, {b:?}]"
            );
        }
    }
}

/// A stretch over more turns than are summed reads poison, a bracket
/// wider than an `i32` counts included.
#[test]
fn a_stretch_over_too_many_turns_is_refused() {
    let l = square(vec![0.0, 0.25, 0.5, 0.75], 1.0);
    let c = Curve3::Periodic(Arc::new(l));
    assert!(length_hi(&c, 0.1, 30.1).is_finite());
    assert!(length_hi(&c, 0.1, 40.1).is_nan());
    let wide = Interval::from_bounds(-1.5e9, 1.5e9);
    let bound = length_hi(&c.included::<Interval>(), wide, Interval::from_f64(1.6e9));
    assert!(bound.hi().is_nan());
}
