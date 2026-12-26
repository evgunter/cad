//! Rows of a line against a plane read at its two ends
//! ([`super::line_on_plane`]).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::k_stats::Recorded;
use geom_core::{
    Band, Interval, MarginDiag, ParamSymbol, Point3, Real, Sign, Sym, SymBudget, UnitVec3, Vec3,
};

use super::{BandReading, BandRefusal, Reader, ScalarLanes, ValueLanes, WithinBandRead};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The line from `(0, 0, start)` along `x`, rising `rise` a metre, against
/// the plane `z = floor`, over `params`: its answer and its log.
fn over_the_floor<T: ScalarLanes<Value = T>>(
    (start, rise, floor): (T, T, T),
    params: (T, T),
) -> (Result<BandReading, BandRefusal>, Recorded) {
    let (zero, one) = (T::zero(), T::one());
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(zero, zero, floor),
            Vec3::new(zero, zero, one),
            Vec3::new(one, zero, zero),
        ),
    };
    let line = Curve3::line(
        Point3::new(zero, zero, start),
        UnitVec3::checked(Vec3::new(one, zero, rise)),
    );
    let (read, recorded) = geom_core::k_stats::detached(|| {
        T::within_band(Reader::EdgeOperand, &line, params, &plane, band())
    });
    (read, recorded.recorded().clone())
}

/// **Within reports the further end**, whichever it is: the line stands
/// `0.1ε` off at one end and `0.7ε` at the other. Red where one end's
/// margin stands for both.
#[test]
fn within_reports_the_further_end() {
    let eps = band().zero();
    for (start, rise) in [(0.1, 0.6), (0.7, -0.6)] {
        let (read, _) = over_the_floor((start * eps, rise * eps, 0.0), (0.0, 1.0));
        let Ok(BandReading::Within { margin }) = read else {
            panic!("the premise, read within: {read:?}");
        };
        assert!(
            margin == margin.worst(MarginDiag::value(0.69 * eps)),
            "from {start}ε: {margin:?}"
        );
    }
}

/// **Off reports the larger miss**, whichever end it is at, and logs one
/// answer: the import door reads it against the file's own tolerance. The
/// line stands `1e-6` off at one end and `3e-6` at the other, over the
/// plane and under it. Red where one end's miss stands for both, or where a
/// miss under the plane is told by its sign.
#[test]
fn off_reports_the_larger_miss() {
    let over = [(1e-6, 2e-9), (3e-6, -2e-9)];
    for (start, rise) in over.into_iter().chain(over.map(|(s, r)| (-s, -r))) {
        let (read, log) = over_the_floor((start, rise, 0.0), (0.0, 1000.0));
        let Ok(BandReading::Off { margin }) = read else {
            panic!("the premise, read off: {read:?}");
        };
        assert!(
            margin == margin.larger(MarginDiag::value(2.9e-6)),
            "from {start}: {margin:?}"
        );
        assert_eq!(log.verdicts.len(), 1, "{log:?}");
    }
}

/// **A height that some members bring past the band is no sliver**: over
/// a box the line stands from `2ε` to `100ε` off its plane, so a smaller
/// box decides it, and the refusal's first escalation, which the
/// subdivision acts on (E6), says so. Red with the ends asked after the
/// measured miss, whose floor of `2ε` reads as a sliver no subdivision
/// decides.
#[test]
fn a_height_from_the_gap_to_past_it_can_be_divided() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let start = Interval::from_bounds(2.0 * eps, 100.0 * eps);
    let (read, log) = over_the_floor((start, point(0.0), point(0.0)), (point(0.0), point(1.0)));
    assert!(matches!(read, Err(BandRefusal::Gap(_))), "{read:?}");
    assert_eq!(slivers(&log), [false]);
    assert_eq!(
        log.escalations[0].predicate(),
        WithinBandRead::LineEnd.erased()
    );
}

