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
use crate::chart_cover::repeated::{COVER_LAPS, repeat_rows, touched};
use crate::props::PropsError;
use crate::ssi::ChartAxis;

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
        // The seam's row holds both laps' own.
        let hull = |a: RVec3, b: RVec3| core::array::from_fn(|c| Interval::hull(a[c], b[c]));
        let (knots, control, weights) = repeat_rows(
            (&net.knots[0], nv),
            (&net.control, &net.weights),
            (laps, from, to),
            hull,
        )
        .ok_or(refuse(
            "a closed chart whose knots do not repeat past its seam",
        ))?;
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
        let (from, to) = touched(laps, (lo, hi), |over| on(axis, over) <= band.zero());
        if to.saturating_sub(from) >= COVER_LAPS {
            return Err(refuse(
                "a NURBS-face boundary over more laps of its closed chart than a face has",
            ));
        }
        let mut drift = 0.0;
        if (from, to) != (0, 0) {
            (net, drift) = match axis {
                ChartAxis::U => net.repeated_u(laps, (from, to))?,
                ChartAxis::V => {
                    let (turned, drift) = net.transposed().repeated_u(laps, (from, to))?;
                    (turned.transposed(), drift)
                }
            };
        }
        let (first, last) = (laps.line(from), laps.line(to + 1));
        for (chord, (lo, hi)) in chords.iter_mut().zip(ranges) {
            let over = (first - lo).max(hi - last).max(0.0);
            if drift > 0.0 {
                chord.env = chord.env + Interval::point(on(axis, drift));
            }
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Tol, spline};

    /// A wall closed in `u` over `[0, period]` and curved up `v`: a square's
    /// quadratic loop, its last row `gap` outside its first, its middle
    /// column's weights `w`.
    fn wall(period: f64, gap: f64, w: f64) -> NurbsSurface<f64> {
        let ring = [
            (1.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
        ];
        let ring = ring.into_iter().chain([(1.0 + gap, 0.0)]);
        let inner = [0.25, 0.5, 0.75].map(|k| k * period);
        let ku = [vec![0.0; 3], inner.to_vec(), vec![period; 3]].concat();
        NurbsSurface::new(
            spline::KnotVector::clamped(ku, 2).unwrap(),
            spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            ring.flat_map(|(x, y)| {
                [(1.0, 0.0), (1.4, 0.5), (1.0, 1.0)].map(|(s, z)| Point3::new(s * x, s * y, z))
            })
            .collect(),
            (0..18).map(|k| if k % 3 == 1 { w } else { 1.0 }).collect(),
        )
        .unwrap()
    }

    /// A chord from `a` to `b` in `u`, at mid-height.
    fn chord(a: f64, b: f64) -> TrimChord {
        let at = |u: f64| (Interval::point(u), Interval::point(0.5));
        TrimChord {
            a: at(a),
            b: at(b),
            piece: None,
            forward: true,
            env: Interval::point(0.0),
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The net's own point at `(u, v)`, its polynomial basis summed in
    /// certification arithmetic.
    fn point(net: &CoverNet, (u, v): (f64, f64)) -> RVec3 {
        let nv = net.knots[1].control_count();
        let along = |kv: &KnotVector, x: f64, p: &[RVec3]| {
            let points = p.iter().map(|&[x, y, z]| Point3::new(x, y, z)).collect();
            let knots = Knots::from(kv.clone()).map(Interval::point).unwrap();
            let c = NurbsCurve3::new(knots, points, vec![Interval::point(1.0); p.len()]).unwrap();
            let q = c.eval(Interval::point(x));
            [q.x, q.y, q.z]
        };
        let rows: Vec<RVec3> = (net.control.chunks(nv))
            .map(|row| along(&net.knots[1], v, row))
            .collect();
        along(&net.knots[0], u, &rows)
    }

    /// **The repeated net is the wall in its cover, and charges what it is
    /// off by**: over a period no knot moves exactly on, it holds the wall's
    /// point a period back to the drift each chord is widened by; and at a
    /// seam whose rows stand apart it holds both sides' points.
    /// *Breaks if* the net is repeated uncut where its knots round, if the
    /// drift is dropped, or if the seam's row is one side's.
    #[test]
    fn a_repeated_net_encloses_the_wall_in_its_cover() {
        for (period, rounds) in [(1.0, false), (1.1, true), (0.3, true)] {
            let wall = wall(period, 0.0, 1.0);
            let over = 1.4 * period;
            let (chords, net) =
                trim_in_cover(vec![chord(0.9 * period, over)], &wall, band()).unwrap();
            let (net, env) = (net.unwrap(), chords[0].env.hi());
            assert_eq!(env > 0.0, rounds, "period {period}: {env:e} charged");
            // Where a knot rounds, each cell is a patch of its own, which its
            // two knots' rounding does not bend.
            let cut = net.knots[0].interior_knots().all(|(_, m)| m == 2);
            assert_eq!(cut, rounds, "period {period}: cut into cells");
            for k in 0..=40 {
                let u = over * f64::from(k) / 40.0;
                let back = if u > period { u - period } else { u };
                let (got, want) = (point(&net, (u, 0.3)), wall.eval(back, 0.3));
                for (g, w) in got.iter().zip([want.x, want.y, want.z]) {
                    let (lo, hi) = (g.lo() - env - 1e-15, g.hi() + env + 1e-15);
                    assert!(
                        (lo..=hi).contains(&w),
                        "period {period}, u {u}: {w} past {g:?}"
                    );
                }
            }
        }
        let gap = 0.25 * band().zero();
        let wall = wall(1.0, gap, 1.0);
        let (_, net) = trim_in_cover(vec![chord(0.9, 1.4)], &wall, band()).unwrap();
        let seam = point(&net.unwrap(), (1.0, 0.0));
        assert!(
            seam[0].lo() <= 1.0 && 1.0 + gap <= seam[0].hi(),
            "the seam's row is {:?}",
            seam[0]
        );
    }

    /// **A run past two seams is charged in each**, where it is past the
    /// band's zero in the two together and in neither alone, so that no lap
    /// is laid. *Breaks if* a channel that lays no lap charges nothing.
    #[test]
    fn a_run_past_two_seams_that_lays_no_lap_is_charged() {
        let turn = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
        let knots = || spline::KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1);
        let tube = turn
            .iter()
            .flat_map(|&(x, y)| turn.map(|(r, z)| Point3::new((3.0 + r) * x, (3.0 + r) * y, z)));
        let torus = NurbsSurface::new(
            knots().unwrap(),
            knots().unwrap(),
            tube.collect(),
            vec![1.0; 25],
        )
        .unwrap();
        let metres = crate::ssi::certify::escape_meter(&torus);
        let share = |unit: f64| 0.7 * band().zero() / unit;
        let (u, v) = (share(metres((1.0, 0.0))), share(metres((0.0, 1.0))));
        let at = |u: f64, v: f64| (Interval::point(u), Interval::point(v));
        let mut corner = chord(0.9, 1.0);
        (corner.a, corner.b) = (at(0.9, 0.9), at(1.0 + u, 1.0 + v));
        let (chords, _) = trim_in_cover(vec![corner], &torus, band()).unwrap();
        let env = chords[0].env.hi();
        assert!(env >= 2.0 * 1.39 * band().zero(), "{env:e} charged");
    }

    /// **A wall with unequal weights is repeated where its knots move
    /// exactly, and refuses where they round.** *Breaks if* its weights are
    /// dropped by the cut into cells.
    #[test]
    fn a_weighted_wall_whose_knots_round_refuses() {
        let read = |period: f64| {
            trim_in_cover(
                vec![chord(0.9 * period, 1.4 * period)],
                &wall(period, 0.0, 0.7),
                band(),
            )
        };
        let (_, net) = read(1.0).unwrap();
        assert!(net.unwrap().weights.contains(&0.7));
        assert!(matches!(
            read(1.1),
            Err(PropsError::QuadratureUnsupported { what }) if what.contains("unequal weights")
        ));
    }
}
