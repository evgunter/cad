//! **A spline joint's gap is definite only where the chart shows it**
//! (`decision::JointStep`): the sup stretch times the gap closes a joint
//! and never parts one, and the points of the step from the exit to the
//! entry part it. The charts are one that is slow beside the joint, one
//! whose channels run nearly along each other, one that is even, and one
//! that comes back to where the step began.
//!
//! Mutants (`PCERT_RADIAL_PAIR_MUTANT`): `joint-step-unmeasured` (the step
//! measured nowhere) reds [`a_gap_the_chart_shows_is_definite`],
//! [`a_step_that_comes_back_is_measured_between_its_ends`] and
//! [`a_step_across_a_seam_is_read_a_period_back`];
//! `joint-exit-held` (the exit held to the domain where the net closes) reds
//! [`a_joint_past_a_seam_is_measured_on_its_own_lap`] and the rows of
//! `joint_past_a_seam_rows`;
//! `joint-box-unread` (the whole net's stretch the only one) reds
//! [`a_step_on_a_slow_part_is_closed_by_the_stretch_there`];
//! `joint-box-at-its-foot` (the step's box read at its low corner) reds
//! [`a_step_is_not_closed_by_the_stretch_at_one_end`];
//! `open-gap-skips-the-fits` (the fits asked of a definite gap alone) reds
//! [`an_open_gap_at_a_fit_is_asked_of_the_fit`].

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{ChartAxis, Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point2, Point3, Real, Sign, Tol};

use super::decision::{JointStep, PcurveJointRead};
use super::{ChartPeriods, DescribedChart, PinMiss, decide_plain_joint};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn unit(degree: usize) -> KnotVector {
    let mut knots = vec![0.0; degree + 1];
    knots.extend(vec![1.0; degree + 1]);
    KnotVector::clamped(knots, degree).unwrap()
}

/// Rows along `u` at `at`, each swept a metre along `z`: degree `at`'s
/// count less one by 1.
fn swept(at: &[Point3<f64>]) -> NurbsSurface<f64> {
    let control = at
        .iter()
        .flat_map(|p| [*p, Point3::new(p.x, p.y, p.z + 1.0)])
        .collect::<Vec<_>>();
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(unit(at.len() - 1), unit(1), control, weights).unwrap()
}

/// The unit sheet whose middle row stands at `x = side`: its speed along
/// `u` at `u = 0` is `2·side`, and its sup near 2.
fn slow_at_its_side(side: f64) -> NurbsSurface<f64> {
    swept(&[0.0, side, 1.0].map(|x| Point3::new(x, 0.0, 0.0)))
}

/// The joint from `exit` into the `u` row that leaves `entry`.
fn joint(net: &NurbsSurface<f64>, exit: [f64; 2], entry: [f64; 2]) -> Result<(), PinMiss> {
    let surface = Surface::Nurbs(Arc::new(net.clone()));
    let image = Pcurve::iso_line_for_tests(entry, [0.0, 1.0]).unwrap();
    decide_plain_joint(
        DescribedChart::of(&surface),
        &image,
        0.0,
        Point2::new(exit[0], exit[1]),
        net.eval(entry[0], entry[1]),
        ChartPeriods::of(&surface, band()),
        band(),
    )
    .map(|_| ())
}

fn apart(net: &NurbsSurface<f64>, a: [f64; 2], b: [f64; 2]) -> f64 {
    net.eval(a[0], a[1]).distance(net.eval(b[0], b[1]))
}

/// **A gap a slow side closes is not called one.** The two images are
/// within ε in the model along the whole step, and the sup stretch puts
/// them past the band. The refusal offers no tighter tolerance, as none
/// would close it. On the side with no speed the ends part by the gap's
/// square, so its gap is within ε at every tolerance the rows run at.
#[test]
fn a_gap_within_the_band_on_a_slow_side_is_undecided() {
    let (z, e) = (band().zero(), band().escalate());
    for (side, gap) in [(0.01, 2.0 * e), (0.0, 20.0 * e)] {
        let net = slow_at_its_side(side);
        assert!(apart(&net, [gap, 0.0], [0.0, 0.0]) < z, "within the band");
        let got = joint(&net, [gap, 0.0], [0.0, 0.0]);
        let Err(miss @ PinMiss::Escalated(..)) = got else {
            panic!("side {side}, gap {gap:e}: {got:?}")
        };
        let said = super::joint_refusal(crate::HalfEdgeKey::default(), miss).to_string();
        assert!(said.contains(geom_core::COINCIDENCE_RECOURSE), "{said}");
        assert!(!said.contains("olerance"), "{said}");
    }
}