/// **An identity over data with no value at some member shows nothing**:
/// the line and its plane both stand at `√(a − 1)` for `a` in
/// `[0.5, 1.5]`, or the span ends there. The height is the zero form, and
/// the reader does not answer within. Red where the ends' identity is read
/// without its number.
#[test]
fn a_height_with_no_value_at_some_member_is_not_within() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (reads, _) = geom_core::sym::with_session(budget, || {
        let range = Interval::from_bounds(0.5, 1.5);
        let a = S::param_over(ParamSymbol::new(1), range, 0.5, 1.5);
        let (zero, one) = (S::zero(), S::one());
        let bad = (a - one).sqrt();
        [
            over_the_floor((a, zero, a), (zero, one)).0,
            over_the_floor((bad, zero, bad), (zero, one)).0,
            over_the_floor((a, zero, a), (zero, bad)).0,
        ]
    });
    let within = reads.map(|read| matches!(read, Ok(BandReading::Within { .. })));
    assert_eq!(within, [true, false, false], "{reads:?}");
}

/// **An end with no finite height is told as a line with no enclosure**, at
/// every scalar, and not as one that a smaller box or less rounding cures:
/// the line's start is no number, or is infinite, or the span ends at no
/// number, or the plane's normal may be zero over the box, or the start is
/// any height over the plane. Red where it is told as the kernel's limit or
/// as undecided.
#[test]
fn an_end_with_no_finite_height_is_a_line_with_no_enclosure() {
    let refused = |what: &str, read: Result<BandReading, BandRefusal>| {
        let Err(BandRefusal::Limit(crate::AnalyticRung3Refusal::CarrierEnclosure(refusal))) = read
        else {
            panic!("{what}: {read:?}");
        };
        assert_eq!(refusal.kind, geom::CurveKind::Line, "{what}");
        refusal.span
    };
    fn at<T: ScalarLanes<Value = T>>(
        lift: impl Fn(f64) -> T,
        refused: impl Fn(&str, Result<BandReading, BandRefusal>) -> (f64, f64),
        scalar: &str,
    ) {
        for (start, last) in [(f64::NAN, 1.0), (f64::INFINITY, 1.0), (0.0, f64::NAN)] {
            let line = (lift(start), lift(0.0), lift(0.0));
            let (read, _) = over_the_floor(line, (lift(0.0), lift(last)));
            let span = refused(&format!("{scalar}, {start} to {last}"), read);
            if last.is_finite() {
                assert_eq!(span, (0.0, last));
            }
        }
    }
    let boxed = |x: f64| Interval::from_f64(x);
    at(|x: f64| x, refused, "a point");
    at(boxed, refused, "a box");
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let _ = geom_core::sym::with_session(budget, || {
        at(Sym::<Interval>::from_f64, refused, "a symbolic box");
    });

    let (zero, one) = (boxed(0.0), boxed(1.0));
    let normal = Vec3::new(zero, zero, Interval::from_bounds(0.0, 2.0));
    let along = Vec3::new(one, zero, zero);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, along),
    };
    let line = Curve3::line(Point3::origin(), UnitVec3::checked(along));
    let read = Interval::within_band(Reader::EdgeOperand, &line, (zero, one), &plane, band());
    refused("a normal that may be zero", read);

    let any_height = Interval::from_bounds(0.0, f64::INFINITY);
    let (read, _) = over_the_floor((any_height, zero, zero), (zero, one));
    refused("a start at any height", read);
}

/// Whether each escalation on `log` is a terminal sliver.
fn slivers(log: &Recorded) -> Vec<bool> {
    log.escalations
        .iter()
        .map(|e| e.source.terminal_sliver)
        .collect()
}

/// The two ends of ten metres of line in either order, one held to
/// `[-1.5ε, 1.5ε]`, which decides nothing, and the other `rise` times `ε`
/// further up.
fn either_way(rise: f64) -> [(Result<BandReading, BandRefusal>, Recorded); 2] {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let open = Interval::from_bounds(-1.5 * eps, 1.5 * eps);
    let (near, far) = (point(0.0), point(10.0));
    [(near, far), (far, near)]
        .map(|params| over_the_floor((open, point(0.1 * rise * eps), point(0.0)), params))
}

