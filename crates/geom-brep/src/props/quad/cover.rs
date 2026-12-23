//! **A face across its chart's seam, on one net.**
//!
//! A spline chart closed in a channel is its knot rectangle repeated along
//! that channel (C4), and a face's boundary may run past the seam in it.
//! The trimmed lane reads one net over one knot domain, so the face is given
//! one: the chart's own net repeated over every lap the boundary touches
//! ([`trim_in_cover`], [`CoverNet`]).
//!
//! What stands between that net and the chart in its cover, and where each
//! part is charged:
//!
//! - **The closure gap.** The two boundary rows of a closed channel agree in
//!   the band and not to the bit. The one row the repeated net has at a seam
//!   is their hull, so each side's patch lies in what the lane reads, and so
//!   does every wall that joins them.
//! - **The knots' rounding.** A knot moved a lap on, `k + nP`, rounds. Where
//!   it does not, the repeated knots are the chart's. Where it does, the net
//!   is first cut into its Bézier cells, each the same patch whatever its
//!   two knots are, so the surface is the chart's and only the chart point
//!   at which a cell holds it moves, by at most the rounding. That moves the
//!   trim over the surface, and widens every chord's envelope.
//!
//! A boundary past a seam by no more than the band's zero is no lap: it is
//! read on the boundary cell and its run is charged to its chord.

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification as _;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Bounds, CertifiedEnclosure, Decide, Margin, Point3, Sign};

use super::{PatchNet, RVec3, TrimChord};
use crate::chart_cover::laps::{Laps, laps};
use crate::props::PropsError;
use crate::ssi::ChartAxis;

/// The most laps one face is read over (D9): a boundary that touches more is
/// no face's.
const COVER_LAPS: i32 = 16;

fn refuse(what: &'static str) -> PropsError {
    PropsError::QuadratureUnsupported { what }
}

/// **A chart's net repeated over the laps a face touches** (module docs): two
/// knot vectors, the bracketed control net (row-major, `v` fastest) and its
/// weights.
#[derive(Clone, Debug)]
pub struct CoverNet {
    knots: [KnotVector; 2],
    control: Vec<RVec3>,
    weights: Vec<f64>,
}

impl CoverNet {
    /// The bracketed control net.
    #[must_use]
    pub fn control(&self) -> &[RVec3] {
        &self.control
    }

