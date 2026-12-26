//! **Review rows of PR 11050, third review**: poses of ordinary size whose
//! undecided corner is settled unread since a piece is cut at its crease.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::fixture as fx;
use geom_core::{Band, Interval, Point3, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

fn polyline<T: StoresFoot>(degree: usize, knots: &[f64], corners: &[[T; 2]]) -> Curve3<T> {
    let (n, d) = (corners.len(), degree);
    let mut net = vec![corners[0]];
    let mut run = vec![knots[0]; d + 1];
    for k in 1..n {
        for s in 1..=d {
            let f = T::from_f64(s as f64) / T::from_f64(d as f64);
            let part = |c: usize| corners[k - 1][c] * (T::one() - f) + corners[k][c] * f;
            net.push(if s == d { corners[k] } else { [part(0), part(1)] });
        }
        run.extend(core::iter::repeat_n(knots[k], d));
    }
    run.push(knots[n - 1]);
    let knots = Knots::<f64>::from(KnotVector::clamped(run, d).unwrap()).fixture_at(|x| fx::<T>(x));
    let weights = vec![T::one(); net.len()];
    let net = net.into_iter().map(|[x, y]| Point3::new(x, y, T::zero())).collect();
    Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(knots, net, weights).unwrap()))
}

/// The `x` axis over `[-1, 4]` and a polyline that crosses it at `x = 0` and
/// comes back to a corner `h` short of it at `x = 2`: how many meetings each
/// order lists where it answers, and how many readings it leaves open.
fn beside<T: StoresFoot>(degree: usize, knots: &[f64], h: T) -> [(Option<usize>, usize); 2] {
    let k = T::from_f64;
    let corners = [[k(-1.0), k(-1.0)], [k(1.0), k(1.0)], [k(2.0), h], [k(3.0), k(1.5)]];
    let bent = polyline(degree, knots, &corners);
    let axis = Curve3::line(Point3::new(k(0.0), k(0.0), k(0.0)), UnitVec3::squared(Vec3::new(k(1.0), k(0.0), k(0.0))));
    let (a, b) = (
        Span::new(&axis, (k(-1.0), k(4.0))),
        Span::new(&bent, (k(knots[0]), k(knots[3]))),
    );
    let band = Band::new(Z, E).unwrap();
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let bracket = Bracket::open();
        let met = meet(a, b, band).ok().map(|m| m.points.len());
        (met, bracket.finish().escalations.len())
    })
}

/// **A corner in the band's gap is not answered over**: metres from the one
/// crossing, a corner that stands two to eight zeros off the other curve is
/// neither a meeting nor clear, so the pair refuses. At no gap it is a second
/// meeting, and at thirty zeros it is none. Red where a leg's pair polishes over
/// the corner to the crossing and the leg is then settled for holding no two
/// points within the zero.
#[test]
fn a_corner_in_the_gap_of_the_band_is_not_answered_over() {
    let mut wrong = Vec::new();
    for degree in 1..=3 {
        for knots in [[0.0, 1.0, 2.0, 3.0], [0.0, 0.3, 0.7, 1.9], [0.0, 0.71, 0.83, 1.0]] {
            for (gap, right) in [(0.0, Some(2)), (30.0, Some(1))] {
                for (met, _) in beside::<f64>(degree, &knots, gap * Z) {
                    assert!(met.is_none() || met == right, "{degree} {knots:?} {gap}: {met:?}");
                }
            }
            for gap in [1.5, 2.0, 3.0, 5.0, 8.0] {
                for (order, (met, _)) in beside::<f64>(degree, &knots, gap * Z).into_iter().enumerate() {
                    if met.is_some() {
                        wrong.push((degree, knots, gap, order, met));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} answered: {wrong:?}", wrong.len());
}

/// The same over a box about the corner's height, five zeros give or take two:
/// a certificate here would hold no undecided reading.
#[test]
fn a_box_about_a_corner_in_the_gap_is_left_open() {
    let h = Interval::from_bounds(3.0 * Z, 7.0 * Z);
    for read in beside::<Interval>(1, &[0.0, 1.0, 2.0, 3.0], h) {
        assert!(read.0.is_none() || read.1 > 0, "closed: {read:?}");
    }
}