/// **An end past the band decides alone**: the other end, which decides
/// nothing, leaves nothing on the log, whichever is asked first. Red where
/// an undecided end is asked before one that is off.
#[test]
fn an_end_past_the_band_decides_whatever_the_other_reads() {
    for (read, log) in either_way(20.0) {
        assert!(matches!(read, Ok(BandReading::Off { .. })), "{read:?}");
        assert_eq!(slivers(&log), [], "{log:?}");
        let answer = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        assert_eq!(
            answer.collect::<Vec<_>>(),
            [(WithinBandRead::Within.erased(), Sign::Positive)]
        );
    }
}

/// **A refusal names the end that ranks first, and logs that end alone**,
/// whichever is asked first: an end whose distance lies in the band's gap
/// at every member before one that decides nothing, since no smaller box
/// cures it; and an end measured past zero before one that is not, though
/// a smaller box may cure either. Its reading is a distance, over the plane
/// or under it. Red where the ends speak by place, or where an end under the
/// plane is told by its sign.
#[test]
fn a_refusal_names_the_end_that_no_smaller_box_decides() {
    for (rise, terminal) in [(4.0, true), (9.5, false), (-4.0, true), (-9.5, false)] {
        for (read, log) in either_way(rise) {
            let Err(BandRefusal::Gap(cause)) = read else {
                panic!("{rise}ε: the end in the gap speaks: {read:?}");
            };
            assert_eq!(cause.terminal_sliver, terminal, "{rise}ε: {cause:?}");
            assert_eq!(cause.margin, cause.margin.distance(), "{rise}ε: {cause:?}");
            assert_eq!(slivers(&log), [terminal], "{rise}ε: {log:?}");
        }
    }
}

/// **An end in the gap at every member speaks for the line only where the
/// other can be nowhere past the band**, whichever is asked first. The line
/// stands `4ε` off at one end:
///
/// - and from `0.5ε` to `9ε` at the other: no member is on or off, and no
///   smaller box decides it;
/// - and from `2ε` to `54ε` at the other: the upper half of the box is off
///   by that end alone, so the box divides.
///
/// Each is asked over the plane and under it.
///
/// Red where the end in the gap speaks whatever the other can read, or
/// where it never does.
#[test]
fn an_end_in_the_gap_speaks_only_where_the_other_is_short_of_the_band_s_edge() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let (near, far) = (point(0.0), point(10.0));
    let sides = [1.0, -1.0].map(|side| [(side, (near, far)), (side, (far, near))]);
    for (side, params) in sides.into_iter().flatten() {
        let line = |lo: f64, hi: f64, params| {
            let [a, b] = [lo, hi].map(|end| side * (end - 4.0) * 0.1 * eps);
            let rise = Interval::from_bounds(a.min(b), a.max(b));
            over_the_floor((point(side * 4.0 * eps), rise, point(0.0)), params)
        };
        for (lo, hi, terminal) in [(0.5, 9.0, true), (2.0, 54.0, false)] {
            let (read, log) = line(lo, hi, params);
            assert!(matches!(read, Err(BandRefusal::Gap(_))), "{read:?}");
            assert_eq!(slivers(&log), [terminal], "to {hi}ε: {log:?}");
        }
        let (read, _) = line(28.0, 54.0, params);
        assert!(matches!(read, Ok(BandReading::Off { .. })), "{read:?}");
    }
}