    /// The patch net over these knots and weights, its control `control`:
    /// [`Self::control`], or that carried by a translation.
    ///
    /// # Errors
    ///
    /// As [`PatchNet::new`].
    pub fn net(&self, control: &[RVec3]) -> Result<PatchNet<'_>, PropsError> {
        PatchNet::new(&self.knots[0], &self.knots[1], control, &self.weights)
    }

    /// `chart`'s own net.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: a chart's stored net crossed
    // into certification arithmetic
    fn of<T: Decide + Bounds + CertifiedEnclosure>(chart: &NurbsSurface<T>) -> Self {
        let ring = |x: T| Interval::from_certified(x);
        Self {
            knots: [
                chart.knots_u_f64_interim().clone(),
                chart.knots_v_f64_interim().clone(),
            ],
            control: chart
                .control()
                .iter()
                .map(|p| [ring(p.x), ring(p.y), ring(p.z)])
                .collect(),
            weights: chart.weights_f64_interim().to_vec(),
        }
    }

    /// The same patch with its two channels exchanged.
    fn transposed(&self) -> Self {
        let [ku, kv] = &self.knots;
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let order = || (0..nv).flat_map(move |j| (0..nu).map(move |i| i * nv + j));
        Self {
            knots: [kv.clone(), ku.clone()],
            control: order().map(|k| self.control[k]).collect(),
            weights: order().map(|k| self.weights[k]).collect(),
        }
    }

    /// This polynomial net cut into its Bézier cells in `u`, its weights
    /// dropped: the same patch, each interior knot held at the degree.
    fn celled_u(&self) -> Result<Self, PropsError> {
        let defect = || refuse("a closed chart's net that does not cut into its knot cells");
        let [ku, kv] = &self.knots;
        let (degree, nv) = (ku.degree(), kv.control_count());
        let add: Vec<f64> = ku
            .interior_knots()
            .flat_map(|(k, m)| core::iter::repeat_n(k, degree.saturating_sub(m)))
            .collect();
        let held = Knots::from(ku.clone())
            .map(Interval::point)
            .map_err(|_| defect())?;
        let columns = (0..nv)
            .map(|j| {
                let control: Vec<_> = (self.control.iter().skip(j).step_by(nv))
                    .map(|&[x, y, z]| Point3::new(x, y, z))
                    .collect();
                let weights = vec![Interval::point(1.0); control.len()];
                NurbsCurve3::new(held.clone(), control, weights)
                    .ok()?
                    .refine_knots(&add)
                    .ok()
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(defect)?;
        let knots = columns.first().ok_or_else(defect)?.knots_f64_interim();
        let control: Vec<RVec3> = (0..knots.control_count())
            .flat_map(|i| columns.iter().map(move |c| c.control()[i]))
            .map(|p| [p.x, p.y, p.z])
            .collect();
        Ok(Self {
            weights: vec![1.0; control.len()],
            knots: [knots.clone(), kv.clone()],
            control,
        })
    }

    /// This net repeated in `u` over the laps `from ..= to` of `laps`, and
    /// how far a moved knot stands from where it belongs, at most.
    fn repeated_u(&self, laps: Laps, (from, to): (i32, i32)) -> Result<(Self, f64), PropsError> {
        let drift = |k: f64| {
            let (lo, hi) = self.knots[0].domain();
            let period = Interval::point(hi) - Interval::point(lo);
            (from..=to)
                .map(|n| {
                    let at = Interval::point(k) + Interval::point(f64::from(n)) * period;
                    (at - Interval::point(laps.lifted(k, n))).mag()
                })
                .fold(0.0, f64::max)
        };
        let (lo, hi) = self.knots[0].domain();
        let moved = (self.knots[0].interior_knots())
            .map(|(k, _)| k)
            .chain([lo, hi])
            .map(drift)
            .fold(0.0, f64::max);
        let polynomial = self.weights.windows(2).all(|w| w[0] == w[1]);
        let nv = self.knots[1].control_count();
        let same_ends = self.weights[..nv] == self.weights[self.weights.len() - nv..];
        if !same_ends || (moved > 0.0 && !polynomial) {
            return Err(refuse(
                "a face across the seam of a closed chart with unequal weights, whose \
                 seam's two rows differ in weight or whose knots do not move a whole lap \
                 exactly — its net is not repeated past the seam",
            ));
        }
        let celled;
        let net = if moved > 0.0 {
            celled = self.celled_u()?;
            &celled
        } else {
            self
        };
        let degree = net.knots[0].degree();
        let end = net.control.len() - nv;
        let mut knots = vec![laps.line(from); degree + 1];
        let mut control = net.control[..nv].to_vec();
        let mut weights = net.weights[..nv].to_vec();
        for n in from..=to {
            for (k, m) in net.knots[0].interior_knots() {
                knots.extend(core::iter::repeat_n(laps.lifted(k, n), m));
            }
            control.extend_from_slice(&net.control[nv..end]);
            weights.extend_from_slice(&net.weights[nv..end]);
            // The seam's row, both laps' own in one; the last lap ends on
            // its own.
            let last = net.control[end..].iter().zip(&net.control[..nv]);
            control.extend(last.map(|(a, b)| {
                if n == to {
                    *a
                } else {
                    core::array::from_fn(|c| Interval::hull(a[c], b[c]))
                }
            }));
            weights.extend_from_slice(&net.weights[end..]);
            let held = if n == to { degree + 1 } else { degree };
            knots.extend(core::iter::repeat_n(laps.line(n + 1), held));
        }
        let knots = KnotVector::clamped(knots, degree)
            .map_err(|_| refuse("a closed chart whose knots do not repeat past its seam"))?;
        Ok((
            Self {
                knots: [knots, net.knots[1].clone()],
                control,
                weights,
            },
            moved,
        ))
    }
}

/// The chart coordinates a chord touches along `axis`, at most.
fn reach(chord: &TrimChord, axis: ChartAxis) -> (f64, f64) {
    let along = |p: &(Interval, Interval)| match axis {
        ChartAxis::U => p.0,
        ChartAxis::V => p.1,
    };
    let net = chord.piece.iter().flat_map(|p| p.control());
    net.chain([&chord.a, &chord.b])
        .map(along)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x.lo()), hi.max(x.hi()))
        })
}