/// **A gap the chart shows is definite**: `20ε` on an even sheet, and a
/// gap on the slow one where it has sped up.
#[test]
fn a_gap_the_chart_shows_is_definite() {
    let e = band().escalate();
    for (net, exit, entry) in [
        (slow_at_its_side(0.5), 2.0 * e, 0.0),
        (slow_at_its_side(0.01), 0.1, 0.0),
        (slow_at_its_side(0.01), 1.0, 1.0 - 2.0 * e),
    ] {
        for v in [0.0, 1.0] {
            let got = joint(&net, [exit, v], [entry, v]);
            assert!(
                matches!(got, Err(PinMiss::Discontinuity)),
                "from {exit:e} to {entry:e}: {got:?}"
            );
        }
    }
}

/// **A step is closed by the chart's stretch where it lies.** The sheet's
/// speed runs from a half to 1.5: at the slow end a step of 0.7 zeros in the
/// model is past the band at the whole net's stretch, and at the fast end
/// the same step in the chart is past it in truth. At both scalars, and
/// from either end of the step.
#[test]
fn a_step_on_a_slow_part_is_closed_by_the_stretch_there() {
    fn read<T: geom_core::Decide>(lift: fn(f64) -> T) {
        let surface = Surface::Nurbs(Arc::new(slow_at_its_side(0.25).fixture_at(lift)));
        let d = 1.4 * band().zero();
        for (at, closes) in [(0.0, true), (0.01, true), (1.0 - d, false)] {
            for (exit, entry) in [(at, at + d), (at + d, at)] {
                let step = JointStep {
                    chart: DescribedChart::of(&surface),
                    net: surface.spline_chart().unwrap(),
                    exit: Point2::new(lift(exit), lift(0.5)),
                    entry: Point2::new(lift(entry), lift(0.5)),
                    closed: [false; 2],
                    free: [false; 2],
                };
                let got = step.decide(PcurveJointRead::Continuity, T::zero(), band());
                assert_eq!(
                    matches!(got, Ok(Sign::Zero)),
                    closes,
                    "from {exit:e} to {entry:e}: {got:?}"
                );
                assert!(!matches!(got, Ok(Sign::Positive)), "{got:?}");
            }
        }
    }
    read::<f64>(|x| x);
    read::<Interval>(Interval::from_f64);
}

/// **The stretch where the step lies counts down to a sixteenth of the whole
/// net's.** One step in the model, 0.95 zeros, on two sheets pinched before
/// the middle of the domain: it closes where the pinch is slower than the
/// rest by 15.5, and is open where it is by 17.
#[test]
fn a_step_on_a_pinch_past_a_sixteenth_is_open() {
    for (slower, closes) in [(15.5, true), (17.0, false)] {
        let share = 1.0 / (1.0 + slower);
        let control = [0.0, share, 1.0]
            .into_iter()
            .flat_map(|x| [Point3::new(x, 0.0, 0.0), Point3::new(x, 0.0, 1.0)]);
        let broken = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let sheet = Surface::Nurbs(Arc::new(
            NurbsSurface::new(broken, unit(1), control.collect(), vec![1.0; 6]).unwrap(),
        ));
        let d = 0.95 * band().zero() / (2.0 * share);
        let got = step(&sheet, Point2::new(0.1, 0.5), Point2::new(0.1 + d, 0.5)).decide(
            PcurveJointRead::Continuity,
            0.0,
            band(),
        );
        assert_eq!(matches!(got, Ok(Sign::Zero)), closes, "{slower}: {got:?}");
    }
}

