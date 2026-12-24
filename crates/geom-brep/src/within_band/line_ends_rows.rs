//! Rows of a line against a plane read at its two ends
//! ([`super::line_ends_lie`]).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Decide, Interval, MarginDiag, ParamSymbol, Point3, Real, Sym,
    SymBudget, UnitVec3, Vec3,
};

use super::{BandReading, BandRefusal, WithinBandRead, edge_operand};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The first escalation a reading logs: its predicate, and whether it is
/// a terminal sliver.
type First = Option<(&'static str, bool)>;

/// The line from `(0, 0, start)` along `x`, rising `rise` a metre, against
/// the plane `z = floor`, over `params`: its answer and first escalation.
fn over_the_floor<T: Decide + Bounds + CertifiedEnclosure>(
    (start, rise, floor): (T, T, T),
    params: (T, T),
) -> (Result<BandReading, BandRefusal>, First) {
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
    let (read, recorded) =
        geom_core::k_stats::detached(|| edge_operand(&line, params, &plane, band()));
    let first = recorded
        .recorded()
        .escalations
        .first()
        .map(|e| (e.predicate(), e.source.terminal_sliver));
    (read, first)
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
    let (read, first) = over_the_floor((start, point(0.0), point(0.0)), (point(0.0), point(1.0)));
    assert!(matches!(read, Err(BandRefusal::Gap(_))), "{read:?}");
    assert_eq!(first, Some((WithinBandRead::LineEnd.key(), false)));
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
