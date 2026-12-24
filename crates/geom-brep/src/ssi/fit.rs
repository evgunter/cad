//! **A followed branch's stored curve** (C1 rung 3, C3). Following a
//! branch and storing it are two things. The march's samples show where
//! the branch runs and between which ends, at the density its predictor
//! needs; the carrier is a quintic with as many spans as the branch needs
//! to come within a share of ε of it, and holds none of the samples.
//!
//! - **The samples** ([`Followed`]) carry the branch between them, as the
//!   cubic spline through them all: the curve the march's step rule spaces
//!   them for (`SSI_STEP_DEVIATION`). The carrier's parameter is the arc
//!   length along them over the whole. No tangent is read off the surfaces,
//!   whose normals name none where they nearly touch.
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
//!   misses. Beside a spline wall a span over which the surfaces turn by
//!   more than [`WALL_TURN`] of their angle is halved too, and so is a
//!   long one at a cut end ([`CUT_SPAN`]).
//!
//! All of it is `f64` structure (C6) and trusted for nothing: the
//! certificate decides the curve that comes out, and names the spans to
//! halve where it refuses ([`super::refine`]).

use geom::{NurbsCurve3, PeriodicNurbs3};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use super::march::{BranchEnd, BranchTip, TransversalityData};
use super::system::LocalSystem;
use super::{Fitted, SSI_FIT_DEGREE, SsiError};

/// The share of ε a span's miss of the samples in it must fall within
/// (D9): well inside ε, so that what the certificate's enclosures
/// over-read is room it has, and above what the samples themselves are
/// settled to ([`super::march::SSI_NEWTON_TOL`]).
pub(super) const FIT_MISS: f64 = 1.0 / 16.0;

/// The spans a loop's placement starts from (D9): enough for a periodic
/// quintic to stand on, and halved wherever they miss. A branch with ends
/// starts from one.
const LOOP_SPANS: u32 = 8;

/// The degree of a fit no quintic serves: a wall whose composite with a
/// quintic passes the degree the Bernstein products are exact at
/// ([`Shape::on`]).
const LOW_DEGREE: usize = 3;

/// The most the surfaces' normals turn from a sample to another over one
/// span of a branch on a spline wall, as a share of the least sine of
/// their angle in it (D9). Limb 3 reads one box a span there, and decides
/// it only where the crossing angle varies over the box by less than its
/// least; so a span long against that is halved before it is asked, with
/// room for the edges cut from the branch, whose tubes are laid afresh.
const WALL_TURN: f64 = 1.0 / 16.0;

/// How long a span at a cut end stays, as a share of the branch (D9). The
/// arc runs on past a cut, and how far it is known to there is the tube's
/// end box, a span long.
const CUT_SPAN: f64 = 1.0 / 256.0;

/// What a branch is fitted by, read off the pair it lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
    /// The spline's degree.
    pub(super) degree: usize,
    /// Whether a spline wall is one of the pair ([`WALL_TURN`]).
    walled: bool,
}

impl Shape {
    /// **The shape of a branch on spline walls of these bidegrees**, none
    /// for a pair of analytic surfaces: of [`SSI_FIT_DEGREE`], and of
    /// [`LOW_DEGREE`] where limb 2's composite of some wall with a carrier
    /// and image of that degree would pass the exact Bernstein degree
    /// (`geom_core::spline::compose::tensor`), which no carrier of it could
    /// then certify.
    pub(super) fn on(walls: impl IntoIterator<Item = (usize, usize)>) -> Self {
        let mut shape = Self {
            degree: SSI_FIT_DEGREE,
            walled: false,
        };
        for (u, v) in walls {
            shape.walled = true;
            if SSI_FIT_DEGREE * (u + v + 1)
                > geom_core::spline::compose::tensor::MAX_COMPOSITE_DEGREE
            {
                shape.degree = LOW_DEGREE;
            }
        }
        shape
    }
}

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

/// One sample of the branch.
struct Sample {
    /// Its arc length along the branch, over the whole.
    t: f64,
    at: Point3<f64>,
    /// The branch's derivative in `t`.
    along: Vec3<f64>,
    normals: [Vec3<f64>; 2],
}

