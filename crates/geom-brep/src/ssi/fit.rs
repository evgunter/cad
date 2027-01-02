//! **A followed branch's stored curve** (C1 rung 3, C3). Following a
//! branch and storing it are two things. The march's samples show where
//! the branch runs and between which ends, at the density its predictor
//! needs; the carrier is a quintic with as many spans as the branch needs
//! to come within a share of ε of it, and holds none of the samples.
//!
//! - **The samples** ([`Followed`]) carry the branch between them, as the
//!   cubic spline through them all, knotted at them ([`dense`]): the curve
//!   the march's step rule spaces them for (`SSI_STEP_DEVIATION`). The
//!   carrier's parameter is the arc length along them over the whole. No
//!   tangent is read off the surfaces, whose normals name none where they
//!   nearly touch.
//!   They are read about the branch's own place ([`Anchor::of`]), so the
//!   splines through them round as the branch's size does and not as its
//!   distance from the origin.
//! - **The fit** ([`Followed::through`]) is the spline on given breaks
//!   that meets the branch at its Greville abscissae, as a wall's image of
//!   it does (`crate::carrier_image`): clamped for a branch with ends,
//!   periodic for a loop (C11). It is stable whatever the ratio of
//!   neighbouring spans, which interpolation at the breaks is not.
//! - **The placement** ([`Followed::place`]) reads the fit's miss at every
//!   sample across the branch: how far the curve stands off it, and not
//!   how it slides along it, which no reading of the curve sees. That is
//!   no less than its distance from either surface, and where they cross
//!   at a small angle `θ` a curve within `d` of both can stand `d/θ` off
//!   the branch, away from the vertices that lie on it. A span that misses
//!   past [`FIT_MISS`] of ε is halved and the rest are left, until none
//!   misses or halving no longer helps ([`MISS_FALL`]). A long one at a cut
//!   end is halved too ([`CUT_SPAN`]).
//! - **The samples are close enough before the fit reads them**: the
//!   cubic is measured once in the middle of every gap
//!   ([`Followed::off_in_gap`], `super::refine`), since the fit is no
//!   nearer the branch there than the cubic is.
//! - **Between the samples the fit itself is not measured.** The certificate's
//!   second and third limbs hold over whole spans, so they judge what the
//!   carrier does there, and the spans they refuse are halved
//!   ([`super::refine`]).
//!
//! All of it is `f64` structure (C6) and trusted for nothing: the
//! certificate decides the curve that comes out, and names the spans to
//! halve where it refuses ([`super::refine`]).

use geom::{NurbsCurve3, PeriodicNurbs3};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use super::march::{BranchEnd, BranchTip, TransversalityData};
use super::pose::Anchor;
use super::system::LocalSystem;
use super::{Fitted, SSI_FIT_DEGREE, SsiError};

/// The share of ε a span's miss of the samples in it must fall within
/// (D9): well inside ε, so that what the certificate's enclosures
/// over-read is room it has, and above what the samples themselves are
/// settled to ([`super::march::SSI_NEWTON_TOL`]).
///
/// Chosen from what a share costs over 130 random pairs, in time and in
/// spans beside a sixteenth's: a sixty-fourth 3 % and 17 % at ε 1e-6, 15 %
/// and 36 % at 1e-9; a 256th 10 % and 47 %, 31 % and 89 %. At a sixteenth
/// the miss carries a reading that stands a hundredth of ε inside the band
/// out of it (a body cut again by its tool, moved 0.99 ε).
pub(super) const FIT_MISS: f64 = 1.0 / 64.0;

/// The share of a span's miss that its halves' must fall within for them
/// to be halved again, once they miss by less than ε (D9). A quintic's
/// miss falls 64-fold a halving, so one that does not halve is not the
/// branch's shape but its samples' rounding, which far from the origin is
/// more than [`FIT_MISS`] of ε and which no span is short enough to
/// follow. A miss past ε is halved on whatever it did: a bend in part of
/// a span is no smaller in the half that holds it.
const MISS_FALL: f64 = 0.5;