/// **A step is not closed by the stretch at one of its ends.** The sheet's
/// speed is a half before the middle of its domain and 1.5 past it, and the
/// step runs 0.8 zeros in the chart either side: 1.6 zeros in the model, and
/// 0.8 at the speed of its first end.
#[test]
fn a_step_is_not_closed_by_the_stretch_at_one_end() {
    let at = |x: f64, z: f64| Point3::new(x, 0.0, z);
    let control = [0.0, 0.25, 1.0]
        .iter()
        .flat_map(|&x| [at(x, 0.0), at(x, 1.0)]);
    let broken = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let sheet = Surface::Nurbs(Arc::new(
        NurbsSurface::new(broken, unit(1), control.collect(), vec![1.0; 6]).unwrap(),
    ));
    let d = 0.8 * band().zero();
    let (a, b) = (Point2::new(0.5 - d, 0.5), Point2::new(0.5 + d, 0.5));
    for (exit, entry) in [(a, b), (b, a)] {
        let got = step(&sheet, exit, entry).decide(PcurveJointRead::Continuity, 0.0, band());
        assert!(got.is_err(), "{got:?}");
    }
}

/// **A definite step is definite whichever channel is open**: the `u`
/// share is open on the slow side, and the `v` share is a metre's tenth.
#[test]
fn a_gap_on_one_channel_is_not_masked_by_the_other() {
    let e = band().escalate();
    let got = joint(&slow_at_its_side(0.01), [2.0 * e, 0.1], [0.0, 0.0]);
    assert!(matches!(got, Err(PinMiss::Discontinuity)), "{got:?}");
}

/// **A step whose ends coincide is measured between them.** The sheet
/// closes a loop in `u` with a corner, and the net is read with no period,
/// as a chart whose closing was not decided is.
#[test]
fn a_step_that_comes_back_is_measured_between_its_ends() {
    let net = loop_sheet();
    let surface = Surface::Nurbs(Arc::new(net));
    let image = Pcurve::iso_line_for_tests([0.0, 0.0], [0.0, 1.0]).unwrap();
    let got = decide_plain_joint(
        DescribedChart::of(&surface),
        &image,
        0.0,
        Point2::new(1.0, 0.0),
        Point3::new(0.0, 0.0, 0.0),
        ChartPeriods::given_u(None, &surface, band()),
        band(),
    );
    assert!(matches!(got, Err(PinMiss::Discontinuity)), "{got:?}");
}

/// A sheet over the loop through the origin with rows at the corners of a
/// triangle.
fn loop_sheet() -> NurbsSurface<f64> {
    swept(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)].map(|(x, y)| Point3::new(x, y, 0.0)))
}

/// **A step a lift carries past the seam is read a period back**: the exit
/// is the domain's end and the entry a tenth past its start, a period over.
#[test]
fn a_step_across_a_seam_is_read_a_period_back() {
    let net = loop_sheet();
    let surface = Surface::Nurbs(Arc::new(net.clone()));
    assert!(ChartPeriods::of(&surface, band()).u().is_some(), "u closes");
    let got = joint(&net, [1.0, 0.0], [0.1, 0.0]);
    assert!(matches!(got, Err(PinMiss::Discontinuity)), "{got:?}");
    let got = joint(&net, [1.0, 0.0], [0.0, 0.0]);
    assert!(got.is_ok(), "the seam itself: {got:?}");
}

/// A cubic ring closed in `u`, its seam at `(0, 1)`, swept a metre along `z`.
fn ring() -> NurbsSurface<f64> {
    swept(&[(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.0, 1.0)].map(|(x, y)| Point3::new(x, y, 0.0)))
}

/// The joint from `exit` into the line that leaves `entry` along `v`, both
/// in `u` at height `v`, at the scalar `lift` states.
fn ring_joint<T: geom_core::Decide>(
    net: &NurbsSurface<f64>,
    (exit, entry, v): (f64, f64, f64),
    lift: fn(f64) -> T,
) -> &'static str {
    let surface = Surface::Nurbs(Arc::new(net.fixture_at(lift)));
    let image = Pcurve::iso_line_for_tests([entry, v], [0.0, 1.0]).unwrap();
    let on_domain = entry - entry.floor();
    match decide_plain_joint(
        DescribedChart::of(&surface),
        &image,
        T::zero(),
        Point2::new(lift(exit), lift(v)),
        net.eval(on_domain, v).map(lift),
        ChartPeriods::of(&surface, band()),
        band(),
    ) {
        Ok(_) => "closes",
        Err(PinMiss::Discontinuity) => "a gap",
        Err(PinMiss::Escalated(..)) => "undecided",
        Err(_) => "another refusal",
    }
}