/// A branch as its samples follow it (module docs).
pub(super) struct Followed {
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
        let points = states.iter().map(|x| sys.point(x)).collect();
        let normals = states.iter().map(|x| {
            let (a, b) = sys.normals(x);
            [a, b]
        });
        Self::through_samples(points, normals.collect(), end)
    }

    /// [`Followed::of`], from the samples' points and the surfaces' unit
    /// normals at them.
    fn through_samples(
        points: Vec<Point3<f64>>,
        normals: Vec<[Vec3<f64>; 2]>,
        end: BranchEnd,
    ) -> Result<Self, SsiError> {
        let closed = end == BranchEnd::Closed;
        let chords = NurbsCurve3::<f64>::chord_parameters(&points)?;
        let first = dense(&points, &chords, closed)?;
        let tangents: Vec<Vec3<f64>> = chords
            .iter()
            .map(|&t| {
                let d = first.deriv(t);
                d * (1.0 / d.norm())
            })
            .collect();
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
            .zip(normals)
            .map(|((t, at), normals)| Sample {
                t,
                at,
                along: dense.deriv(t),
                normals,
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
            samples,
            dense,
            closed,
            within,
            cut,
        })
    }

    /// The samples' points.
    pub(super) fn points(&self) -> Vec<Point3<f64>> {
        self.samples.iter().map(|s| s.at).collect()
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
    /// Greville abscissae.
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
        let sites = crate::carrier_image::greville(&knots, degree);
        let knots = KnotVector::clamped(knots, degree)
            .map_err(|e| geom::FitError::Assembly(geom_core::spline::Built::new(e)))?;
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

    /// Whether the surfaces' normals turn over `samples` by more than
    /// [`WALL_TURN`] of the least sine between them there: the turn is read
    /// from the first sample, so it is at least half the most between two.
    fn turns(samples: &[Sample]) -> bool {
        let Some(first) = samples.first() else {
            return false;
        };
        let (mut turn, mut sine) = (0.0_f64, f64::INFINITY);
        for s in samples {
            let [a, b] = [0, 1].map(|k| (s.normals[k] - first.normals[k]).norm());
            turn = turn.max(a + b);
            sine = sine.min(s.normals[0].cross(s.normals[1]).norm());
        }
        turn > WALL_TURN * sine
    }

    /// **The fit within `aim` of the samples, on as few spans as halving
    /// finds from `breaks`** (module docs): the carrier and the breaks it
    /// stands on. A span holding fewer than two samples is left as it is,
    /// since nothing measured there says what halving it would gain: so
    /// the placement ends, with at most a span a sample or thereabouts,
    /// and the certificate decides.
    ///
    /// # Errors
    ///
    /// [`SsiError::Fit`] where the spline does not form.
    pub(super) fn place(
        &self,
        shape: Shape,
        mut breaks: Vec<f64>,
        aim: f64,
    ) -> Result<(Fitted, Vec<f64>), SsiError> {
        loop {
            let fitted = self.through(shape.degree, &breaks)?;
            let misses: Vec<f64> = self.misses(&fitted.net).collect();
            let missed: Vec<bool> = breaks
                .windows(2)
                .map(|span| {
                    let from = self.samples.partition_point(|s| s.t < span[0]);
                    let to = self.samples.partition_point(|s| s.t < span[1]);
                    // The sample past the span's last is at its end or the
                    // next to it, so the turn is read over the whole span.
                    let through = &self.samples[from..(to + 1).min(self.samples.len())];
                    let end = self.cut[0] && span[0] <= 0.0 || self.cut[1] && span[1] >= 1.0;
                    to - from > 1
                        && (end && to - from > 4 && span[1] - span[0] > CUT_SPAN
                            || misses[from..to].iter().any(|m| *m > aim)
                            || shape.walled && Self::turns(through))
                })
                .collect();
            let finer = self.halved(&breaks, |i| missed[i]);
            if finer.len() == breaks.len() {
                return Ok((fitted, breaks));
            }
            breaks = finer;
        }
    }
}