/// The spans a loop's placement starts from (D9): enough for a periodic
/// quintic to stand on, and halved wherever they miss. A branch with ends
/// starts from one.
// work-bound: unspendable — no loop's end: where a loop's placement starts
const LOOP_SPANS: u32 = 8;

/// How long a span at a cut end stays, as a share of the branch (D9). The
/// arc runs on past a cut, and how far it is known to there is the tube's
/// end box, a span long.
const CUT_SPAN: f64 = 1.0 / 256.0;

/// The breaks a placement starts from ([`LOOP_SPANS`]).
pub(super) fn first_breaks(end: BranchEnd) -> Vec<f64> {
    let spans = if end == BranchEnd::Closed {
        LOOP_SPANS
    } else {
        1
    };
    (0..=spans)
        .map(|i| f64::from(i) / f64::from(spans))
        .collect()
}

/// **A placement's spans, each by how often the unit was halved for it**:
/// the breaks start at eighths ([`first_breaks`]) and every other is a
/// span's middle, so the counts are the breaks, exactly.
#[derive(Clone, Debug)]
pub(super) struct Halvings(Vec<i32>);

impl Halvings {
    /// `breaks`' own.
    pub(super) fn of(breaks: &[f64]) -> Self {
        let halvings = Self(
            breaks
                .windows(2)
                .map(|span| -libm::ilogb(span[1] - span[0]))
                .collect(),
        );
        debug_assert_eq!(halvings.breaks(), breaks, "every span is a halved one");
        halvings
    }

    /// The breaks. Each is a value of the run it is summed to, so no sum
    /// rounds.
    pub(super) fn breaks(&self) -> Vec<f64> {
        let ends = self.0.iter().scan(0.0, |at, &times| {
            *at += libm::ldexp(1.0, -times);
            Some(*at)
        });
        core::iter::once(0.0).chain(ends).collect()
    }
}

/// One sample of the branch.
struct Sample {
    /// Its arc length along the branch, over the whole.
    t: f64,
    at: Point3<f64>,
    /// The branch's derivative in `t`.
    along: Vec3<f64>,
}

/// A branch as its samples follow it (module docs).
pub(super) struct Followed {
    /// The place the samples and [`Self::dense`] are read about
    /// ([`Anchor::of`]).
    place: Vec3<f64>,
    samples: Vec<Sample>,
    /// The cubic spline through them, on their parameters.
    dense: NurbsCurve3<f64>,
    closed: bool,
    /// The parameters a break stands between: of the second sample from
    /// an end that is a node, and of any other end. Nearer the node the
    /// grading lays the spans (`super::ends::node_grades`), down to the
    /// last gap, and a break of the fit's among them would leave a span the
    /// node's box and the ray read beside it do not expect.
    within: (f64, f64),
    /// Whether the branch is cut at its start, and at its stop
    /// ([`CUT_SPAN`]).
    cut: [bool; 2],
}

impl Followed {
    /// The branch through `states`, in order, ending as `end` says; a
    /// closed one's last state is its first again.
    ///
    /// # Errors
    ///
    /// [`SsiError::Fit`] for samples no arc length orders: fewer than two,
    /// one that is not finite, or two the running length does not tell
    /// apart.
    pub(super) fn of<const M: usize, const N: usize, S>(
        sys: &S,
        states: &[[f64; N]],
        end: BranchEnd,
    ) -> Result<Self, SsiError>
    where
        S: LocalSystem<M, N> + TransversalityData<N>,
    {
        Self::through_samples(states.iter().map(|x| sys.point(x)).collect(), end)
    }

