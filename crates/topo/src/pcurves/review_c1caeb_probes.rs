//! Review probes for PR 8362 (`embed/joint-lift-review-c1caeb`): each row
//! asserts the property the review checks, so a red row is a finding.
#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]

use super::{JointKind, Lift, LiftedRow, SingularJoints};
use crate::joint::{Deck, Winding};
use geom_brep::{Channel, Pcurve};
use geom_core::{Band, Bounds, Decide, Dual, Interval, Point2, Real, Tol};

fn closed() -> Option<Winding> {
    Some(Winding { deck: Deck::IDENTITY })
}

fn row<T: Decide>(v: f64, (u0, u1): (f64, f64)) -> LiftedRow<T> {
    let f = T::from_f64;
    let span = (T::zero(), T::one());
    LiftedRow::stated_for_tests(Pcurve::iso_row(f(v), (f(u0), f(u1)), span), span, true)
}

fn column<T: Decide>(u: f64, (v0, v1): (f64, f64)) -> LiftedRow<T> {
    let f = T::from_f64;
    let span = (T::zero(), T::one());
    LiftedRow::stated_for_tests(Pcurve::iso_column(f(u), (f(v0), f(v1)), span), span, true)
}

/// The length check is said to fail loud on another lift's set. A lift of
/// one row (and any lift whose rows form one run) never calls `kind` in
/// `runs`, so a set of another length passes.
#[test]
fn p1_runs_checks_the_sets_length_on_every_lift() {
    let one = Lift::stated_for_tests(vec![row::<f64>(0.0, (0.0, 1.0))], closed());
    let alien = SingularJoints::stated_for_tests(vec![false; 7]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one.runs(&alien).is_ok()));
    assert!(r.is_err(), "runs accepted a 7-joint set for a 1-row lift");
}

/// `Joint::point`'s doc: "the meet at a Corner, the entering image's own
/// value everywhere else". At a joint on the singular set between a column
/// and a row, the point is the meet (`joint_point` reads `corner`, which
/// does not read the incidence).
#[test]
fn p2_a_singular_joints_point_is_the_entering_value() {
    let lift = Lift::stated_for_tests(
        vec![
            column::<f64>(0.25, (0.0, 1.0)),
            row::<f64>(1.0, (0.5, 0.75)),
            column::<f64>(0.75, (1.0, 0.0)),
            row::<f64>(0.0, (0.75, 0.25)),
        ],
        closed(),
    );
    let singular = SingularJoints::stated_for_tests(vec![false, true, false, false]);
    let j = lift.joint(1, &singular);
    eprintln!("p2: kind {:?} point {:?} entering {:?}", j.kind, j.point, j.entering);
    assert_eq!(j.kind, JointKind::Singular);
    assert_eq!(
        (j.point.x, j.point.y),
        (j.entering.x, j.entering.y),
        "the point is the entering value off a Corner"
    );
}

/// The pole-slit row: which periods turned. Prints both faces at 5, 6, 10.
#[test]
fn p3_pole_slit_overlaps_by_period() {
    use super::pole_slit_tests::cylinder_patch_below;
    let band = Band::linear(Tol::witness()).unwrap();
    let twin = cylinder_patch_below(0.0).unwrap();
    let faces: Vec<crate::FaceKey> = twin.faces().map(|(f, _)| f).collect();
    let mut all = Vec::new();
    for periods in [0.0, 5.0, 6.0, 10.0] {
        let body = cylinder_patch_below(periods).unwrap();
        let o: Vec<_> = faces
            .iter()
            .map(|&f| crate::chart_region_overlap(&body, f, &twin, f, band))
            .collect();
        eprintln!("p3: {periods} periods: {o:?}");
        all.push(o);
    }
    assert!(all
        .iter()
        .flatten()
        .all(|o| *o == Ok(crate::ChartOverlap::PositiveArea)));
}

/// An uncertified `[0, 0]` (`sqrt([-1, 0])`).
fn uncertified_zero() -> Interval {
    let z = Interval::from_bounds(-1.0, 0.0).sqrt();
    assert!(z.lo() == 0.0 && z.hi() == 0.0 && !z.is_certified());
    z
}

/// At `Dual<Interval>`, a cos coefficient whose value is a certified zero
/// and whose derivative is an uncertified `[0, 0]`: `plain_constant`
/// accepts the derivative's bounds, `is_uncertified` asks the value alone,
/// so the zero holds a line whose cos term's derivative is the enclosure of
/// another expression.
#[test]
fn p4_a_dual_zero_with_an_uncertified_derivative_holds_no_line() {
    let d = |v: Interval, dv: Interval| Dual::new(v, dv);
    let zero = d(Interval::zero(), Interval::zero());
    let image = Pcurve::Harmonic {
        u: Channel::Angle { phase: d(Interval::from_f64(0.5), Interval::zero()), winding: 1 },
        v: Channel::Free {
            c: d(Interval::from_f64(0.75), Interval::zero()),
            a: d(Interval::zero(), uncertified_zero()),
            b: zero,
            l: zero,
        },
    };
    assert!(
        image.coordinate_line().is_none(),
        "Dual<Interval>: a zero whose derivative is uncertified holds a line"
    );
}

