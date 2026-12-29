//! **A closed chart's net repeated over the laps a face touches**, for a
//! reader that reads one net over one knot domain: the volume lane and the
//! clearance engine, on a bracketed net
//! ([`crate::props::quad::trim_in_cover`], [`crate::props::quad::face_in_cover`]),
//! and the mesher, on the net itself ([`chart_over`]). Which laps a face
//! touches is read once for all three ([`laps_touched`]).
//!
//! The repeated net holds each lap's own knots and rows, moved, and at each
//! seam between two laps one knot of the degree's multiplicity and one row,
//! which stands for the two boundary rows that close in the band: a C⁰
//! crease, as nothing says the wall is smooth across its seam.

use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Decide, Point3};

use super::laps::{Laps, laps};
use crate::ssi::ChartAxis;

/// The most laps one face is read over (D9): a boundary that touches more is
/// no face's.
// work-bound: cap — a boundary that touches more has no cover, and the quadrature and the mesh refuse its face
pub(crate) const COVER_LAPS: i32 = 16;

/// The laps the coordinates `[lo, hi]` touch, first and last, less one they
/// only graze: they end on that lap's line, or past it by a run `within`
/// holds. `None` over more laps than [`COVER_LAPS`].
pub(crate) fn touched(
    laps: Laps,
    (lo, hi): (f64, f64),
    within: impl Fn(f64) -> bool,
) -> Option<(i32, i32)> {
    let grazes = |over: f64| over <= 0.0 || within(over);
    let (mut from, mut to) = (laps.lap(lo), laps.lap(hi));
    if from < to && grazes(laps.line(from + 1) - lo) {
        from += 1;
    }
    if from < to && grazes(hi - laps.line(to)) {
        to -= 1;
    }
    (to.saturating_sub(from) < COVER_LAPS).then_some((from, to))
}

/// A face touches more laps than any has ([`COVER_LAPS`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooManyLaps;

/// **The laps of `chart`'s channel `axis` that the coordinates `reach`
/// touch**, first and last, less one they pass into by no more than the
/// band's zero in metres. `None` where the channel does not close.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the volume lane's, the clearance
// engine's and the mesher's one reading of a face's laps, never formed at a dual
pub(crate) fn laps_touched<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    reach: (f64, f64),
    band: Band,
) -> Result<Option<(Laps, i32, i32)>, TooManyLaps> {
    let Some(laps) = laps(chart, axis, band) else {
        return Ok(None);
    };
    let (from, to) = touched(laps, reach, grazes(chart, axis, band)).ok_or(TooManyLaps)?;
    Ok(Some((laps, from, to)))
}

/// **Whether a run along `axis` of `chart` is nothing at `band`**: no longer
/// than the band's zero in metres, at most, or no run at all. A face that
/// passes an end of the domain by such a run ends on it.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the one reading of whether a
// face touches a seam or passes it, never formed at a dual
pub(crate) fn grazes<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    band: Band,
) -> impl Fn(f64) -> bool {
    let metres = metres_along(chart, axis);
    move |run| run <= 0.0 || metres(run) <= band.zero()
}

/// The metres a run along `axis` of `chart` covers, at most.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the volume lane's and the
// mesher's one meter of a run past a lap, never formed at a dual
pub(crate) fn metres_along<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
) -> impl Fn(f64) -> f64 {
    let metres = crate::ssi::certify::escape_meter(chart);
    move |run| match axis {
        ChartAxis::U => metres((run, 0.0)),
        ChartAxis::V => metres((0.0, run)),
    }
}

/// Why a net is not repeated ([`repeat_rows`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoRepeat {
    /// The seam's two rows differ in weight.
    SeamWeights,
    /// The repeated knots are no knot vector.
    Knots,
}

/// A net repeated along its first channel: that channel's knots, and the
/// control and the weights, row-major.
type Repeated<P, W> = (KnotVector, Vec<P>, Vec<W>);