/// The cubic spline through `points` at `params`, periodic for a loop,
/// whose last point is its first again.
fn dense(
    points: &[Point3<f64>],
    params: &[f64],
    closed: bool,
) -> Result<NurbsCurve3<f64>, SsiError> {
    Ok(if closed {
        let turn = &points[..points.len() - 1];
        PeriodicNurbs3::interpolate_with_params(turn, params)?.base_opening()
    } else {
        NurbsCurve3::<f64>::interpolate_with_params(points, 3, params)?
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A branch along `at` over `[0, 1]`, `n` samples evenly spaced in its
    /// parameter, between surfaces whose normals are `normals` at it.
    fn followed(
        n: u32,
        end: BranchEnd,
        at: impl Fn(f64) -> Point3<f64>,
        normals: impl Fn(f64) -> [Vec3<f64>; 2],
    ) -> Followed {
        let ts: Vec<f64> = (0..n).map(|i| f64::from(i) / f64::from(n - 1)).collect();
        let points: Vec<_> = ts.iter().map(|&t| at(t)).collect();
        Followed::through_samples(points, ts.iter().map(|&t| normals(t)).collect(), end).unwrap()
    }

    fn square(_: f64) -> [Vec3<f64>; 2] {
        [Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)]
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
        let shape = Shape::on([]);
        for (end, turn) in [
            (BranchEnd::Cut, core::f64::consts::PI),
            (BranchEnd::Closed, core::f64::consts::TAU),
        ] {
            let branch = followed(1001, end, arc(turn), square);
            let aim = FIT_MISS * EPS;
            let (fitted, breaks) = branch.place(shape, first_breaks(end), aim).unwrap();
            assert!(breaks.len() < 70, "{end:?}: {} breaks", breaks.len());
            for i in 0..5003 {
                let p = fitted.net.eval(f64::from(i) / 5002.0);
                let off = (libm::hypot(p.x, p.y) - 1.0).abs();
                assert!(off < 2.0 * aim, "{end:?} at {i}: {off:e}");
            }
        }
    }

    /// **Only the spans that miss are halved**: a line that bends in its
    /// last tenth keeps long spans before the bend.
    #[test]
    fn a_fit_is_dense_only_where_the_branch_bends() {
        let bent = |t: f64| Point3::new(t, 0.2 * (t - 0.9).max(0.0).powi(6) * 1.0e4, 0.0);
        let branch = followed(1001, BranchEnd::Cut, bent, square);
        let (_, breaks) = branch
            .place(Shape::on([]), first_breaks(BranchEnd::Cut), FIT_MISS * EPS)
            .unwrap();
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
            let branch = followed(9, end, arc(2.0), square);
            // Nothing meets this aim, so every span is halved while it may be.
            let (_, breaks) = branch.place(Shape::on([]), vec![0.0, 1.0], 0.0).unwrap();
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

    /// **Beside a spline wall a span is halved on the surfaces' turn**
    /// ([`WALL_TURN`]), and between analytic surfaces it is not: a straight
    /// branch, which one span fits, whose one surface turns about it.
    #[test]
    fn a_turning_wall_shortens_the_spans_of_a_straight_branch() {
        let line = |t: f64| Point3::new(t, 0.0, 0.0);
        let turning = |t: f64| {
            let (s, c) = libm::sincos(0.5 * t);
            [Vec3::new(0.0, c, s), Vec3::new(0.0, -s, c)]
        };
        let branch = followed(257, BranchEnd::Cut, line, turning);
        let widest = |shape| {
            let first = first_breaks(BranchEnd::Cut);
            let (_, breaks) = branch.place(shape, first, FIT_MISS * EPS).unwrap();
            breaks.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max)
        };
        assert!(widest(Shape::on([])) >= 0.25);
        assert!(widest(Shape::on([(3, 3)])) <= 0.0625);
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
            let branch = followed(2049, end, line, square);
            let (_, breaks) = branch
                .place(Shape::on([]), first_breaks(end), FIT_MISS * EPS)
                .unwrap();
            let ends = [breaks[1], 1.0 - breaks[breaks.len() - 2]];
            assert_eq!(ends.map(|e| e <= CUT_SPAN), short, "{end:?}: {breaks:?}");
            assert!(breaks.len() < 20, "{end:?}: {breaks:?}");
        }
    }

    /// **A wall no quintic's composite fits is met by a cubic**, and every
    /// bidegree the cubic served before keeps a composite of exact degree.
    #[test]
    fn a_steep_wall_takes_the_low_degree() {
        assert_eq!(Shape::on([(5, 5)]).degree, SSI_FIT_DEGREE);
        assert_eq!(Shape::on([(6, 6)]).degree, LOW_DEGREE);
        assert_eq!(Shape::on([(3, 3), (6, 6)]).degree, LOW_DEGREE);
    }
}