    /// [`Followed::of`], from the samples' points.
    fn through_samples(points: Vec<Point3<f64>>, end: BranchEnd) -> Result<Self, SsiError> {
        let closed = end == BranchEnd::Closed;
        let place = Anchor::of(points.iter().copied()).offset();
        let points: Vec<_> = points.into_iter().map(|p| p - place).collect();
        let chords = NurbsCurve3::<f64>::chord_parameters(&points)?;
        let first = dense(&points, &chords, closed)?;
        let tangents: Vec<Vec3<f64>> = chords.iter().map(|&t| first.deriv(t).normalize()).collect();
        // The arc between two samples from their chord `c` and the angle
        // `θ` between their tangents: `c(1 + θ²/24)`, to the fourth order.
        let arcs = points.windows(2).zip(tangents.windows(2)).map(|(p, t)| {
            let turn = t[1] - t[0];
            (p[1] - p[0]).norm() * (1.0 + turn.dot(turn) / 24.0)
        });
        let mut run = vec![0.0];
        for arc in arcs {
            run.push(run[run.len() - 1] + arc);
        }
        let length = run[run.len() - 1];
        let mut params: Vec<f64> = run.into_iter().map(|s| s / length).collect();
        if let Some(last) = params.last_mut() {
            *last = 1.0;
        }
        geom::curves::fit::check_parameterization(&params, points.len())?;
        let dense = dense(&points, &params, closed)?;
        let samples = params
            .into_iter()
            .zip(points)
            .map(|(t, at)| Sample {
                t,
                at,
                along: dense.deriv(t),
            })
            .collect::<Vec<_>>();
        let second = samples.len().min(3) - 1;
        let within = match end {
            BranchEnd::Node { from, to } => {
                let from = if matches!(from, BranchTip::Node(_)) {
                    second
                } else {
                    0
                };
                let to = if matches!(to, BranchTip::Node(_)) {
                    second
                } else {
                    0
                };
                (samples[from].t, samples[samples.len() - 1 - to].t)
            }
            _ => (0.0, 1.0),
        };
        let cut = match end {
            BranchEnd::Cut => [true; 2],
            BranchEnd::Node { from, to } => [from, to].map(|tip| matches!(tip, BranchTip::Cut)),
            BranchEnd::Closed | BranchEnd::Rim { .. } => [false; 2],
        };
        Ok(Self {
            place,
            samples,
            dense,
            closed,
            within,
            cut,
        })
    }

    /// The samples' points.
    pub(super) fn points(&self) -> Vec<Point3<f64>> {
        self.samples.iter().map(|s| s.at + self.place).collect()
    }

    /// **How far the cubic stands off `p`**, a point of the branch in the
    /// gap after sample `i`: across the cubic, as a sample's miss is read.
    pub(super) fn off_in_gap(&self, i: usize, p: Point3<f64>) -> f64 {
        let (from, to) = (&self.samples[i], &self.samples[i + 1]);
        let p = p - self.place;
        let (before, after) = (from.at.distance(p), p.distance(to.at));
        let near = from.t + (to.t - from.t) * (before / (before + after));
        let along = self.dense.deriv(near);
        // One step to `p`'s foot: what is left along the cubic is of the
        // second order in the step, and across it of the fourth.
        let foot = near + (p - self.dense.eval(near)).dot(along) / along.dot(along);
        let along = self.dense.deriv(foot);
        (p - self.dense.eval(foot)).cross(along).norm() / along.norm()
    }

    /// The parameters the gap after sample `i` runs between.
    pub(super) fn gap(&self, i: usize) -> (f64, f64) {
        (self.samples[i].t, self.samples[i + 1].t)
    }

    /// The gaps between samples that are the span `[lo, hi]`'s, by the
    /// index of their first sample: those whose middle it holds, and where
    /// it holds none, the one it lies in.
    pub(super) fn gaps(&self, lo: f64, hi: f64) -> core::ops::Range<usize> {
        let middles: Vec<f64> = self
            .samples
            .windows(2)
            .map(|g| geom::mid_param(g[0].t, g[1].t))
            .collect();
        let from = middles.partition_point(|m| *m < lo);
        let to = middles.partition_point(|m| *m < hi);
        if from < to {
            return from..to;
        }
        let mid = geom::mid_param(lo, hi);
        let after = self
            .samples
            .partition_point(|s| s.t <= mid)
            .clamp(1, middles.len());
        after - 1..after
    }