/// The net of first-channel degree and knot runs, clamps included, and rows of
/// `nv` points, repeated over the laps `from ..= to` of `laps`: `seam` the
/// point that stands for a lap's last and the next one's first, `same`
/// whether their two weights are one.
///
/// # Errors
///
/// [`NoRepeat`].
pub(crate) fn repeat_rows<P: Copy, W: Copy>(
    (degree, runs, nv): (usize, &[(f64, usize)], usize),
    (net, net_weights): (&[P], &[W]),
    (laps, from, to): (Laps, i32, i32),
    (seam, same): (impl Fn(P, P) -> P, impl Fn(W, W) -> bool),
) -> Result<Repeated<P, W>, NoRepeat> {
    let [_, inner @ .., _] = runs else {
        return Err(NoRepeat::Knots);
    };
    let end = net.len() - nv;
    let mut ends = net_weights[..nv].iter().zip(&net_weights[end..]);
    if !ends.all(|(&a, &b)| same(a, b)) {
        return Err(NoRepeat::SeamWeights);
    }
    let mut knots = vec![laps.line(from); degree + 1];
    let mut control = net[..nv].to_vec();
    let mut weights = net_weights[..nv].to_vec();
    for n in from..=to {
        for &(k, m) in inner {
            knots.extend(core::iter::repeat_n(laps.lifted(k, n), m));
        }
        control.extend_from_slice(&net[nv..end]);
        weights.extend_from_slice(&net_weights[nv..end]);
        let last = net[end..].iter().zip(&net[..nv]);
        control.extend(last.map(|(a, b)| if n == to { *a } else { seam(*a, *b) }));
        weights.extend_from_slice(&net_weights[end..]);
        let held = if n == to { degree + 1 } else { degree };
        knots.extend(core::iter::repeat_n(laps.line(n + 1), held));
    }
    let knots = KnotVector::clamped(knots, degree).map_err(|_| NoRepeat::Knots)?;
    Ok((knots, control, weights))
}

/// **A closed chart over the laps a face touches** ([`chart_over`]): its net
/// repeated, and the laps it is repeated over in each channel, first and
/// last.
#[derive(Clone, Debug)]
pub struct ChartOver {
    net: NurbsSurface<f64>,
    laps: [Option<(Laps, i32, i32)>; 2],
}

impl ChartOver {
    /// The repeated net.
    #[must_use]
    pub fn net(&self) -> &NurbsSurface<f64> {
        &self.net
    }

    /// **The rectangle `[u, v]` of the chart's knot domain in every lap**,
    /// the chart's own patch there. A corner on a knot or a side of the
    /// domain is on the repeated net's, to the bit.
    #[must_use]
    pub fn copies(&self, [u, v]: [(f64, f64); 2]) -> Vec<[(f64, f64); 2]> {
        let along = |laps: Option<(Laps, i32, i32)>, x: (f64, f64)| match laps {
            None => vec![x],
            Some((laps, from, to)) => (from..=to)
                .map(|n| (laps.lifted(x.0, n), laps.lifted(x.1, n)))
                .collect::<Vec<_>>(),
        };
        let vs = along(self.laps[1], v);
        along(self.laps[0], u)
            .into_iter()
            .flat_map(|u| vs.iter().map(move |&v| [u, v]))
            .collect()
    }
}

