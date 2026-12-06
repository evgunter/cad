//! **What a joint of a lift is, and where its runs break**
//! ([`Lift::joint`], [`JointKind`], [`Lift::runs`]): a run goes on only
//! across a joint in a run, two images of one line running one way off
//! the singular set; it breaks at a corner, a reversal, a joint on the
//! singular set, an image that holds no line, and where no image arrives
//! (an open run's first row, the closure of a loop that winds). A harmonic
//! image with a constant channel holds a line, so its corners meet. The
//! whole joint's enclosure holds its point and both images' own values.
//! The loops are stated ([`Lift::stated_for_tests`]) over a span whose
//! ends are computed, so at `Interval` an image's own end has width.
#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]

use core::f64::consts::{FRAC_PI_2, PI};

use super::{JointKind, Lift, LiftedRow, SingularJoints};
use crate::joint::{Deck, Winding};
use geom_brep::{Channel, Pcurve};
use geom_core::{Bounds, Decide, Interval, Point2, Real};

/// A span neither of whose ends is a literal: `(0.1 + 0.2, 1.2 + 1)`.
fn span<T: Real>() -> (T, T) {
    (
        T::from_f64(0.1) + T::from_f64(0.2),
        T::from_f64(1.2) + T::one(),
    )
}

/// The row `v` from `u0` to `u1` over `span`, an iso image.
fn row<T: Decide>(v: f64, (u0, u1): (f64, f64)) -> LiftedRow<T> {
    let f = T::from_f64;
    LiftedRow::stated_for_tests(Pcurve::iso_row(f(v), (f(u0), f(u1)), span()), span(), true)
}

/// The column `u` from `v0` to `v1` over `span`, an iso image.
fn column<T: Decide>(u: f64, (v0, v1): (f64, f64)) -> LiftedRow<T> {
    let f = T::from_f64;
    LiftedRow::stated_for_tests(
        Pcurve::iso_column(f(u), (f(v0), f(v1)), span()),
        span(),
        true,
    )
}

/// A harmonic image: `u` as `held` or moving, `v` likewise.
fn harmonic<T: Decide>(u: Channel<T>, v: Channel<T>) -> LiftedRow<T> {
    LiftedRow::stated_for_tests(Pcurve::Harmonic { u, v }, span(), true)
}

/// A free channel `c + l·t`.
fn slide<T: Real>(c: f64, l: f64) -> Channel<T> {
    Channel::Free {
        c: T::from_f64(c),
        a: T::zero(),
        b: T::zero(),
        l: T::from_f64(l),
    }
}

/// A loop that closes in its chart.
fn closed() -> Option<Winding> {
    Some(Winding {
        deck: Deck::IDENTITY,
    })
}

/// No joint on a singular set.
fn off(n: usize) -> SingularJoints {
    SingularJoints::stated_for_tests(vec![false; n])
}

/// Each run's rows, in chain order.
fn runs<T: Decide>(lift: &Lift<T>, singular: &SingularJoints) -> Vec<Vec<usize>> {
    lift.runs(singular)
        .unwrap()
        .into_iter()
        .map(|run| run.members.into_iter().map(|(i, _)| i).collect())
        .collect()
}

/// Each joint's kind, in chain order.
fn kinds<T: Decide>(lift: &Lift<T>, singular: &SingularJoints) -> Vec<JointKind> {
    (0..lift.rows().len())
        .map(|i| lift.joint(i, singular).kind)
        .collect()
}