    /// `breaks` with the spans `chosen` names halved, where the new break
    /// has its place ([`Followed::within`]).
    pub(super) fn halved(&self, breaks: &[f64], chosen: impl Fn(usize) -> bool) -> Vec<f64> {
        let mut finer = Vec::with_capacity(2 * breaks.len());
        for (i, span) in breaks.windows(2).enumerate() {
            finer.push(span[0]);
            let mid = geom::mid_param(span[0], span[1]);
            let placed = self.within.0 <= mid && mid <= self.within.1;
            if chosen(i) && placed && span[0] < mid && mid < span[1] {
                finer.push(mid);
            }
        }
        finer.extend(breaks.last());
        finer
    }

    /// The spline of `degree` on `breaks` that meets the branch at its
    /// Greville abscissae, about [`Followed::place`].
    fn through(&self, degree: usize, breaks: &[f64]) -> Result<Fitted, SsiError> {
        if self.closed {
            let knots = breaks[..breaks.len() - 1].to_vec();
            let periodic =
                PeriodicNurbs3::interpolate_on(degree, knots, 1.0, |t| self.dense.eval(t))?;
            return Ok(Fitted::closed(periodic));
        }
        let ends = |k: f64| core::iter::repeat_n(k, degree);
        let knots: Vec<f64> = ends(0.0)
            .chain(breaks.iter().copied())
            .chain(ends(1.0))
            .collect();
        let knots = KnotVector::clamped(knots, degree)
            .map_err(|e| geom::FitError::Assembly(geom_core::spline::Built::new(e)))?;
        let sites: Vec<f64> = knots.greville_abscissae().collect();
        let points: Vec<Point3<f64>> = sites.iter().map(|&t| self.dense.eval(t)).collect();
        let on = geom::Collocation::on(&sites, knots)?;
        Ok(Fitted::open(NurbsCurve3::<f64>::interpolate_on(
            &points, &on,
        )?))
    }

    /// How far `carrier` stands off the branch at each sample: its
    /// distance from the sample, across the branch's tangent there.
    fn misses(&self, carrier: &NurbsCurve3<f64>) -> impl Iterator<Item = f64> {
        self.samples.iter().map(|s| {
            let off = carrier.eval(s.t) - s.at;
            off.cross(s.along).norm() / s.along.norm()
        })
    }

    /// **The fit within [`FIT_MISS`] of `eps` of the samples, on as few
    /// spans as halving finds from `breaks`** (module docs): the carrier
    /// and the breaks it stands on. A span holding fewer than two samples
    /// is left as it is, since nothing measured there says what halving it
    /// would gain: so the placement ends, with at most a span a sample or
    /// thereabouts, and the certificate decides.
    ///
    /// # Errors
    ///
    /// [`SsiError::Fit`] where the spline does not form.
    pub(super) fn place(
        &self,
        mut breaks: Vec<f64>,
        eps: f64,
    ) -> Result<(Fitted, Vec<f64>), SsiError> {
        // The miss each span was last halved for, where one was.
        let mut halved_for = vec![f64::INFINITY; breaks.len() - 1];
        let search = geom_core::work::Search::open();
        loop {
            search.round();
            let fitted = self.through(SSI_FIT_DEGREE, &breaks)?;
            let misses: Vec<f64> = self.misses(&fitted.net).collect();
            let of_spans: Vec<(f64, bool)> = breaks
                .windows(2)
                .zip(&halved_for)
                .map(|(span, &before)| {
                    let from = self.samples.partition_point(|s| s.t < span[0]);
                    let to = self.samples.partition_point(|s| s.t < span[1]);
                    let miss = misses[from..to].iter().copied().fold(0.0, f64::max);
                    let falls = miss > eps || miss <= MISS_FALL * before;
                    let end = self.cut[0] && span[0] <= 0.0 || self.cut[1] && span[1] >= 1.0;
                    let halve = to - from > 1
                        && (end && span[1] - span[0] > CUT_SPAN || miss > FIT_MISS * eps && falls);
                    (miss, halve)
                })
                .collect();
            let finer = self.halved(&breaks, |i| of_spans[i].1);
            if finer.len() == breaks.len() {
                return Ok((fitted.about(self.place), breaks));
            }
            // A span of `finer` is a whole one of `breaks`, or half of one.
            halved_for = finer
                .windows(2)
                .map(|half| {
                    let of = breaks.partition_point(|b| *b <= half[0]) - 1;
                    let whole = breaks[of] >= half[0] && breaks[of + 1] <= half[1];
                    let (miss, _) = of_spans[of];
                    if whole {
                        halved_for[of]
                    } else if miss > FIT_MISS * eps {
                        miss
                    } else {
                        f64::INFINITY
                    }
                })
                .collect();
            breaks = finer;
        }
    }
}