/// **`chart` over the window `[(u_lo, u_hi), (v_lo, v_hi)]` of its cover**:
/// its net repeated over the laps the window touches ([module docs](self)),
/// or `None` where the chart's own knot domain holds the window, to the
/// band's zero past a seam. An open channel is left as it is.
///
/// The seam's row is the middle of the two boundary rows, so the surface is
/// the chart's to half the seam's gap, which is under the band's zero. A knot
/// moved a lap on rounds, and the net is not cut for it as the volume lane's
/// is, so beside such a knot the surface is off by rounding too, about 1e-15
/// of its size. A mesher that reads this net charges neither.
///
/// # Errors
///
/// What the chart is where its net does not repeat: over more laps than a
/// face has, or with a seam's two rows of different weights.
pub fn chart_over(
    chart: &NurbsSurface<f64>,
    window: [(f64, f64); 2],
    band: Band,
) -> Result<Option<ChartOver>, &'static str> {
    let mut over: Option<ChartOver> = None;
    for (axis, reach) in [ChartAxis::U, ChartAxis::V].into_iter().zip(window) {
        let domain = match axis {
            ChartAxis::U => chart.knot_values_u().domain(),
            ChartAxis::V => chart.knot_values_v().domain(),
        };
        if domain.0 <= reach.0 && reach.1 <= domain.1 {
            continue;
        }
        let Some((laps, from, to)) = laps_touched(chart, axis, reach, band)
            .map_err(|TooManyLaps| "a face over more laps of its closed chart than a face has")?
        else {
            continue;
        };
        if (from, to) == (0, 0) {
            continue;
        }
        let net = over.as_ref().map_or(chart, ChartOver::net);
        let laps = (laps, from, to);
        over = Some(match axis {
            ChartAxis::U => ChartOver {
                net: repeated_u(net, laps)?,
                laps: [Some(laps), None],
            },
            ChartAxis::V => ChartOver {
                net: repeated_u(&net.transposed(), laps)?.transposed(),
                laps: [over.as_ref().and_then(|o| o.laps[0]), Some(laps)],
            },
        });
    }
    Ok(over)
}

