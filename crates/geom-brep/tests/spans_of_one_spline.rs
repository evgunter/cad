//! **Two spans of one spline, or of two nets nearly one**: a crossing
//! beside the run they share is part of the answer, and nets that do not
//! decide refuse no pair whose spans share no parameters.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_brep::curve_pair::{AsOne, Hit, MeetRefusal, Meetings, Span, meet};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{Band, Interval, Point3, Sym, SymBudget, SymRetry, SymRules};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The clamped spline of degree `d` over uniform knots, weights one.
fn spline<T: StoresFoot>(d: usize, control: Vec<Point3<T>>) -> Curve3<T> {
    let inner = control.len() - d;
    let mut k = vec![0.0; d + 1];
    k.extend((1..inner).map(|i| i as f64 / inner as f64));
    k.extend(vec![1.0; d + 1]);
    let knots = Knots::from(KnotVector::clamped(k, d).unwrap()).fixture_at(T::from_f64);
    let weights = vec![T::one(); control.len()];
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
}

fn points(c: &[[f64; 3]]) -> Vec<Point3<f64>> {
    c.iter().map(|&[x, y, z]| Point3::new(x, y, z)).collect()
}

/// A cubic that crosses itself at `t = 0.067` and `0.933`.
fn looped() -> Curve3<f64> {
    spline(
        3,
        points(&[[0.0; 3], [3.0, 2.0, 0.0], [-2.0, 2.0, 0.0], [1.0, 0.0, 0.0]]),
    )
}

/// **A run beside a crossing is not the whole answer.** Two simple arcs of
/// one self-crossing cubic, over `(0, 0.6)` and `(0.4, 1)`: they share the
/// run `(0.4, 0.6)`, and the first's `0.067` crosses the second's `0.933`.
/// A settled answer holds that crossing. Red where the run answers
/// alone.
#[test]
fn a_run_beside_a_crossing_settles_only_with_the_crossing() {
    let (c, d) = (looped(), looped());
    let met = meet(
        &Span::new(&c, (0.0, 0.6)),
        &Span::new(&d, (0.4, 1.0)),
        band(),
    );
    let crosses = |met: &Meetings<f64>| {
        met.every().any(|m| {
            matches!((m.on_a, m.on_b), (Hit::On { t, .. }, Hit::On { t: u, .. })
                if (t - 0.067).abs() < 1e-3 && (u - 0.933).abs() < 1e-3)
        })
    };
    assert!(
        met.as_ref().map_or(true, crosses),
        "settled without the crossing: {met:?}"
    );
}

fn answered<T: StoresFoot>(met: &Result<Meetings<T>, MeetRefusal<T>>, n: usize, label: &str) {
    match met {
        Ok(m) => {
            assert_eq!(m.points.len(), n, "{label}");
            assert!(matches!(m.as_one(), AsOne::Two), "{label}: a run");
        }
        Err(r) => panic!("{label}: the pair settles: {:?}", r.fault),
    }
}

/// **A net in the band's gap refuses no pair its spans settle.** Two zigzags
/// whose last control point alone differs, by `5e-9`, over spans that point
/// does not reach: apart, and abutting at one corner. And two cubics `5e-9`
/// apart over spans half a metre from each other. Red
/// where the nets are asked before the spans' common parameters, which
/// escalates each on `geom_brep::PairWalkRead::OneSpline`.
#[test]
fn a_net_in_the_gap_leaves_spans_that_share_no_run_to_the_walk() {
    let zig = [
        [0.0; 3],
        [1.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [4.0, 0.0, 0.0],
    ];
    let mut far = zig;
    far[4][2] = 5e-9;
    let (a, b) = (spline(1, points(&zig)), spline(1, points(&far)));
    let read = |sa, sb| meet(&Span::new(&a, sa), &Span::new(&b, sb), band());
    answered(&read((0.0, 0.2), (0.3, 0.45)), 0, "apart");
    answered(&read((0.0, 0.2), (0.2, 0.45)), 1, "abutting");
    let base = [[0.0; 3], [1.0, 1.0, 0.0], [2.0, -1.0, 0.0], [3.0, 0.0, 0.0]];
    let lifted = base.map(|[x, y, _]| [x, y, 5e-9]);
    let (a, b) = (spline(3, points(&base)), spline(3, points(&lifted)));
    let met = meet(
        &Span::new(&a, (0.0, 0.3)),
        &Span::new(&b, (0.7, 1.0)),
        band(),
    );
    answered(&met, 0, "two cubics");
}

/// **Over a box, two rails on two parameters read apart where they are
/// apart.** Feet at `p = 0.5 ± 0.01` and `q = 0.505 ± 0.01` m, one head, the
/// first rail's lower part against the second's upper. The nets'
/// difference `p − q` holds zero over the box, so red where they are asked
/// of spans that share no parameters.
#[test]
fn two_boxed_rails_over_spans_apart_are_read_apart() {
    type Boxed = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (met, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let param =
            |n, lo, hi| Sym::param_over(ParamSymbol::new(n), Interval::from_bounds(lo, hi), lo, hi);
        let f = <Boxed as geom_core::Real>::from_f64;
        let rail = |x: Boxed| {
            spline(
                1,
                vec![
                    Point3::new(x, f(0.0), f(0.0)),
                    Point3::new(f(1.0), f(0.0), f(1.0)),
                ],
            )
        };
        let (a, b) = (rail(param(1, 0.49, 0.51)), rail(param(2, 0.495, 0.515)));
        meet(
            &Span::new(&a, (f(0.0), f(0.3))),
            &Span::new(&b, (f(0.7), f(1.0))),
            band(),
        )
    });
    answered(&met, 0, "two parameters");
}

/// **Over a box too, a crossing where the run ends is not lost.** The
/// self-crossing cubic moved by `p = 0 ± 1e-3` m along `x`, whole, against
/// its copy over `(0, t)`, `t` the crossing's first parameter: they share the
/// run `(0, t)`, and the first comes back to the run's end at `1 − t`. A
/// settled answer holds that crossing; a refusal is an answer too. Red where
/// a return to the cut is decided off by the gap at a seed no search proved
/// a foot.
#[test]
fn a_crossing_where_the_run_ends_is_not_lost_over_a_box() {
    type Boxed = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let t = 0.5 - 0.1875f64.sqrt();
    let (said, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let f = <Boxed as geom_core::Real>::from_f64;
        let half = 1e-3;
        let p = Sym::param_over(
            ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        let cubic = || {
            let net = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
            let at = |[x, y]: [f64; 2]| Point3::new(f(x) + p, f(y), f(0.0));
            spline(3, net.map(at).to_vec())
        };
        let (c, d) = (cubic(), cubic());
        meet(
            &Span::new(&c, (f(0.0), f(1.0))),
            &Span::new(&d, (f(0.0), f(t))),
            band(),
        )
        .map(|met| match met.as_one() {
            AsOne::Two => 0,
            AsOne::One { beside, .. } => beside.len(),
        })
    });
    assert!(
        said.as_ref().map_or(true, |&beside| beside > 0),
        "settled without the crossing: {said:?}"
    );
}