/// The cubic spline through `points` at `params`, periodic for a loop,
/// whose last point is its first again. Its knots are the parameters
/// themselves: a loop's all of them, an open branch's all but the second
/// from each end (the not-a-knot end).
///
/// Averages of the parameters (`NurbsCurve3::interpolate_with_params`) are
/// the same knots where the samples are even and not where they grade. A
/// march doubles its step out of a node, and beside its first long step the
/// spline on averages stood thousands of ε off a branch that this one follows
/// within a few tenths.
///
/// # Errors
///
/// [`SsiError::Fit`]: [`geom::FitError::ParamCountMismatch`] for parameters
/// that do not ascend strictly, as where a chord is below the running
/// length's rounding. That is asked before they are knots, where a tie would
/// pass as a double one. [`geom::FitError::TooFewPoints`] for fewer than four
/// samples of an open branch; and the solve's own.
fn dense(
    points: &[Point3<f64>],
    params: &[f64],
    closed: bool,
) -> Result<NurbsCurve3<f64>, SsiError> {
    Ok(if closed {
        let turn = &points[..points.len() - 1];
        PeriodicNurbs3::interpolate_with_params(turn, params)?.base_opening()
    } else {
        geom::curves::fit::check_parameterization(params, points.len())?;
        let [_, _, within @ .., _, _] = params else {
            return Err(SsiError::Fit(geom::FitError::TooFewPoints {
                have: points.len(),
                need: 4,
            }));
        };
        let knots = KnotVector::clamped([&[0.0; 4], within, &[1.0; 4]].concat(), 3)
            .map_err(|e| geom::FitError::Assembly(geom_core::spline::Built::new(e)))?;
        NurbsCurve3::<f64>::interpolate_on(points, &geom::Collocation::on(params, knots)?)?
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A branch along `at` over `[0, 1]`, `n` samples evenly spaced in its
    /// parameter.
    fn followed(n: u32, end: BranchEnd, at: impl Fn(f64) -> Point3<f64>) -> Followed {
        let ts: Vec<f64> = (0..n).map(|i| f64::from(i) / f64::from(n - 1)).collect();
        let points: Vec<_> = ts.iter().map(|&t| at(t)).collect();
        Followed::through_samples(points, end).unwrap()
    }

    /// The unit circle, half a turn or a whole one.
    fn arc(turn: f64) -> impl Fn(f64) -> Point3<f64> {
        move |t| {
            let (s, c) = libm::sincos(t * turn);
            Point3::new(c, s, 0.0)
        }
    }

    const EPS: f64 = 1.0e-9;

    /// **A fit holds far fewer spans than its branch has samples, and
    /// comes within its aim between them.** Half a circle and a whole one,
    /// followed as densely as a march at 1e-9 follows them; read off the
    /// circle itself, at places no sample stands. Red against a span a
    /// sample, and against a fit through too few of them.
    #[test]
    fn a_fit_is_within_its_aim_on_a_few_spans() {
        for (end, turn) in [
            (BranchEnd::Cut, core::f64::consts::PI),
            (BranchEnd::Closed, core::f64::consts::TAU),
        ] {
            let branch = followed(1001, end, arc(turn));
            let aim = FIT_MISS * EPS;
            let (fitted, breaks) = branch.place(first_breaks(end), EPS).unwrap();
            assert!(breaks.len() < 140, "{end:?}: {} breaks", breaks.len());
            for i in 0..5003 {
                let p = fitted.net.eval(f64::from(i) / 5002.0);
                let off = (libm::hypot(p.x, p.y) - 1.0).abs();
                assert!(off < 2.0 * aim, "{end:?} at {i}: {off:e}");
            }
        }
    }

    /// **A placement's breaks are its halvings, bit for bit**, from either
    /// start and beside an end halved past the last place of one.
    #[test]
    fn a_placement_is_kept_by_its_halvings() {
        for (end, k) in [(BranchEnd::Closed, 3), (BranchEnd::Cut, 70)] {
            let mut breaks = first_breaks(end);
            for i in 0..k {
                breaks.insert(1, geom::mid_param(breaks[0], breaks[1]));
                let last = breaks.len() - 1 - i % 2;
                breaks.insert(last, geom::mid_param(breaks[last - 1], breaks[last]));
            }
            assert_eq!(Halvings::of(&breaks).breaks(), breaks, "{end:?}");
        }
    }

    /// **A fit does not follow its samples' rounding** ([`MISS_FALL`]): the
    /// circle as it is stored 2.2e6 m along `x`, on a grid of 2⁻³¹ m there,
    /// which is thirty times [`FIT_MISS`] of ε. Red where a span is halved
    /// while it misses by more than that share, whatever halving gained:
    /// the fit then stands on nearly a span a sample.
    #[test]
    fn a_fit_does_not_follow_its_samples_rounding() {
        let circle = arc(core::f64::consts::TAU);
        let grid = f64::from(1_u32 << 31);
        let stored = |t: f64| {
            let p = circle(t);
            Point3::new((p.x * grid).round() / grid, p.y, p.z)
        };
        let branch = followed(1001, BranchEnd::Closed, stored);
        let first = first_breaks(BranchEnd::Closed);
        let (fitted, breaks) = branch.place(first, EPS).unwrap();
        assert!(breaks.len() < 160, "{} breaks", breaks.len());
        for i in 0..5003 {
            let p = fitted.net.eval(f64::from(i) / 5002.0);
            let off = (libm::hypot(p.x, p.y) - 1.0).abs();
            assert!(off < EPS, "at {i}: {off:e}");
        }
    }

    /// **A branch far out has the curve it has at the origin**, each point
    /// of its net rounded once as it is put back ([`Anchor::of`]): the circle
    /// on a grid of 2⁻³¹ m, and the same samples 2²¹ m along each axis,
    /// where that grid is the numbers' own. Red where the samples are read
    /// about the origin: every step of the fit then rounds to that grid.
    #[test]
    fn a_fit_rounds_once_however_far_out_its_branch_is() {
        let grid = f64::from(1_u32 << 31);
        let far = f64::from(1_u32 << 21);
        let circle = arc(core::f64::consts::TAU);
        let net = |out: f64| {
            let at = |t: f64| {
                let p = circle(t);
                let on = |x: f64| (x * grid).round() / grid + out;
                Point3::new(on(p.x), on(p.y), on(p.z))
            };
            let branch = followed(1001, BranchEnd::Closed, at);
            branch.place(first_breaks(BranchEnd::Closed), EPS).unwrap()
        };
        let ((near, breaks), (out, same)) = (net(0.0), net(far));
        assert_eq!(breaks.len(), same.len());
        for (p, q) in near.net.control().iter().zip(out.net.control()) {
            let off = [q.x - far - p.x, q.y - far - p.y, q.z - far - p.z];
            let worst = off.iter().fold(0.0_f64, |m, d| m.max(d.abs())) * grid;
            assert!(worst <= 0.51, "{worst} of the grid: {off:?}");
        }
    }

    /// **Only the spans that miss are halved**: a line that bends in its
    /// last tenth keeps long spans before the bend.
    #[test]
    fn a_fit_is_dense_only_where_the_branch_bends() {
        let bent = |t: f64| Point3::new(t, 0.2 * (t - 0.9).max(0.0).powi(6) * 1.0e4, 0.0);
        let branch = followed(1001, BranchEnd::Cut, bent);
        let (_, breaks) = branch.place(first_breaks(BranchEnd::Cut), EPS).unwrap();
        let widths: Vec<f64> = breaks.windows(2).map(|w| w[1] - w[0]).collect();
        let least = widths.iter().copied().fold(f64::INFINITY, f64::min);
        let before = widths.iter().copied().fold(0.0, f64::max);
        assert!(before >= 16.0 * least, "{breaks:?}");
    }

    /// **No break stands nearer a node than the second sample from it**
    /// ([`Followed::within`]), and one does at an end that is no node.
    #[test]
    fn no_break_stands_beside_a_node() {
        let least = |end| {
            let branch = followed(9, end, arc(2.0));
            // Nothing meets this aim, so every span is halved while it may be.
            let (_, breaks) = branch.place(vec![0.0, 1.0], 0.0).unwrap();
            let all = vec![0.0, 0.0625, 0.125, 1.0];
            (breaks, branch.halved(&all, |_| true))
        };
        let node = BranchEnd::Node {
            from: BranchTip::Node(0),
            to: BranchTip::Node(1),
        };
        let (placed, halved) = least(node);
        assert!(placed[1] >= 0.249, "{placed:?}");
        assert!(halved[1] >= 0.0625, "{halved:?}");
        assert!((least(BranchEnd::Cut).1[1] - 0.03125).abs() < 1e-12);
    }

    /// **A carrier's last span at a node ends no farther from it than the
    /// last sample settled there** ([`Fitted::graded`]): an arc of
    /// curvature 1 whose samples halve their distance from 1e-3 to under
    /// 1e-7, as the march's do, and which a few spans fit. Red where the
    /// grading stops at the branch's own node cube, 1e-4 or more: a short edge
    /// cut at the node is then read over one span from its cube outward.
    #[test]
    fn a_carrier_is_graded_down_to_the_last_sample_at_a_node() {
        let mut turns: Vec<f64> = (0..15).rev().map(|k| 1e-3 * 0.5_f64.powi(k)).collect();
        turns.insert(0, 0.0);
        turns.extend((2..=1000).map(|i| f64::from(i) * 1e-3));
        let points: Vec<_> = turns.iter().map(|&t| arc(1.0)(t)).collect();
        let end = BranchEnd::Node {
            from: BranchTip::Node(0),
            to: BranchTip::Cut,
        };
        let branch = Followed::through_samples(points.clone(), end).unwrap();
        let (fitted, _) = branch.place(first_breaks(end), EPS).unwrap();
        let graded = fitted.graded((end, 0), &points).unwrap();
        let first = |f: &Fitted| f.net.knot_values().breakpoints().nth(1).unwrap();
        let last_sample = branch.samples[1].t;
        assert!(first(&fitted) > 1e3 * last_sample, "{}", first(&fitted));
        assert!(
            first(&graded) <= 1.2 * last_sample,
            "{} against the sample at {last_sample}",
            first(&graded)
        );
    }

    /// **A span at a cut end is short, and only there** ([`CUT_SPAN`]): a
    /// straight branch, which one span fits.
    #[test]
    fn a_span_at_a_cut_end_is_short() {
        let line = |t: f64| Point3::new(t, 0.0, 0.0);
        let tips = |from, to| BranchEnd::Node { from, to };
        for (end, short) in [
            (BranchEnd::Cut, [true; 2]),
            (tips(BranchTip::Node(0), BranchTip::Cut), [false, true]),
            (tips(BranchTip::Node(0), BranchTip::Node(1)), [false; 2]),
        ] {
            let branch = followed(2049, end, line);
            let (_, breaks) = branch.place(first_breaks(end), EPS).unwrap();
            let ends = [breaks[1], 1.0 - breaks[breaks.len() - 2]];
            assert_eq!(ends.map(|e| e <= CUT_SPAN), short, "{end:?}: {breaks:?}");
            assert!(breaks.len() < 20, "{end:?}: {breaks:?}");
        }
    }
}