/// **A line off its plane between its ends is answered on a smaller box**:
/// it turns by `±2e-4` about a point a millimetre over the plane, five
/// metres from either end, so every member is off and neither end is off at
/// every member. Undecided over the box, and off over each half. Red where
/// the refusal is one that ends the division.
#[test]
fn a_line_turning_about_a_point_off_the_plane_is_off_on_a_smaller_box() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let over = |lo: f64, hi: f64| {
        let slope = Interval::from_bounds(lo, hi);
        over_the_floor((point(1e-3), slope, point(0.0)), (point(-5.0), point(5.0)))
    };
    let (read, log) = over(-2e-4, 2e-4);
    assert!(read.is_err(), "the premise: {read:?}");
    assert_eq!(slivers(&log), [false], "{log:?}");
    for (lo, hi) in [(-2e-4, 0.0), (0.0, 2e-4)] {
        let (read, _) = over(lo, hi);
        assert!(matches!(read, Ok(BandReading::Off { .. })), "{read:?}");
    }
}

/// **An end's refusal is told by the reading that refused it**: a chord
/// `2ε` off a plane that tilts by `0.3 ± 1e-9`. The classifier reads its
/// height off the expression, `2ε` over the root to rounding, and refuses it
/// in the band's gap; its number by the value alone is wide and holds zero.
/// Red where the gap is asked of the value.
#[test]
fn an_end_is_told_by_the_reading_that_refused_it() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let ((read, log), _) = geom_core::sym::with_session(budget, || {
        let (zero, one) = (S::zero(), S::one());
        let box_ = Interval::from_bounds(0.3 - 1e-9, 0.3 + 1e-9);
        let tilt = S::param_over(ParamSymbol::new(1), box_, 0.3 - 1e-9, 0.3 + 1e-9);
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(zero - tilt, zero, one),
                Vec3::new(one, zero, tilt),
            ),
        };
        let over = |x: S, y: S| Point3::new(x, y, tilt * x + S::from_f64(2e-9));
        let (line, length) = geom::Line::chord(over(one, zero), over(S::from_f64(2.0), one));
        geom_core::k_stats::detached(|| {
            let line = Curve3::Line(line);
            S::within_band(Reader::EdgeOperand, &line, (zero, length), &plane, band())
        })
    });
    let Err(BandRefusal::Gap(cause)) = read else {
        panic!("{read:?}");
    };
    assert!(cause.terminal_sliver, "{cause:?}");
    assert_eq!(slivers(log.recorded()), [true], "{log:?}");
}

/// **Each of the two ways an end's height is read is needed**
/// ([`super::line_height`]). Both lines lie in their plane at every member.
///
/// - The end of the first runs from 50 m to 100 m along it. The height
///   that meets the parameter in each coordinate is tens of metres wide.
/// - The plane of the second turns by `1e-9` about a point 10 m along the
///   line, and the span is a millimetre either side of that point. The
///   height that meets the normal in the start and in the slope is `2e-8`
///   wide, where the ends stand `1e-12` off.
///
/// Red with either way left out.
#[test]
fn an_end_is_read_by_the_way_that_meets_what_moves_once() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let vec = |[x, y, z]: [Interval; 3]| Vec3::new(x, y, z);
    let (zero, one) = (point(0.0), point(1.0));
    let within = |[start, along, normal]: [[Interval; 3]; 3], params| {
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(zero, zero, zero), vec(normal), vec(along)),
        };
        let line = Curve3::line(Point3::origin() + vec(start), UnitVec3::checked(vec(along)));
        let read = Interval::within_band(Reader::EdgeOperand, &line, params, &plane, band());
        assert!(matches!(read, Ok(BandReading::Within { .. })), "{read:?}");
    };
    let along = [point(0.6), point(0.8), zero];
    let normal = [point(0.8), point(-0.6), zero];
    within(
        [[zero; 3], along, normal],
        (zero, Interval::from_bounds(50.0, 100.0)),
    );
    let turning = [Interval::from_bounds(-1e-9, 1e-9), zero, one];
    within(
        [[point(-10.0), zero, zero], [one, zero, zero], turning],
        (point(9.999), point(10.001)),
    );
}