fn repeated_u(
    net: &NurbsSurface<f64>,
    laps: (Laps, i32, i32),
) -> Result<NurbsSurface<f64>, &'static str> {
    const KNOTS: &str = "a closed chart whose knots do not repeat past its seam";
    let middle = |a: Point3<f64>, b: Point3<f64>| {
        Point3::new(
            geom::mid_param(a.x, b.x),
            geom::mid_param(a.y, b.y),
            geom::mid_param(a.z, b.z),
        )
    };
    let ku = net.knot_values_u();
    let runs: Vec<_> = ku.runs().collect();
    let (knots, control, weights) = repeat_rows(
        (ku.degree(), &runs, net.control_counts().1),
        (net.control(), net.weights()),
        laps,
        (middle, |a: f64, b: f64| a.to_bits() == b.to_bits()),
    )
    .map_err(|why| match why {
        NoRepeat::SeamWeights => {
            "a closed chart whose seam's two rows differ in weight, past its seam"
        }
        NoRepeat::Knots => KNOTS,
    })?;
    NurbsSurface::new(knots, net.knot_values_v().clone(), control, weights).map_err(|_| KNOTS)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A net closed in both channels, a rounded square turned round an axis
    /// in a square, on the knot domain `[0, p] × [-1, 0.7]`.
    fn ring(p: f64) -> NurbsSurface<f64> {
        let square = [(1.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
        let closed: Vec<_> = (square.into_iter())
            .chain([(1.0, -1.0), (1.0, 0.0)])
            .collect();
        let knots = |lo: f64, hi: f64| {
            let inner = [0.25, 0.5, 0.75].map(|k| lo + k * (hi - lo));
            let all = [vec![lo; 3], inner.to_vec(), vec![hi; 3]].concat();
            KnotVector::clamped(all, 2).unwrap()
        };
        let control = closed.iter().flat_map(|&(x, y)| {
            (closed.iter()).map(move |&(r, z)| Point3::new(x * (3.0 + r), y * (3.0 + r), z))
        });
        NurbsSurface::new(
            knots(0.0, p),
            knots(-1.0, 0.7),
            control.collect(),
            vec![1.0; 36],
        )
        .unwrap()
    }

    /// **The repeated net is the chart in its cover, in each channel and in
    /// both**, and its copies of a rectangle are the chart's own patch.
    /// *Breaks if* a lap's rows or knots are laid in the wrong lap, a channel
    /// is repeated along the other, or the seam between two laps is lost.
    #[test]
    fn a_repeated_net_is_the_chart_in_its_cover() {
        let chart = ring(1.1);
        let own = geom::Surface::Nurbs(std::sync::Arc::new(chart.clone()));
        for window in [
            [(-0.3, 1.5), (-0.9, 0.5)],
            [(0.1, 0.9), (-3.0, 0.9)],
            [(0.9, 1.3), (0.3, 1.1)],
        ] {
            let over = chart_over(&chart, window, band()).unwrap().unwrap();
            for i in 0..=20 {
                for j in 0..=20 {
                    let at = |(lo, hi): (f64, f64), k| lo + (hi - lo) * f64::from(k) / 20.0;
                    let (u, v) = (at(window[0], i), at(window[1], j));
                    let want = crate::eval_in_cover(&own, geom_core::Point2::new(u, v), band());
                    let off = over.net().eval(u, v).distance(want);
                    assert!(off < 1e-13, "({u}, {v}) of {window:?}: {off:e} off");
                }
            }
            for [u, v] in over.copies([(0.275, 0.55), (-1.0, 0.7)]) {
                let off = over.net().eval(u.0, v.1).distance(chart.eval(0.275, 0.7));
                assert!(off < 1e-13, "corner ({}, {}): {off:e} off", u.0, v.1);
            }
        }
    }

    /// **A window the knot domain holds is the chart's own**, a run past the
    /// seam within the band's zero among it, and a run past that is not.
    /// *Breaks if* a rounding past a seam lays a lap of its own.
    #[test]
    fn a_window_in_the_domain_lays_no_lap() {
        let chart = ring(1.0);
        let eps = band().zero();
        for (over, laid) in [(0.0, false), (1e-3 * eps, false), (10.0 * eps, true)] {
            let window = [(0.2, 1.0 + over), (-1.0, 0.7)];
            let got = chart_over(&chart, window, band()).unwrap();
            assert_eq!(got.is_some(), laid, "{over:e} past");
        }
    }

    /// **A seam's row is the middle of the two that close, at every seam laid.**
    /// *Breaks if* one is one side's, which is off the other by the whole gap.
    #[test]
    fn a_seams_row_is_the_middle_of_its_two() {
        let chart = ring(1.0);
        let gap = 0.25 * band().zero();
        let mut control = chart.control().to_vec();
        let last = control.len() - chart.control_counts().1;
        for p in &mut control[last..] {
            p.x += gap;
        }
        let (ku, kv) = (chart.knot_values_u().clone(), chart.knot_values_v().clone());
        let parted = NurbsSurface::new(ku, kv, control, chart.weights().to_vec()).unwrap();
        let over = chart_over(&parted, [(-0.1, 1.1), (0.0, 0.1)], band()).unwrap();
        let over = over.unwrap();
        let sides = (chart.eval(0.0, 0.0).x, parted.eval(1.0, 0.0).x);
        for u in [0.0, 1.0] {
            let seam = over.net().eval(u, 0.0).x;
            let off = seam - 0.5 * (sides.0 + sides.1);
            // At ε 1e-12 the gap is two thousand ulps of the seam's place.
            assert!(off.abs() < 1e-2 * gap, "{u}: {seam} between {sides:?}");
        }
    }

    /// **A chart whose seam's two rows close with unequal weights is not
    /// repeated.** *Breaks if* one row's weights stand for both.
    #[test]
    fn a_seam_whose_rows_differ_in_weight_is_not_repeated() {
        let chart = ring(1.0);
        let mut weights = chart.weights().to_vec();
        let last = weights.len() - chart.control_counts().1;
        weights[last..].fill(2.0);
        let (ku, kv) = (chart.knot_values_u().clone(), chart.knot_values_v().clone());
        let parted = NurbsSurface::new(ku, kv, chart.control().to_vec(), weights).unwrap();
        let over = chart_over(&parted, [(0.9, 1.1), (0.0, 0.1)], band());
        assert!(
            over.is_err_and(|why| why.contains("differ in weight")),
            "repeated"
        );
    }
}
