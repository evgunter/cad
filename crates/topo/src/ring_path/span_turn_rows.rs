//! **[`span_reading`] against a parameter named a turn from its copy.** At
//! `Interval`, a circle's or a section arc's parameter is named about
//! its span's middle (`Conic::param_in`, `Oval::param`), and a box that
//! reaches across the middle's antipode is named on one copy whole. On a
//! near-full arc the antipode is the middle of the arc's gap, so a box
//! that starts in the gap and reaches past the start end a turn away is
//! named past the stop end, while some of its points lie inside the
//! span. A reading decided outside there is a wrong answer: the parity
//! passes over a crossing the box may hold.

use super::*;
use core::f64::consts::TAU;
use geom_core::{Band, Interval, Tol};

fn iv(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The unit circle about `z` at `Interval`, over `span`.
fn arc(span: (f64, f64)) -> CircleArc<Interval> {
    let p = |x, y, z| Point3::new(iv(x), iv(y), iv(z));
    let v = |x, y, z| Vec3::new(iv(x), iv(y), iv(z));
    CircleArc {
        circle: geom::Circle::new(
            geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(iv(1.0)),
        ),
        span: (iv(span.0), iv(span.1)),
    }
}

/// The box holding the unit circle's points at angles `a` and `b`.
fn hull(a: f64, b: f64) -> Point3<Interval> {
    let (sa, ca) = a.sin_cos();
    let (sb, cb) = b.sin_cos();
    let h = |x: f64, y: f64| Interval::from_bounds(x.min(y), x.max(y));
    Point3::new(h(ca, cb), h(sa, sb), iv(0.0))
}

/// A near-full arc `(0, τ − g)`, and boxes from just past its stop end
/// across the gap to `reach` past its start end a turn away: each holds
/// the circle's point at `reach`, inside the span, so it may not be
/// decided outside (a straddle, or an
/// escalation, is the honest answer).
#[test]
fn a_box_across_a_near_full_arcs_gap_is_not_read_outside() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    for gap in [0.2, 0.05] {
        let span = (0.0, TAU - gap);
        let a = arc(span);
        for (past_stop, reach) in [(0.01, 0.1), (0.3 * gap, 0.02), (0.45 * gap, 0.5)] {
            let x = hull(span.1 + past_stop, TAU + reach);
            let t = a.param(x);
            let reading = span_reading(&a.carrier(), t, a.span, a.circle.radius(), iv(0.0), band);
            assert!(
                reading != Ok(Sign::Negative),
                "gap {gap}, from {past_stop} past the stop to {reach} past the start: \
                 named {t:?}, read {reading:?}, but the box holds the point at {reach}, \
                 inside the span"
            );
        }
    }
}

/// **A parameter in the gap an arc leaves is recorded alike in every lane**,
/// at the antipode of the arc's middle, where its two copies are as near as
/// each other, and at the arc's ends, a rounding either side of them. Red
/// where each end is a reading of its own: at the antipode rounding then
/// says which end the parameter is past. Red at the ends too where the
/// parameter is named on the turn from the start.
#[test]
fn a_parameter_in_an_arcs_gap_is_recorded_alike_in_every_lane() {
    use geom_core::k_stats::Bracket;
    fn read<T: Decide>(t: f64, (t0, t1): (f64, f64)) -> (Result<Sign, ()>, Vec<String>) {
        let k = T::from_f64;
        let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
        let circle = geom::Circle::new(
            geom::Frame::new(Point3::origin(), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(k(1.0)),
        );
        let carrier = geom::Curve3::Circle(circle);
        let span = (k(t0), k(t1));
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        // Named as every reader of an arc names it.
        let t = carrier.branch_near(k(t), geom::mid_param(span.0, span.1));
        let bracket = Bracket::open();
        let got = span_reading(&carrier, t, span, k(1.0), k(0.0), band).map_err(|_| ());
        let log = bracket.finish();
        let said = log
            .verdicts
            .iter()
            .map(|v| format!("{}:{:?}", v.predicate, v.sign));
        (got, said.collect())
    }
    for i in 0..200 {
        let t0 = -1.0 + 0.011 * f64::from(i);
        let t1 = t0 + 0.3 + 0.027 * f64::from(i);
        let gap = t0 + TAU - t1;
        for (t, want) in [
            (t1 + 0.5 * gap, Sign::Negative),
            (t1 + 0.2 * gap, Sign::Negative),
            (0.5 * (t0 + t1), Sign::Positive),
            (t0, Sign::Zero),
            (t0 - 1e-15, Sign::Zero),
            (t0 + TAU, Sign::Zero),
            (t1, Sign::Zero),
            (t1 + 1e-15, Sign::Zero),
        ] {
            let at = read::<f64>(t, (t0, t1));
            assert_eq!(at.0, Ok(want), "{t} of ({t0}, {t1})");
            assert_eq!(at, read::<Interval>(t, (t0, t1)), "{t} of ({t0}, {t1})");
        }
    }
}