/// **A trim's chords beside the net they are read on**: `None` is the
/// chart's own, and a [`CoverNet`] stands in for it where the boundary runs
/// past a seam of `chart` (module docs), the chords' envelopes widened by
/// what stands between the two.
///
/// How far each chord runs past a seam, in metres, is read under
/// `props_trim_past_seam`. A run in the band's zero is read on the boundary
/// cell, as it is: the chart past the seam and the lane's reading of it
/// differ over a strip of area at most the run times the edge's length each,
/// so the pair of them widens the chord's envelope by twice the run. Any
/// other run takes the net.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for an image with no certified
/// enclosure, one over more than [`COVER_LAPS`] laps, and a chart with
/// unequal weights whose net does not repeat.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reached only through topo's
// quad_lane, and never formed at a dual
pub fn trim_in_cover<T: Decide + Bounds + CertifiedEnclosure>(
    mut chords: Vec<TrimChord>,
    chart: &NurbsSurface<T>,
    band: Band,
) -> Result<(Vec<TrimChord>, Option<CoverNet>), PropsError> {
    let charge = |chord: &mut TrimChord, past: f64| {
        chord.env = chord.env + Interval::point(2.0) * Interval::point(past);
    };
    let past = chords
        .iter()
        .map(|c| past_the_seams(c, chart, band))
        .collect::<Result<Vec<f64>, _>>()?;
    // The net answers for a run the band does not decide as for one past it.
    let on_boundary = |past: f64| {
        past == 0.0
            || matches!(
                geom_core::k_stats::decide("props_trim_past_seam", Margin::<T>::bound(past), band),
                Ok(Sign::Zero | Sign::Negative)
            )
    };
    if past.iter().all(|&p| on_boundary(p)) {
        for (chord, past) in chords.iter_mut().zip(past) {
            if past > 0.0 {
                charge(chord, past);
            }
        }
        return Ok((chords, None));
    }

    let metres = crate::ssi::certify::escape_meter(chart);
    let on = |axis: ChartAxis, x: f64| match axis {
        ChartAxis::U => metres((x, 0.0)),
        ChartAxis::V => metres((0.0, x)),
    };
    let mut net = CoverNet::of(chart);
    for axis in [ChartAxis::U, ChartAxis::V] {
        let Some(laps) = laps(chart, axis, band) else {
            continue;
        };
        let ranges: Vec<(f64, f64)> = chords.iter().map(|c| reach(c, axis)).collect();
        let (lo, hi) = ranges
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), r| {
                (lo.min(r.0), hi.max(r.1))
            });
        // The laps touched, less one the boundary only grazes: it ends on
        // that lap's line, or past it within the band's zero.
        let grazes = |over: f64| over <= 0.0 || on(axis, over) <= band.zero();
        let (mut from, mut to) = (laps.lap(lo), laps.lap(hi));
        if from < to && grazes(laps.line(from + 1) - lo) {
            from += 1;
        }
        if from < to && grazes(hi - laps.line(to)) {
            to -= 1;
        }
        if (from, to) == (0, 0) {
            continue;
        }
        if to.saturating_sub(from) >= COVER_LAPS {
            return Err(refuse(
                "a NURBS-face boundary over more laps of its closed chart than a face has",
            ));
        }
        let drift;
        (net, drift) = match axis {
            ChartAxis::U => net.repeated_u(laps, (from, to))?,
            ChartAxis::V => {
                let (turned, drift) = net.transposed().repeated_u(laps, (from, to))?;
                (turned.transposed(), drift)
            }
        };
        let (first, last) = (laps.line(from), laps.line(to + 1));
        for (chord, (lo, hi)) in chords.iter_mut().zip(ranges) {
            let over = (first - lo).max(hi - last).max(0.0);
            chord.env = chord.env + Interval::point(on(axis, drift));
            if over > 0.0 {
                charge(chord, on(axis, over));
            }
        }
    }
    Ok((chords, Some(net)))
}

/// How far `chord`'s image runs past the seams of the channels `chart`
/// closes in, in metres, at most.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reached only through topo's
// quad_lane, and never formed at a dual
fn past_the_seams<T: Decide + Bounds + CertifiedEnclosure>(
    chord: &TrimChord,
    chart: &NurbsSurface<T>,
    band: Band,
) -> Result<f64, PropsError> {
    let channels = |points: &[(Interval, Interval)]| -> [Vec<Interval>; 2] {
        [
            points.iter().map(|p| p.0).collect(),
            points.iter().map(|p| p.1).collect(),
        ]
    };
    let segment = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
    let past = match &chord.piece {
        Some(piece) => crate::ssi::certify::past_the_seams(
            (piece.knots(), piece.weights(), &channels(piece.control())),
            chart,
            band,
        ),
        // An iso image is its chord.
        None => crate::ssi::certify::past_the_seams(
            (&segment, &[1.0; 2], &channels(&[chord.a, chord.b])),
            chart,
            band,
        ),
    };
    past.ok_or(refuse(
        "a NURBS-face boundary image whose coordinates have no certified enclosure — \
         nothing holds it to its chart's knot domain",
    ))
}
