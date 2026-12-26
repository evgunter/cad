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

/// The `x` axis over 5 mm and a polyline of three legs that crosses it at
/// `0.4 mm` and comes back to a corner `h` short of it at `1 mm`, from where its
/// last leg, `2.7 mm` long, leaves at the slope `lean`. The knots go by the legs'
/// lengths, but that the last leg runs `slow` times slower. How many meetings
/// each order lists where it answers, and how many readings it leaves open.
fn beside<T: StoresFoot>(degree: usize, (lean, slow): (f64, f64), h: T) -> [(Option<usize>, usize); 2] {
    let k = T::from_f64;
    let corners = [
        [k(3e-4), k(-8e-4)],
        [k(5e-4), k(8e-4)],
        [k(1e-3), h],
        [k(3.7e-3), h + k(lean * 2.7e-3)],
    ];
    let long = [1.612e-3, 9.43e-4, 2.7e-3 * slow];
    let knots = [0.0, long[0], long[0] + long[1], long[0] + long[1] + long[2]];
    let bent = polyline(degree, &knots, &corners);
    let axis = Curve3::line(
        Point3::new(k(0.0), k(0.0), k(0.0)),
        UnitVec3::squared(Vec3::new(k(1.0), k(0.0), k(0.0))),
    );
    let (a, b) = (
        Span::new(&axis, (k(0.0), k(5e-3))),
        Span::new(&bent, (k(knots[0]), k(knots[3]))),
    );
    let band = Band::new(Z, E).unwrap();
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let bracket = Bracket::open();
        let met = meet(a, b, band).ok().map(|m| m.points.len());
        (met, bracket.finish().escalations.len())
    })
}

/// **A corner in the band's gap is not answered over**: 0.6 mm from the one
/// crossing, a corner that stands two to eight zeros off the other curve is
/// neither a meeting nor clear, so the pair refuses. At thirty zeros it is no
/// meeting. Red where a leg's pair polishes over the corner to the crossing, and
/// the leg is settled for holding no two points within the zero.
#[test]
fn a_corner_in_the_gap_of_the_band_is_not_answered_over() {
    let mut wrong = std::collections::BTreeMap::<String, Vec<String>>::new();
    for degree in 1..=3 {
        for lean in [2e-6, 2e-5, 2e-4, 2e-3, 0.1, 1.0] {
            for slow in [1.0, 3.0, 10.0, 1e2, 1e3, 1e5] {
                for (met, _) in beside::<f64>(degree, (lean, slow), 30.0 * Z) {
                    assert!(met.is_none() || met == Some(1), "{met:?}");
                }
                for gap in [1.5, 2.0, 3.0, 5.0, 8.0] {
                    for (met, _) in beside::<f64>(degree, (lean, slow), gap * Z) {
                        if met.is_some() {
                            wrong.entry(format!("lean {lean:e}, {slow} times slower")).or_default().push(format!("{degree}/{gap}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "answered: {wrong:#?}");
}

/// **A box that closes answers as every member does**: the same corner, its
/// height boxed inside the band's gap.
#[test]
fn a_box_about_a_corner_in_the_gap_answers_as_its_members_do() {
    let (mut wrong, mut closed) = (Vec::new(), 0);
    for degree in 1..=3 {
        for lean in [2e-5, 2e-4, 2e-3, 0.1] {
            for slow in [3.0, 10.0, 1e2, 1e3, 1e5] {
                for (lo, hi) in [(1.2, 1.7), (1.4, 2.1), (1.9, 2.1), (2.0, 8.0), (4.5, 5.5), (7.0, 9.0)] {
                    let boxed = beside::<Interval>(degree, (lean, slow), Interval::from_bounds(lo * Z, hi * Z));
                    for (order, read) in boxed.into_iter().enumerate() {
                        if read.0.is_none() || read.1 > 0 {
                            continue;
                        }
                        closed += 1;
                        let member = |k: usize| lo + (hi - lo) * k as f64 / 20.0;
                        let says = |k| beside::<f64>(degree, (lean, slow), member(k) * Z)[order].0;
                        let other = (0..=20).filter(|&k| says(k) != read.0).count();
                        if other > 0 {
                            wrong.push((degree, lean, slow, (lo, hi), order, read, other));
                        }
                    }
                }
            }
        }
    }
    println!("{closed} boxes close");
    assert!(wrong.is_empty(), "{} of {closed}: {wrong:#?}", wrong.len());
}

/// **A corner within the zero is a second meeting**: the same pose, the corner
/// half a zero off, or nine tenths. Both meetings are listed, or the pair refuses.
/// Red where the leg is settled for standing any distance off, short of the zero.
#[test]
fn a_corner_within_the_zero_is_not_lost() {
    for degree in 1..=3 {
        for lean in [2e-5, 2e-4, 2e-3, 0.1] {
            for slow in [3.0, 10.0, 1e2, 1e3, 1e5] {
                for gap in [0.0, 0.5, 0.9] {
                    for (met, _) in beside::<f64>(degree, (lean, slow), gap * Z) {
                        assert!(met.is_none_or(|n| n == 2), "{degree}, {lean:e}, {slow}, {gap}: {met:?}");
                    }
                }
            }
        }
    }
}
