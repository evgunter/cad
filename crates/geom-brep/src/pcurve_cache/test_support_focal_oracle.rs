//! A rigorous oracle for a cone focal image's true miss, for this
//! crate's rows and, through `test-support`, its integration tests.

use super::{Channel, FocalImage};
use geom::{Curve3, Surface};
use geom_core::{Interval, Real};

/// **A rigorous floor under a cone focal image's true miss** over
/// `span`: at 129 stations and narrowed toward the two largest, the distance of the chart's point at the
/// image from the carrier's, each evaluated at `Interval` from the
/// stored doubles, its lower end. The azimuth reads Kepler's relation
/// re-posed, `1 − β·cos E = (1 − β) + 2β·sin²(E/2)`, and the slant and
/// the carrier read through their anchor's offsets, so no enclosure
/// carries a cancellation's width (a plain `f64` sample near a parabola
/// is off by about `u/(1 − β)` of the slant, and judges nothing there).
/// The true sup is at least the largest station's.
pub fn cone_truth_floor(
    image: &FocalImage<f64>,
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    span: (f64, f64),
) -> f64 {
    cone_truth_bounds(image, carrier, surface, span).0
}

/// [`cone_truth_floor`] and, beside it, the largest upper end of its
/// stations' enclosures: an estimate of the true miss from above at the
/// stations (not a bound between them), wide where the stored doubles'
/// own coordinates are, for a row that asks the miss be well inside a
/// band before it asks a certificate.
pub fn cone_truth_bounds(
    image: &FocalImage<f64>,
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    (t0, t1): (f64, f64),
) -> (f64, f64) {
    // from_f64: concrete — the stored doubles and the oracle's stations, each exact as a point
    let iv = Interval::from_f64;
    let embed = geom_core::lift::Embed;
    let chart: Surface<Interval> = surface.fixture_at(embed);
    let curve: Curve3<Interval> = carrier.fixture_at(embed);
    let Channel::Along(slant) = image.second else {
        unreachable!("a cone section's slant is its height")
    };
    let slant = slant.fixture_at(&embed);
    let beta = iv(image.beta);
    let at = |t: f64| {
        let e = iv(t) - iv(image.t0);
        let (se, _) = e.sin_cos();
        let (sh, _) = (e * iv(0.5)).sin_cos();
        let lead = (beta * se).atan2((iv(1.0) - beta) + beta * sh.powi(2) * iv(2.0));
        let u = iv(image.u0) + iv(image.sense) * (e + lead * iv(2.0));
        let point = chart.eval(u, slant.at(iv(t)));
        (point - curve.eval(iv(t))).norm()
    };
    let stations: Vec<f64> = (0..=128)
        .map(|i| t0 + (t1 - t0) * f64::from(i) / 128.0)
        .collect();
    let reads: Vec<Interval> = stations.iter().map(|&t| at(t)).collect();
    let floors: Vec<f64> = reads
        .iter()
        .map(|&d| geom_core::test_support::RawEnds::lo(d))
        .collect();
    let top = reads
        .iter()
        .map(|&d| geom_core::test_support::RawEnds::hi(d))
        .fold(0.0, f64::max);
    let mut best = floors.iter().copied().fold(0.0, f64::max);
    // Each of the two largest stations' neighbourhoods narrowed by
    // thirds toward its peak; every point read is a floor.
    let mut order: Vec<usize> = (0..floors.len()).collect();
    order.sort_by(|&i, &j| floors[j].total_cmp(&floors[i]));
    for &i in order.iter().take(2) {
        let (mut lo, mut hi) = (stations[i.saturating_sub(1)], stations[(i + 1).min(128)]);
        for _ in 0..40 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            let (d1, d2) = (
                geom_core::test_support::RawEnds::lo(at(m1)),
                geom_core::test_support::RawEnds::lo(at(m2)),
            );
            best = best.max(d1).max(d2);
            if d1 < d2 {
                lo = m1;
            } else {
                hi = m2;
            }
        }
    }
    (best, top.max(best))
}