/// The sibling reading of "zero by structure" forty lines below
/// `coordinate_line`, in `Pcurve::stretched` (`structure_bracket`), reads
/// the same uncertified `[0, 0]` as a zero, so the two disagree on one image.
#[test]
fn p5_stretched_reads_the_zero_coordinate_line_refuses() {
    let image = Pcurve::Harmonic {
        u: Channel::fixed_angle(Interval::from_f64(0.5)),
        v: Channel::Free {
            c: Interval::from_f64(0.25),
            a: uncertified_zero(),
            b: Interval::zero(),
            l: Interval::from_f64(2.0),
        },
    };
    let line = image.coordinate_line().is_some();
    let stretched = image.stretched(Interval::from_f64(2.0)).is_some();
    eprintln!("p5: coordinate_line {line}, stretched {stretched}");
    assert_eq!(line, stretched, "two readings of one structural zero disagree");
}

/// The certified-zero condition on `b` and `l`, not only `a` (the PR's pin
/// builds its uncertified zero in `a` alone).
#[test]
fn p6_the_certified_zero_holds_on_b_and_l() {
    let mk = |b: Interval, l: Interval| Pcurve::Harmonic {
        u: Channel::Angle { phase: Interval::from_f64(0.5), winding: 1 },
        v: Channel::Free { c: Interval::from_f64(0.75), a: Interval::zero(), b, l },
    };
    assert!(mk(uncertified_zero(), Interval::zero()).coordinate_line().is_none(), "b");
    assert!(mk(Interval::zero(), uncertified_zero()).coordinate_line().is_none(), "l");
}

/// The way of a rate whose sign is not shown at `Interval`: two pieces of
/// one row, one with a rate straddling zero. The joint reads `Reverses`
/// (a break), never `InRun`.
#[test]
fn p7_an_unshown_way_breaks_the_run() {
    let straddle = LiftedRow::stated_for_tests(
        Pcurve::Harmonic {
            u: Channel::Free {
                c: Interval::from_f64(0.5),
                a: Interval::zero(),
                b: Interval::zero(),
                l: Interval::from_bounds(-1e-300, 1.0),
            },
            v: Channel::constant(Interval::zero()),
        },
        (Interval::zero(), Interval::one()),
        true,
    );
    let lift = Lift::stated_for_tests(vec![row::<Interval>(0.0, (0.0, 0.5)), straddle], None);
    let singular = SingularJoints::stated_for_tests(vec![false; 2]);
    let k = lift.joint(1, &singular).kind;
    eprintln!("p7: {k:?}; runs {}", lift.runs(&singular).unwrap().len());
    assert_eq!(k, JointKind::Reverses);
    assert_eq!(lift.runs(&singular).unwrap().len(), 2);
}

/// The enclosure must hold the entering value where the point is not it:
/// a corner of computed images, whose own ends are not the meet.
#[test]
fn p8_a_corners_enclosure_holds_the_entering_value() {
    let span = (Interval::from_f64(0.1) + Interval::from_f64(0.2), Interval::from_f64(1.2) + Interval::one());
    let i = Interval::from_f64;
    let lift = Lift::stated_for_tests(
        vec![
            LiftedRow::stated_for_tests(Pcurve::iso_row(i(0.0), (i(0.0), i(1.0 / 3.0)), span), span, true),
            LiftedRow::stated_for_tests(Pcurve::iso_column(i(1.0 / 3.0), (i(0.0), i(0.7)), span), span, true),
        ],
        None,
    );
    let j = lift.joint(1, &SingularJoints::stated_for_tests(vec![false; 2]));
    assert_eq!(j.kind, JointKind::Corner);
    let e = j.enclosure();
    let holds = |p: Point2<Interval>| {
        e.x.lo() <= p.x.lo() && p.x.hi() <= e.x.hi() && e.y.lo() <= p.y.lo() && p.y.hi() <= e.y.hi()
    };
    eprintln!("p8: point {:?} entering {:?} arriving {:?}", j.point, j.entering, j.arriving);
    assert!(holds(j.entering), "entering {:?} outside {e:?}", j.entering);
    assert!(holds(j.arriving.unwrap()), "arriving outside");
}

/// A loop of one image, and of two, read whole: no panic, kinds stated.
#[test]
fn p9_short_loops() {
    let one = Lift::stated_for_tests(vec![row::<f64>(0.0, (0.0, 1.0))], closed());
    let s1 = SingularJoints::stated_for_tests(vec![false]);
    eprintln!("p9 one: {:?} runs {}", one.joint(0, &s1).kind, one.runs(&s1).unwrap().len());
    let two = Lift::stated_for_tests(
        vec![row::<f64>(0.0, (0.0, 1.0)), row::<f64>(0.0, (1.0, 0.0))],
        closed(),
    );
    let s2 = SingularJoints::stated_for_tests(vec![false; 2]);
    let kinds: Vec<_> = (0..2).map(|i| two.joint(i, &s2).kind).collect();
    eprintln!("p9 two: {kinds:?} runs {}", two.runs(&s2).unwrap().len());
    assert_eq!(kinds, [JointKind::Reverses, JointKind::Reverses]);
    // A one-row loop that closes on itself: its joint is to itself, one way.
    assert_eq!(one.joint(0, &s1).kind, JointKind::InRun);
    let _ = Real::abs(1.0f64);
}