/// **On a net closed both ways a long gap shows over a box**, wherever the
/// step meets the seams. This one meets the `u` seam a quarter along and the
/// `v` seam three quarters along: points there are on no lap, and 25 m of
/// step is left to the others ([`geom_brep::MEASURED_PARTS`]).
#[test]
fn a_step_over_both_seams_is_a_gap_over_a_box() {
    let ring = [(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.0, 1.0)];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| ring.map(|(p, z)| Point3::new(x * (9.0 + p), y * (9.0 + p), z)))
        .collect();
    let torus = NurbsSurface::new(unit(3), unit(3), control, vec![1.0; 16]).unwrap();
    let surface = Surface::Nurbs(Arc::new(torus.fixture_at(Interval::from_f64)));
    let (exit, entry) = (
        [-0.897_123_950_506_488_2, -0.287_348_228_669_181_86],
        [-1.308_628_148_480_535_5, 0.095_782_742_889_727_32],
    );
    let periods = ChartPeriods::of(&surface, band());
    assert!(periods.u().is_some() && periods.v().is_some());
    let got = decide_plain_joint(
        DescribedChart::of(&surface),
        &Pcurve::iso_line_for_tests(entry, [0.0, 1.0]).unwrap(),
        Interval::from_f64(0.0),
        Point2::new(Interval::from_f64(exit[0]), Interval::from_f64(exit[1])),
        torus.eval(entry[0] + 2.0, entry[1]).map(Interval::from_f64),
        periods,
        band(),
    );
    assert!(matches!(got, Err(PinMiss::Discontinuity)), "{got:?}");
}

/// **A joint past a seam is measured where it lies.** Exit and entry each
/// on the domain or a lap past either end: a gap near ε is open, and one of
/// metres is a gap, beside the seam and across it.
#[test]
fn a_joint_past_a_seam_is_measured_on_its_own_lap() {
    fn read<T: geom_core::Decide>(lift: fn(f64) -> T) {
        let net = ring();
        let d = 1.2 * band().zero();
        for (exit, entry) in [
            (0.3, 0.3),
            (0.3, 1.3),
            (1.3, 1.3),
            (1.3, 0.3),
            (-0.2, 0.8),
            (-0.4, -0.4),
            (2.3, 0.3),
            (2.3, 2.3),
        ] {
            let near = ring_joint(&net, (exit + d, entry, 0.0), lift);
            assert_eq!(near, "undecided", "from {exit} + d to {entry}");
            let far = ring_joint(&net, (exit + 0.2, entry, 0.0), lift);
            assert_eq!(far, "a gap", "from {exit} + 0.2 to {entry}");
        }
        for (exit, entry) in [(1.1, 0.9), (0.1, 0.9), (0.9, 0.1), (-0.1, 0.1), (0.9, 1.1)] {
            let across = ring_joint(&net, (exit, entry, 0.0), lift);
            assert_eq!(across, "a gap", "across the seam, from {exit} to {entry}");
        }
    }
    read::<f64>(|x| x);
    read::<Interval>(Interval::from_f64);
}

/// The step from `exit` to `entry` on the open chart of `sheet`.
fn step(sheet: &Surface<f64>, exit: Point2<f64>, entry: Point2<f64>) -> JointStep<'_, f64> {
    JointStep {
        chart: DescribedChart::of(sheet),
        net: sheet.spline_chart().unwrap(),
        exit,
        entry,
        closed: [false; 2],
        free: [false; 2],
    }
}

