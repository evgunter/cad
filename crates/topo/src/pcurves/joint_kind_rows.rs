//! **What a joint of a lift is, and where its runs break**
//! ([`Lift::joints`], [`JointKind`], [`Lift::runs`]): a run goes on only
//! across a joint in a run, two images on one axis both shown running one
//! way, off the singular set; it breaks at a corner, a reversal or a way
//! not shown, a joint on the singular set, an image that holds no line, and
//! where no image arrives (an open run's first row, the closure of a loop
//! that winds). A harmonic image with a constant channel holds a line, so
//! its corners meet, and a joint's point follows its kind. The loops are
//! stated ([`Lift::stated_for_tests`]) over a span whose ends are
//! computed, so at `Interval` an image's own end has width; one row reads
//! a body with a pole.
#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]

use core::f64::consts::{FRAC_PI_2, PI};

use super::{JointKind, Lift, LiftJoints, LiftedRow};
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

/// The lift's joints with no joint on a singular set.
pub(crate) fn off<T: Decide>(lift: &Lift<T>) -> LiftJoints<T> {
    lift.joints_stated_for_tests(&vec![false; lift.rows().len()])
}

/// Each run's rows, in chain order.
fn runs<T: Decide>(lift: &Lift<T>, joints: &LiftJoints<T>) -> Vec<Vec<usize>> {
    lift.runs(joints)
        .unwrap()
        .into_iter()
        .map(|run| run.members.into_iter().map(|(i, _)| i).collect())
        .collect()
}

