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
use geom_core::{Bounds, Interval, Point3, Real};

/// How far over the stretch's length the bound may read: the pieces'
/// speed sups, and at `Interval` a turn's two copies of one bracket.
const SLACK: f64 = 1.02;

/// A loop whose speed varies along it, on a period and a base knot that
/// are not 1 and 0, so that a parameter read against the wrong turn or
/// the wrong sense meets another speed or none.
fn loop_() -> PeriodicNurbs3<f64> {
    let n = 9;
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
    PeriodicNurbs3::new(knots, control, period).unwrap()
}

/// The length of the chords between 400 points of the stretch: below
/// its length, by under a part in 10³.
fn chords(c: &Curve3<f64>, a: f64, b: f64) -> f64 {
    let at = |i: u32| c.eval(a + (b - a) * f64::from(i) / 400.0);
    (0..400).map(|i| at(i).distance(at(i + 1))).sum()
}

/// Each stretch as turns from the base turn's start: inside the base
/// turn, across its end and across its start, past it on either side, a
/// whole turn, more than one, and one that starts turns away.
const STRETCHES: [(&str, f64, f64); 12] = [
    ("inside the base turn", 0.2, 0.55),
    ("the base turn", 0.0, 1.0),
    ("across the turn's end", 0.9, 1.15),
    ("across the turn's start", -0.2, 0.1),
    ("the turn past it", 1.3, 1.7),
    ("the turn before it", -0.8, -0.35),
    ("turns away", 7.4, 7.9),
    ("turns back", -6.6, -6.1),
    ("a whole turn from inside", 0.4, 1.4),
    ("a turn and a half", 0.3, 1.8),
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
        let length = chords(&c, a, b);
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
#[test]
fn a_closed_splines_length_holds_over_a_bracket_and_reads_poison_as_poison() {
    for c in [loop_(), loop_().reversed()] {
        let (start, _) = c.base_span();
        let period = c.period();
        let c = Curve3::Periodic(Arc::new(c));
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
            for (a, b) in [(a0, b0), (a0, b1), (a1, b0), (a1, b1)] {
                let length = chords(&c, at(a), at(b));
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
}