/// **Two meridians meeting at a pole are two runs**, even where they run
/// one way: a meridian down to the south pole, and the one the loop
/// leaves along straight on, across the pole onto the twin sheet, its `u`
/// half a turn on and its `v` still falling. Both hold `u` and run one
/// way, so only the joint's incidence tells them apart. And the lune's
/// two meridians, down to the pole and up from it, are two runs too.
///
/// Red under `Lift::runs` joining across the singular set ("straight
/// through the pole").
#[test]
fn two_meridians_meeting_at_a_pole_are_two_runs() {
    fn at<T: Decide>(scalar: &str) {
        let pole = SingularJoints::stated_for_tests(vec![false, true]);
        let straight = Lift::stated_for_tests(
            vec![
                column::<T>(PI, (1.0, -FRAC_PI_2)),
                column::<T>(2.0 * PI, (-FRAC_PI_2, -2.0)),
            ],
            None,
        );
        assert_eq!(
            (kinds(&straight, &pole), runs(&straight, &pole)),
            (
                vec![JointKind::Unjoined, JointKind::Singular],
                vec![vec![0], vec![1]]
            ),
            "{scalar}: straight through the pole is two runs"
        );
        let lune = Lift::stated_for_tests(
            vec![
                column::<T>(PI, (1.0, -FRAC_PI_2)),
                column::<T>(1.5 * PI, (-FRAC_PI_2, 1.0)),
                row::<T>(1.0, (1.5 * PI, PI)),
            ],
            closed(),
        );
        let at_pole = SingularJoints::stated_for_tests(vec![false, true, false]);
        assert_eq!(
            (kinds(&lune, &at_pole), runs(&lune, &at_pole)),
            (
                vec![JointKind::Corner, JointKind::Singular, JointKind::Corner],
                vec![vec![0], vec![1], vec![2]]
            ),
            "{scalar}: a lune is three runs"
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

/// **Two rows of one line running opposite ways are two runs**, and two
/// running one way are one: `v = 0` from `0` to `1`, then back to `0.5`,
/// then on to `0.75`.
///
/// Red under `Lift::runs` joining across a reversal ("back").
#[test]
fn two_rows_running_opposite_ways_are_two_runs() {
    fn at<T: Decide>(scalar: &str) {
        let lift = Lift::stated_for_tests(
            vec![
                row::<T>(0.0, (0.0, 1.0)),
                row::<T>(0.0, (1.0, 0.5)),
                row::<T>(0.0, (0.5, 0.25)),
                column::<T>(0.25, (0.0, 1.0)),
            ],
            None,
        );
        assert_eq!(
            (kinds(&lift, &off(4)), runs(&lift, &off(4))),
            (
                vec![
                    JointKind::Unjoined,
                    JointKind::Reverses,
                    JointKind::InRun,
                    JointKind::Corner
                ],
                vec![vec![0], vec![1, 2], vec![3]]
            ),
            "{scalar}: back along the line is a second run, on along it the same"
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

/// **A loop that winds a period joins no run at its closure**: its last
/// row and its first hold `v = 0` a period apart and run one way, but
/// the chain has no joint between them in the chart. The same rows on a
/// loop that closes are one run across the closure.
///
/// Red under `Lift::runs` joining the last run and the first wherever
/// the loop is whole ("winds").
#[test]
fn a_loop_that_winds_joins_no_run_at_its_closure() {
    fn at<T: Decide>(scalar: &str) {
        let rows = || {
            vec![
                row::<T>(0.0, (0.0, 1.0)),
                column::<T>(1.0, (0.0, 1.0)),
                row::<T>(1.0, (1.0, 2.0)),
                column::<T>(2.0, (1.0, 0.0)),
                row::<T>(0.0, (2.0, 2.0 * PI)),
            ]
        };
        let winds = Lift::stated_for_tests(
            rows(),
            Some(Winding {
                deck: Deck {
                    u: 1,
                    v: 0,
                    twin: false,
                },
            }),
        );
        assert_eq!(
            (kinds(&winds, &off(5))[0], runs(&winds, &off(5)).len()),
            (JointKind::Unjoined, 5),
            "{scalar}: a loop that winds is five runs"
        );
        let closes = Lift::stated_for_tests(rows(), closed());
        assert_eq!(
            runs(&closes, &off(5)),
            vec![vec![4, 0], vec![1], vec![2], vec![3]],
            "{scalar}: a loop that closes joins its last run and its first"
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

/// **A harmonic image with a constant channel holds a line, so where a
/// harmonic row meets a harmonic column the joint is a corner at the meet
/// of their held values**: a cylinder chart's rectangle, its rows rims
/// (`v` constant, `u` an angle winding once) and its columns rulings (`u`
/// an angle of no windings, `v` sliding), over a span whose ends are
/// computed, so no image's own end is the meet's bits.
///
/// Red under `Pcurve::coordinate_line` reading iso images alone ("a corner").
#[test]
fn a_harmonic_row_meets_a_harmonic_column_at_the_meet() {
    fn at<T: Decide>(scalar: &str) {
        let f = T::from_f64;
        let turn = |phase: f64, winding: i32| Channel::Angle {
            phase: f(phase),
            winding,
        };
        // Rows at v = 0 and v = 1; columns at u = 0.5 and u = 0.5 + Δ.
        let rim = |v: f64, winding: i32| harmonic::<T>(turn(0.5, winding), Channel::constant(f(v)));
        let ruling = |u: f64, l: f64| harmonic::<T>(Channel::fixed_angle(f(u)), slide(0.0, l));
        let lift = Lift::stated_for_tests(
            vec![
                rim(0.0, 1),
                ruling(0.5 + 1.9, 1.0 / 2.0),
                rim(1.0, -1),
                ruling(0.5, -1.0 / 2.0),
            ],
            closed(),
        );
        let singular = off(4);
        assert_eq!(
            kinds(&lift, &singular),
            vec![JointKind::Corner; 4],
            "{scalar}: every joint is a corner"
        );
        let meet = lift.joint(1, &singular).point;
        let want = Point2::new(f(0.5 + 1.9), f(0.0));
        assert!(
            meet.x.same_value(want.x) && meet.y.same_value(want.y),
            "{scalar}: the corner is the meet of the column's u and the row's v: {meet:?}"
        );
        assert_eq!(
            runs(&lift, &singular),
            vec![vec![0], vec![1], vec![2], vec![3]],
            "{scalar}: four sides"
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

/// **The whole joint's enclosure holds its point and both images' own
/// values, and is the point where the three are one**: at the cut of a
/// row whose two pieces' maps round apart, the enclosure holds the
/// arriving piece's exit as well as the entering one's entry; at a corner
/// of exact rows over the literal span `(0, 1)`, all three are the
/// corner's bits and so is the enclosure.
///
/// Red under an enclosure that drops a point ("holds the arriving").
#[test]
fn a_joints_enclosure_holds_its_point_and_both_values() {
    let contains = |e: Point2<Interval>, p: Point2<Interval>| {
        e.x.lo() <= p.x.lo() && p.x.hi() <= e.x.hi() && e.y.lo() <= p.y.lo() && p.y.hi() <= e.y.hi()
    };
    let lift = Lift::stated_for_tests(
        vec![
            row::<Interval>(0.0, (0.0, 1.0 / 3.0)),
            row::<Interval>(0.0, (1.0 / 3.0 + 1e-15, 1.0)),
            column::<Interval>(1.0, (0.0, 1.0)),
        ],
        None,
    );
    let singular = off(3);
    let cut = lift.joint(1, &singular);
    assert_eq!(cut.kind, JointKind::InRun, "a cut");
    let e = cut.enclosure();
    for (what, p) in [
        ("point", cut.point),
        ("entering", cut.entering),
        ("arriving", cut.arriving.unwrap()),
    ] {
        assert!(
            contains(e, p),
            "the cut's enclosure holds the {what}: {e:?} {p:?}"
        );
    }
    let exact = |pcurve: Pcurve<Interval>| {
        LiftedRow::stated_for_tests(pcurve, (Interval::zero(), Interval::one()), true)
    };
    let i = Interval::from_f64;
    let square = Lift::stated_for_tests(
        vec![
            exact(Pcurve::iso_row(i(0.0), (i(0.0), i(1.0)), (i(0.0), i(1.0)))),
            exact(Pcurve::iso_column(
                i(1.0),
                (i(0.0), i(1.0)),
                (i(0.0), i(1.0)),
            )),
        ],
        None,
    );
    let corner = square.joint(1, &off(2));
    assert_eq!(corner.kind, JointKind::Corner);
    let bits = |p: Point2<Interval>| [p.x.lo(), p.x.hi(), p.y.lo(), p.y.hi()].map(f64::to_bits);
    assert_eq!(
        [
            bits(corner.enclosure()),
            bits(corner.entering),
            bits(corner.arriving.unwrap())
        ],
        [bits(corner.point); 3],
        "where the three are one, the enclosure is the point"
    );
}

// ---------------------------------------------------------------------
// REVIEW PROBES (not for merging).

#[test]
fn review_probe_small_loops() {
    fn at<T: Decide>(scalar: &str) {
        let one = Lift::stated_for_tests(vec![row::<T>(0.0, (0.0, 1.0))], closed());
        eprintln!(
            "REVIEW {scalar} one image, closed: kinds {:?} runs {:?}",
            kinds(&one, &off(1)),
            runs(&one, &off(1))
        );
        let one_open = Lift::stated_for_tests(vec![row::<T>(0.0, (0.0, 1.0))], None);
        eprintln!(
            "REVIEW {scalar} one image, open: kinds {:?} runs {:?}",
            kinds(&one_open, &off(1)),
            runs(&one_open, &off(1))
        );
        let two = Lift::stated_for_tests(
            vec![row::<T>(0.0, (0.0, 1.0)), row::<T>(0.0, (1.0, 0.0))],
            closed(),
        );
        eprintln!(
            "REVIEW {scalar} two images there and back, closed: kinds {:?} runs {:?}",
            kinds(&two, &off(2)),
            runs(&two, &off(2))
        );
        let two_same = Lift::stated_for_tests(
            vec![row::<T>(0.0, (0.0, 1.0)), row::<T>(0.0, (1.0, 2.0))],
            closed(),
        );
        eprintln!(
            "REVIEW {scalar} two images one way, stated closed: kinds {:?} runs {:?}",
            kinds(&two_same, &off(2)),
            runs(&two_same, &off(2))
        );
        let still = Lift::stated_for_tests(
            vec![
                row::<T>(0.0, (0.0, 1.0)),
                row::<T>(0.0, (1.0, 1.0)),
                row::<T>(0.0, (1.0, 2.0)),
            ],
            None,
        );
        eprintln!(
            "REVIEW {scalar} a row of zero rate between two one way: kinds {:?} runs {:?}",
            kinds(&still, &off(3)),
            runs(&still, &off(3))
        );
        // A column, then a row whose own entry is off the column's line,
        // the joint flagged singular.
        let cross = Lift::stated_for_tests(
            vec![column::<T>(1.0, (0.0, 1.0)), row::<T>(1.0, (0.875, 0.0))],
            None,
        );
        let flagged = SingularJoints::stated_for_tests(vec![false, true]);
        let j = cross.joint(1, &flagged);
        eprintln!(
            "REVIEW {scalar} singular joint, a column into a row: kind {:?} point {:?} entering {:?}",
            j.kind, j.point, j.entering
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

#[test]
fn review_probe_interval_rates() {
    use geom_brep::ChartLine;
    let i = Interval::from_f64;
    let iso = |rate: Interval| {
        LiftedRow::stated_for_tests(
            Pcurve::IsoLine {
                line: ChartLine::row(i(0.0)),
                at0: i(0.0),
                rate,
            },
            span::<Interval>(),
            true,
        )
    };
    let straddle = Interval::from_bounds(-1e-3, 1e-3);
    let uncertified = i(1.0) + Interval::from_bounds(-1.0, 0.0).sqrt();
    eprintln!(
        "REVIEW uncertified rate: [{}, {}] certified {}",
        uncertified.lo(),
        uncertified.hi(),
        uncertified.is_certified()
    );
    for (what, rate) in [("straddling", straddle), ("uncertified [1,1]", uncertified)] {
        let lift = Lift::stated_for_tests(vec![iso(i(1.0)), iso(rate)], None);
        eprintln!(
            "REVIEW Interval a row after a row whose rate is {what}: kinds {:?} runs {:?}",
            kinds(&lift, &off(2)),
            runs(&lift, &off(2))
        );
    }
}

#[test]
#[should_panic(expected = "one per row")]
fn review_probe_another_lifts_set_of_another_length_panics() {
    let lift = Lift::<f64>::stated_for_tests(
        vec![row(0.0, (0.0, 1.0)), row(0.0, (1.0, 2.0))],
        None,
    );
    let _ = lift.runs(&off(3));
}

#[test]
fn review_probe_a_one_row_lift_takes_any_set_through_runs() {
    let lift = Lift::<f64>::stated_for_tests(vec![row(0.0, (0.0, 1.0))], None);
    let got = lift.runs(&off(7)).map(|r| r.len());
    eprintln!("REVIEW one row, a set of seven, through runs: {got:?}");
}