/// Each joint's kind, in chain order.
fn kinds<T: Decide>(joints: &LiftJoints<T>) -> Vec<JointKind> {
    joints.as_slice().iter().map(|j| j.kind).collect()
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
        let pole_at = [false, true];
        let straight = Lift::stated_for_tests(
            vec![
                column::<T>(PI, (1.0, -FRAC_PI_2)),
                column::<T>(2.0 * PI, (-FRAC_PI_2, -2.0)),
            ],
            None,
        );
        assert_eq!(
            {
                let j = straight.joints_stated_for_tests(&pole_at);
                (kinds(&j), runs(&straight, &j))
            },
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
        let at_pole = lune.joints_stated_for_tests(&[false, true, false]);
        assert_eq!(
            (kinds(&at_pole), runs(&lune, &at_pole)),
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
            (kinds(&off(&lift)), runs(&lift, &off(&lift))),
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
            (kinds(&off(&winds))[0], runs(&winds, &off(&winds)).len()),
            (JointKind::Unjoined, 5),
            "{scalar}: a loop that winds is five runs"
        );
        let closes = Lift::stated_for_tests(rows(), closed());
        assert_eq!(
            runs(&closes, &off(&closes)),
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
        let joints = off(&lift);
        assert_eq!(
            kinds(&joints),
            vec![JointKind::Corner; 4],
            "{scalar}: every joint is a corner"
        );
        let meet = joints.as_slice()[1].point;
        let want = Point2::new(f(0.5 + 1.9), f(0.0));
        assert!(
            meet.x.same_value(want.x) && meet.y.same_value(want.y),
            "{scalar}: the corner is the meet of the column's u and the row's v: {meet:?}"
        );
        assert_eq!(
            runs(&lift, &joints),
            vec![vec![0], vec![1], vec![2], vec![3]],
            "{scalar}: four sides"
        );
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}

/// **A way not shown breaks the run, and whether it is shown is read at
/// the image's own scalar**: a row whose rate is zero reads `Reverses`
/// against its neighbour at both scalars; at `Interval` so does one whose
/// rate is an uncertified `[1, 1]` (its sign proves nothing). A row whose
/// rate is `0.3 − (0.1 + 0.2)` is shown negative at `f64`
/// (`−5.6e−17`) and not at `Interval`, whose enclosure holds zero, so the
/// same stated loop reads `InRun` at one scalar and `Reverses` at the
/// other.
///
/// Red under a kind that reads an unshown way as running on ("zero
/// rate").
#[test]
fn a_way_not_shown_breaks_the_run_at_its_own_scalar() {
    fn with_rate<T: Decide>(rate: T) -> LiftedRow<T> {
        LiftedRow::stated_for_tests(
            Pcurve::IsoLine {
                line: geom_brep::ChartLine::row(T::zero()),
                at0: T::one(),
                rate,
            },
            span(),
            true,
        )
    }
    // The neighbour runs the way the rate would read if it were shown, so
    // only an unshown way can break the run.
    fn at<T: Decide>(rate: T, neighbour: (f64, f64)) -> JointKind {
        let lift = Lift::stated_for_tests(vec![row::<T>(0.0, neighbour), with_rate(rate)], None);
        kinds(&off(&lift))[1]
    }
    let (forward, backward) = ((0.5, 1.0), (1.0, 0.5));
    assert_eq!(
        at::<f64>(0.0, forward),
        JointKind::Reverses,
        "f64: zero rate"
    );
    assert_eq!(
        at::<Interval>(Interval::zero(), forward),
        JointKind::Reverses,
        "Interval: zero rate"
    );
    let uncertified_one =
        Interval::from_bounds(-1.0, 1.0).sqrt() * Interval::zero() + Interval::one();
    assert!(
        uncertified_one.lo() == 1.0
            && uncertified_one.hi() == 1.0
            && !uncertified_one.is_certified(),
        "the witness is an uncertified [1, 1]"
    );
    assert_eq!(
        at::<Interval>(uncertified_one, forward),
        JointKind::Reverses,
        "Interval: an uncertified rate shows no way"
    );
    let tiny = |f: fn(f64) -> f64| f(0.3) - (f(0.1) + f(0.2));
    assert_eq!(
        at::<f64>(tiny(|x| x), backward),
        JointKind::InRun,
        "f64: a rate a rounding below zero is shown negative"
    );
    let i = Interval::from_f64;
    assert_eq!(
        at::<Interval>(i(0.3) - (i(0.1) + i(0.2)), backward),
        JointKind::Reverses,
        "Interval: the same rate's enclosure holds zero"
    );
}

/// **A body's pole is read on the singular set**: the slit cap's loop
/// through its sphere's pole, read off the body at the band, has a joint
/// `Singular` there; [`Lift::joints`] decides it, no reader states it.
///
/// Red under `Lift::joints` answering every joint off on a chart that
/// has a singular set ("pole").
#[test]
fn a_caps_pole_joint_reads_singular() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (body, cap, _) = super::pole_slit_tests::slit_cap_below(0.0).unwrap();
    let outer = body.proven_face(cap).outer().0;
    let lift = Lift::read(&body, outer).unwrap();
    let joints = lift.joints(&body, band).unwrap();
    assert!(
        kinds(&joints).contains(&JointKind::Singular),
        "pole: {:?}",
        kinds(&joints)
    );
}

/// **A lift's joints are its own**: [`Lift::runs`] refuses another lift's
/// by their count.
#[test]
#[should_panic(expected = "a lift's joints are its own")]
fn another_lifts_joints_are_refused() {
    let one = Lift::stated_for_tests(vec![row::<f64>(0.0, (0.0, 1.0))], None);
    let three = Lift::stated_for_tests(
        vec![
            row::<f64>(0.0, (0.0, 1.0)),
            column::<f64>(1.0, (0.0, 1.0)),
            row::<f64>(1.0, (1.0, 0.0)),
        ],
        None,
    );
    let _ = one.runs(&off(&three));
}

/// **A joint's point follows its kind**: where a column meets a row on
/// the singular set the joint is `Singular` and its point is the
/// entering image's own value, not the meet of the two lines; the same
/// loop off the set has the meet.
///
/// Red under a point read off the lines whatever the kind ("singular
/// point").
#[test]
fn a_singular_joints_point_is_the_entering_value() {
    let lift = Lift::stated_for_tests(
        // The row enters off the column's line (a stated loop need not
        // meet), so its own value there is not the meet.
        vec![column::<f64>(1.0, (0.3, 0.0)), row::<f64>(0.0, (1.5, 2.0))],
        None,
    );
    let on = lift.joints_stated_for_tests(&[false, true]);
    let joint = on.as_slice()[1];
    assert_eq!(joint.kind, JointKind::Singular);
    assert_eq!(
        (joint.point.x.to_bits(), joint.point.y.to_bits()),
        (joint.entering.x.to_bits(), joint.entering.y.to_bits()),
        "singular point: the entering value"
    );
    let off_set = off(&lift).as_slice()[1];
    assert_eq!(off_set.kind, JointKind::Corner);
    assert_eq!((off_set.point.x, off_set.point.y), (1.0, 0.0), "the meet");
}

/// **A one-row loop that closes in its chart joins its row to itself**:
/// the joint into its row is from that row, one axis, one way, so it
/// reads `InRun` and the loop is one run.
#[test]
fn a_one_row_closed_loop_is_one_run() {
    let lift = Lift::stated_for_tests(vec![row::<f64>(0.0, (0.0, 1.0))], closed());
    let joints = off(&lift);
    assert_eq!(
        (kinds(&joints), runs(&lift, &joints)),
        (vec![JointKind::InRun], vec![vec![0]])
    );
}

// ---------------------------------------------------------------------
// REVIEW PROBES (not for merging).

/// One lift's joints handed to another lift of the same length.
#[test]
fn review_probe_foreign_joints_of_equal_length() {
    let a = Lift::stated_for_tests(
        vec![
            row::<f64>(0.0, (0.0, 1.0)),
            row::<f64>(0.0, (1.0, 2.0)),
            column::<f64>(2.0, (0.0, 1.0)),
        ],
        None,
    );
    let b = Lift::stated_for_tests(
        vec![
            row::<f64>(0.0, (0.0, 1.0)),
            column::<f64>(1.0, (0.0, 1.0)),
            row::<f64>(1.0, (1.0, 0.0)),
        ],
        None,
    );
    let got: Vec<_> = b
        .runs(&off(&a))
        .unwrap()
        .into_iter()
        .map(|r| {
            (
                r.axis,
                r.members.iter().map(|(i, l)| (*i, l.line.axis)).collect::<Vec<_>>(),
            )
        })
        .collect();
    eprintln!("REVIEW b.runs(a's joints): {got:?}; b's own: {:?}", runs(&b, &off(&b)));
}

/// Random axis sequences through `trim_rectangle`'s order check: any
/// difference from main's order panics inside it.
#[test]
fn review_probe_trim_rectangle_order_is_mains() {
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut asked = 0;
    for _ in 0..4000 {
        let n = 1 + (next() % 9) as usize;
        let rows: Vec<_> = (0..n)
            .map(|_| {
                let v = (next() % 3) as f64;
                if next() % 2 == 0 {
                    row::<f64>(v, (0.0, 1.0))
                } else {
                    column::<f64>(v, (0.0, 1.0))
                }
            })
            .collect();
        let lift = Lift::stated_for_tests(rows, closed());
        let _ = crate::props::review_trim_rectangle(&lift);
        asked += 1;
    }
    eprintln!("REVIEW trim_rectangle asked on {asked} random loops, no order difference");
}