/// **The seam's own jump is no part of the step.** The ring's two sides part
/// by a weight, within the band, so it closes: a step a hair long across the
/// seam, where they part the most, is measured as the hair.
///
/// *Breaks if* two points on two sides of a seam are measured between.
#[test]
fn a_closing_seams_jump_is_not_the_steps_length() {
    let even = ring();
    let mut weights = even.weights().to_vec();
    *weights.last_mut().unwrap() = 1.0 + 1.6 * band().zero();
    let net = NurbsSurface::new(unit(3), unit(1), even.control().to_vec(), weights).unwrap();
    assert!(geom_brep::spline_net_closes(&net, ChartAxis::U, band()));
    let jump = apart(&net, [0.0, 0.5], [1.0, 0.5]);
    assert!(jump > 0.3 * band().zero(), "the sides part by {jump:e}");
    let sheet = Surface::Nurbs(Arc::new(net));
    let d = 1e-3 * band().zero();
    for (exit, entry) in [(1.0 - d, 1.0 + d), (d, -d)] {
        let across = JointStep {
            closed: [true, false],
            ..step(&sheet, Point2::new(exit, 0.5), Point2::new(entry, 0.5))
        };
        let reach = across.reach();
        assert!(reach < 0.5 * jump, "from {exit:e} to {entry:e}: {reach:e}");
    }
}

/// **A free channel's gap is no part of the step.** Either channel freed,
/// the step is the other's alone.
#[test]
fn a_free_channel_is_held_at_the_exit() {
    let net = Surface::Nurbs(Arc::new(slow_at_its_side(0.5)));
    let whole = step(&net, Point2::new(0.2, 0.1), Point2::new(0.5, 0.5));
    let reach = |free| JointStep { free, ..whole }.reach();
    for (free, want) in [
        ([false; 2], 0.5),
        ([true, false], 0.4),
        ([false, true], 0.3),
    ] {
        assert!(
            (reach(free) - want).abs() < 1e-12,
            "{free:?}: {}",
            reach(free)
        );
    }
}

/// **A step a rounding past an open side is measured on the side**, and a
/// longer way past counts for nothing.
#[test]
fn a_step_past_an_open_side_is_held_to_it() {
    let net = Surface::Nurbs(Arc::new(slow_at_its_side(0.5)));
    let past = 1.0 + f64::EPSILON;
    let along = step(&net, Point2::new(0.2, past), Point2::new(0.6, past));
    assert!((along.reach() - 0.4).abs() < 1e-12, "{}", along.reach());
    let out = step(&net, Point2::new(-0.5, 0.0), Point2::new(0.0, 0.0));
    assert_eq!(out.reach(), 0.0);
}

/// **The roundings the gap was read at come off the length measured**: a
/// gap just past the band is definite as it stands, and open where the sums
/// could have made it.
#[test]
fn a_gap_within_its_sums_rounding_of_the_band_is_open() {
    let net = Surface::Nurbs(Arc::new(slow_at_its_side(0.5)));
    let e = band().escalate();
    let gap = step(
        &net,
        Point2::new(0.5, 0.0),
        Point2::new(0.5 + 1.05 * e, 0.0),
    );
    let read = |rounding: f64| gap.decide(PcurveJointRead::FitGap, rounding, band());
    assert!(matches!(read(0.0), Ok(Sign::Positive)), "{:?}", read(0.0));
    assert!(read(0.1 * e).is_err(), "{:?}", read(0.1 * e));
}

/// The fit of `carrier`'s image `net` on `surface`, and the same net
/// stated.
fn fit_and_stated(net: &NurbsSurface<f64>, [a, b]: [Point2<f64>; 2]) -> (Pcurve<f64>, Pcurve<f64>) {
    let image = NurbsCurve2::new(unit(1), vec![a, b], vec![1.0, 1.0]).unwrap();
    // The row `u = a.x` of a sheet swept along `z` is a line.
    let carrier = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            unit(1),
            vec![net.eval(a.x, a.y), net.eval(b.x, b.y)],
            vec![1.0, 1.0],
        )
        .unwrap(),
    ));
    let row = PcurveCache::admit_fit(
        image,
        0.0,
        1.0,
        &carrier,
        &Surface::Nurbs(Arc::new(net.clone())),
        band(),
        geom_brep::FittedLane::<f64>::certified(),
    )
    .expect("the net is admitted on the sheet it lies on");
    let fit = row.pcurve().clone();
    assert!(matches!(fit, Pcurve::Fitted(_)));
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    (fit, stated)
}

fn joint_into(net: &NurbsSurface<f64>, image: &Pcurve<f64>, exit: Point2<f64>) -> PinMiss {
    let surface = Surface::Nurbs(Arc::new(net.clone()));
    let entry = image.eval(0.0);
    decide_plain_joint(
        DescribedChart::of(&surface),
        image,
        0.0,
        exit,
        net.eval(entry.x, entry.y),
        ChartPeriods::of(&surface, band()),
        band(),
    )
    .expect_err("not closed")
}

/// **An open gap is asked of the fits on the joint.** On an even sheet a
/// gap of `1.5` zeros is in band at a stated net and within what the fit's
/// check bounded, which reads it as the drawn fit's.
#[test]
fn an_open_gap_at_a_fit_is_asked_of_the_fit() {
    let net = slow_at_its_side(0.5);
    let ends = [Point2::new(0.3, 0.0), Point2::new(0.3, 1.0)];
    let (fit, stated) = fit_and_stated(&net, ends);
    let exit = Point2::new(0.3 + 1.5 * band().zero(), 0.0);
    let (f, s) = (
        joint_into(&net, &fit, exit),
        joint_into(&net, &stated, exit),
    );
    assert!(matches!(f, PinMiss::FitGap), "{f:?}");
    assert!(matches!(s, PinMiss::Escalated(..)), "{s:?}");
}

/// **A gap one fit could close is never the body's defect**: on a sheet
/// slow beside the joint, and on one whose channels run nearly along each
/// other, `S(u, v) = (u + 100v, v, 0)`, where each channel's gap is far
/// past the band and the straight step is not.
#[test]
fn a_gap_a_fit_could_close_is_not_the_bodys_on_an_uneven_chart() {
    let z = band().zero();
    let slow = slow_at_its_side(0.01);
    let (fit, stated) = fit_and_stated(&slow, [Point2::new(0.0, 0.0), Point2::new(0.0, 1.0)]);
    let exit = Point2::new(25.0 * z, 0.0);
    let skewed = {
        let at = |u: f64, v: f64| Point3::new(u + 100.0 * v, v, 0.0);
        let control = vec![at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(1.0, 1.0)];
        NurbsSurface::new(unit(1), unit(1), control, vec![1.0; 4]).unwrap()
    };
    let (skew_fit, skew_stated) =
        fit_and_stated(&skewed, [Point2::new(0.2, 0.3), Point2::new(0.7, 0.6)]);
    let skew_exit = Point2::new(0.2 - 90.0 * z, 0.3 + 0.9 * z);
    for (net, image, exit) in [
        (&slow, &fit, exit),
        (&slow, &stated, exit),
        (&skewed, &skew_fit, skew_exit),
        (&skewed, &skew_stated, skew_exit),
    ] {
        let entry = image.eval(0.0);
        assert!(apart(net, [entry.x, entry.y], [exit.x, exit.y]) < z);
        let got = joint_into(net, image, exit);
        assert!(
            matches!(got, PinMiss::FitGap | PinMiss::Escalated(..)),
            "{got:?}"
        );
    }
}

/// **The same three answers over a box**: a slow side open, an even gap
/// definite and a closed joint closed at `Interval`.
#[test]
fn the_step_is_measured_over_a_box() {
    let e = band().escalate();
    let read = |side: f64, gap: f64| {
        let net = slow_at_its_side(side).fixture_at(Interval::from_f64);
        let surface = Surface::Nurbs(Arc::new(net));
        let z = Interval::from_f64(0.0);
        let image = Pcurve::iso_line_for_tests([0.0, 0.0], [0.0, 1.0]).unwrap();
        match decide_plain_joint(
            DescribedChart::of(&surface),
            &image,
            z,
            Point2::new(Interval::from_f64(gap), z),
            Point3::new(z, z, z),
            ChartPeriods::of(&surface, band()),
            band(),
        ) {
            Ok(_) => "closes",
            Err(PinMiss::Discontinuity) => "a gap",
            Err(PinMiss::Escalated(..)) => "undecided",
            Err(_) => "another refusal",
        }
    };
    assert_eq!(read(0.01, 0.0), "closes");
    assert_eq!(read(0.01, 2.0 * e), "undecided");
    assert_eq!(read(0.5, 2.0 * e), "a gap");
}
