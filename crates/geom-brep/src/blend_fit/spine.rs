//! **The spine, in `f64`**: the curve where both supports stand at their
//! levels, followed and sampled. Nothing here is a proof. The certificate
//! reads what these solves return and bounds how far off it is.

use geom::curves::fit::interpolate_columns;
use geom::curves::{NurbsCurve3, PeriodicNurbs3, interpolate_periodic_columns};
use geom::{BlendDescription, BlendForm, NormalSide, NurbsSurface};
use geom_core::period::Period;
use geom_core::spline::{Built, KnotVector};
use geom_core::{Point3, Real, Vec3};

use super::support::Support;
use super::{BlendDescriptionError, BlendFitError, SpineStretch, StretchEnd};

/// The most Newton steps a solve takes. From a guess a step of the march
/// away it takes four.
// work-bound: construction — the march halves its step and goes by other points; a section refuses
const NEWTON_STEPS: usize = 64;

/// How short a step has to be, as a share of the length solved in, for a
/// solve that has stopped shrinking its steps to have settled.
const SETTLED: f64 = 1e-6;

/// How many places round the circle about a chamfer's two feet are tried
/// for its point of the edge.
// work-bound: unspendable — always all of them; it picks where a solve starts
const CIRCLE_PLACES: usize = 64;

/// The most the spine may turn between two points of the march, and the
/// turn below which the next step grows, in radians. The march only has
/// to stay on its branch and give the parameter a smooth speed.
const MARCH_TURN: f64 = 0.15;
const MARCH_GROW: f64 = 0.06;

/// How many times in a row a step of the march is halved.
// work-bound: cap — refuses as `BlendFitError::SpineLost`
const MARCH_HALVINGS: usize = 24;

/// How many places along a stretch are tried for the one nearest the
/// witness, and how finely that one is then placed: it says only how far
/// the witness is.
// work-bound: unspendable — always all of them; it picks where the closest place is sought
const WITNESS_CELLS: usize = 1024;
const WITNESS_STEP: f64 = 1e-12;

/// The most points a march takes: some hundred turns.
// work-bound: cap — refuses as `BlendFitError::SpineLost`
const MARCH_POINTS: usize = 8192;

/// A blend's description, read: its supports, and the level of each that
/// the spine runs at.
#[derive(Clone, Copy, Debug)]
pub(super) struct Band {
    pub(super) form: BlendForm,
    pub(super) supports: [Support; 2],
    /// `±1`: the side of each support, along its chart normal.
    pub(super) signs: [f64; 2],
    pub(super) length: f64,
    /// The signed distance from each support at which the spine runs: the
    /// ball's radius on its side, or none.
    pub(super) levels: [f64; 2],
    pub(super) witness: Point3<f64>,
}

/// One section of the band, by its spine point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Station {
    pub(super) feet: [Point3<f64>; 2],
    /// A ball's middle control point, homogeneous, and its weight.
    middle: Option<(Point3<f64>, f64)>,
}

fn cross_solve(rows: [Vec3<f64>; 3], rhs: [f64; 3]) -> Vec3<f64> {
    let [a, b, c] = rows;
    let (bc, ca, ab) = (b.cross(c), c.cross(a), a.cross(b));
    (bc * rhs[0] + ca * rhs[1] + ab * rhs[2]) * (1.0 / a.dot(bc))
}

/// `step` iterated on `x` until a step does no more: it is no shorter
/// than the one before it, or it moves nothing of the size of `reach`,
/// the longest length that the solve reads. The second is needed near a
/// coordinate plane, where that one coordinate goes on closing in, by
/// steps that each still shrink, after the lengths of the solve have
/// stopped changing.
///
/// `reach` is taken where the solve starts, since `x` moves by no more
/// than some `length` from there. A lost step is under half the spacing
/// of the numbers at `reach`, which is as closely as a point so far out,
/// or its offset from a support so far off, is held at all: far from the
/// origin the solve ends no coarser than the points it is given, and
/// [`SETTLED`] still holds the step to `length` for a small feature
/// there. The certificate takes neither on trust: it bounds how far the
/// fit is from the spine itself.
///
/// `None` where neither happens while the steps are
/// shorter than [`SETTLED`] of `length`, the size of what is solved.
pub(super) fn newton(
    mut x: Point3<f64>,
    length: f64,
    reach: f64,
    step: impl Fn(Point3<f64>) -> Vec3<f64>,
) -> Option<Point3<f64>> {
    let mut before = f64::INFINITY;
    for _ in 0..NEWTON_STEPS {
        let d = step(x);
        let size = d.norm();
        if !size.is_finite() {
            return None;
        }
        x = x + d;
        let lost = d.to_array().iter().all(|d| reach + d.abs() <= reach);
        if size <= SETTLED * length && (size >= before || lost) {
            return Some(x);
        }
        before = size;
    }
    None
}

impl Band {
    pub(super) fn of(description: &BlendDescription<f64>) -> Result<Self, BlendDescriptionError> {
        let length = description.length;
        if !(length.is_finite() && length > 0.0) {
            return Err(BlendDescriptionError::Length { length });
        }
        let [a, b] = &description.supports;
        let signs = [a.side, b.side].map(|s| match s {
            NormalSide::Along => 1.0,
            NormalSide::Against => -1.0,
        });
        let levels = match description.form {
            BlendForm::Ball => signs.map(|s| s * length),
            BlendForm::Chamfer => [0.0; 2],
        };
        let witness = description.witness;
        let supports = [
            Support::of(0, &a.surface, witness, levels[0])?,
            Support::of(1, &b.surface, witness, levels[1])?,
        ];
        for (support, level) in supports.iter().zip(levels) {
            support.admits_level(level)?;
        }
        Ok(Self {
            form: description.form,
            supports,
            signs,
            length,
            levels,
            witness,
        })
    }

    /// The spine's tangent field, not unit: the cross of the two normals.
    fn tangent(&self, x: Point3<f64>) -> Vec3<f64> {
        self.supports[0].normal(x).cross(self.supports[1].normal(x))
    }

    /// The longest length that a solve near `x` reads: that of `x`, its
    /// offset from a support's origin, or the band's own.
    fn reach(&self, x: Point3<f64>) -> f64 {
        let from = |p: Point3<f64>| (x - p).norm();
        self.supports
            .iter()
            .fold(from(Point3::origin()).max(self.length), |reach, s| {
                reach.max(from(s.origin()))
            })
    }

    fn residuals(&self, x: Point3<f64>) -> [f64; 2] {
        [0, 1].map(|i| self.supports[i].distance(x) - self.levels[i])
    }

    /// The spine point near `x` where `third` holds too: Newton's method
    /// on the two levels and one more equation, given at a point by its
    /// gradient and by what it falls short.
    fn spine_point(
        &self,
        x: Point3<f64>,
        third: impl Fn(Point3<f64>) -> (Vec3<f64>, f64),
    ) -> Option<Point3<f64>> {
        newton(x, self.length, self.reach(x), |x| {
            let [f, g] = self.residuals(x);
            let normals = self.supports.map(|s| s.normal(x));
            let (row, short) = third(x);
            cross_solve([normals[0], normals[1], row], [-f, -g, short])
        })
    }

    /// The spine point near `x`, each step square to the spine.
    fn onto_spine(&self, x: Point3<f64>) -> Option<Point3<f64>> {
        self.spine_point(x, |x| (self.tangent(x), 0.0))
    }

    /// The spine point near `x` in the plane through `p` square to `n`.
    pub(super) fn in_plane(
        &self,
        x: Point3<f64>,
        p: Point3<f64>,
        n: Vec3<f64>,
    ) -> Option<Point3<f64>> {
        self.spine_point(x, |x| (n, (p - x).dot(n)))
    }

    /// The spine point near `x` whose own normal plane holds `p`.
    fn square_to_spine(&self, x: Point3<f64>, p: Point3<f64>) -> Option<Point3<f64>> {
        self.spine_point(x, |x| {
            let [s0, s1] = &self.supports;
            let (n0, n1, a) = (s0.normal(x), s1.normal(x), p - x);
            let t = n0.cross(n1);
            // The gradient of (x − p)·t(x), the tangent turning with x.
            let turning = s0.turn(x, n1.cross(a)) + s1.turn(x, a.cross(n0));
            (t - turning, a.dot(t))
        })
    }

    /// The spine point whose section holds both feet, for the certifier:
    /// near where the feet say it is, in its own normal plane through the
    /// point halfway between them.
    ///
    /// A ball's feet say where its centre is. A chamfer's stand a setback
    /// from their point of the edge, so it is on the circle of the points
    /// that far from both, where that is on both supports. It is sought
    /// from each place where the circle comes nearest to being so, and the
    /// point nearest to being a setback from both feet is taken, of two as
    /// near either one, which the branch limb then answers for. From
    /// between the feet the solve could end on another curve of the
    /// crossing, where the supports meet at a small angle.
    pub(super) fn spine_of_feet(&self, feet: [Point3<f64>; 2]) -> Option<Point3<f64>> {
        let middle = feet[0].mid(feet[1]);
        let from = |near| self.square_to_spine(self.onto_spine(near)?, middle);
        if self.form == BlendForm::Ball {
            return from(feet[0] + self.supports[0].normal(feet[0]) * self.levels[0]);
        }
        let half = (feet[1] - feet[0]) * 0.5;
        let radius = (self.length.powi(2) - half.norm_squared()).max(0.0).sqrt();
        // Any direction square to the line through the feet: the circle is
        // gone round whole.
        let least = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
            .into_iter()
            .min_by(|a, b| a.dot(half).abs().total_cmp(&b.dot(half).abs()))?;
        let up = least.cross(half).normalize();
        let across = up.cross(half).normalize();
        #[allow(clippy::cast_precision_loss)]
        let round = (0..CIRCLE_PLACES).map(|k| {
            let turn = Period::<f64>::angle().length() * k as f64 / CIRCLE_PLACES as f64;
            let (sin, cos) = Real::sin_cos(turn);
            let x = middle + (up * cos + across * sin) * radius;
            let [f, g] = self.residuals(x);
            (f.abs().max(g.abs()), x)
        });
        let round: Vec<(f64, Point3<f64>)> = round.collect();
        let off = |s: &Point3<f64>| {
            let off = |p: Point3<f64>| ((*s - p).norm() - self.length).abs();
            off(feet[0]).max(off(feet[1]))
        };
        (0..round.len())
            .filter(|&k| {
                let beside = [k + 1, k + round.len() - 1].map(|j| round[j % round.len()].0);
                round[k].0 < beside[0] && round[k].0 <= beside[1]
            })
            .filter_map(|k| from(round[k].1))
            .min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// Whether the certificate's branch limb can hold at the spine point
    /// `s` for the witness: that limb's own contraction, read at the one
    /// point and in plain floats, so it is a necessary condition.
    fn witness_is_beside(&self, s: Point3<f64>) -> bool {
        let away = (s - self.witness).norm();
        let room = 0.25 * self.size(s).min(self.length);
        let curving = |reach: f64| {
            let [k, l] = self.supports.map(|b| b.curving(s, reach + away));
            (k.powi(2) + l.powi(2)).sqrt()
        };
        let cos = self.supports[0].normal(s).dot(self.supports[1].normal(s));
        let sigma = (1.0 - cos.abs()).sqrt() - curving(0.0) * away;
        let near = 2.0 * core::f64::consts::SQRT_2 * away / sigma;
        sigma > 0.0 && near <= room && curving(near) * near / sigma <= 0.5
    }

    /// How far a point can go from the spine point `x` with both distances
    /// smooth and both feet on their supports.
    fn size(&self, x: Point3<f64>) -> f64 {
        [0, 1]
            .iter()
            .fold(f64::INFINITY, |size, &i| size.min(self.supports[i].size(x)))
    }

    /// Whether the section at the spine point `x` has its two feet: a
    /// ball's each on its support, and a chamfer's one on each. The refusal
    /// names the first support where that is not so, or not shown.
    pub(super) fn has_feet(&self, x: Point3<f64>) -> Result<(), BlendFitError> {
        let (length, at) = (self.length, x.to_array());
        let refusal = |support| match self.form {
            BlendForm::Ball => BlendFitError::PastTheApex {
                support,
                length,
                at,
            },
            BlendForm::Chamfer => BlendFitError::FeetNotShown {
                support,
                length,
                at,
            },
        };
        let has = |support: &Support| match self.form {
            BlendForm::Ball => support.holds_the_contact(x),
            BlendForm::Chamfer => support.has_one_foot_each_side(x, length),
        };
        self.supports
            .iter()
            .position(|support| !has(support))
            .map_or(Ok(()), |support| Err(refusal(support)))
    }

    /// The section at the spine point `x`.
    fn station(&self, x: Point3<f64>) -> Option<Station> {
        let r = self.length;
        let normals = self.supports.map(|s| s.normal(x));
        match self.form {
            BlendForm::Ball => {
                // From the centre to each contact.
                let m = [0, 1].map(|i| normals[i] * -self.signs[i]);
                let cos = m[0].dot(m[1]);
                let half = ((1.0 + cos) * 0.5).sqrt();
                let middle = x + (m[0] + m[1]) * (r / (1.0 + cos));
                Some(Station {
                    feet: m.map(|m| x + m * r),
                    middle: Some((
                        Point3::new(middle.x * half, middle.y * half, middle.z * half),
                        half,
                    )),
                })
            }
            BlendForm::Chamfer => {
                let t = self.tangent(x);
                let foot = |i: usize| {
                    let (n, o) = (normals[i], normals[1 - i]);
                    let toward = (o - n * o.dot(n)) * self.signs[1 - i];
                    let guess = x + toward * (r / toward.norm());
                    newton(guess, r, self.reach(guess), |p| {
                        let a = p - x;
                        let (toward, away) = a.direction_and_length();
                        cross_solve(
                            [self.supports[i].normal(p), toward, t],
                            [-self.supports[i].distance(p), r - away, -a.dot(t)],
                        )
                    })
                };
                Some(Station {
                    feet: [foot(0)?, foot(1)?],
                    middle: None,
                })
            }
        }
    }
}

/// Where along `u` a round had too few stations to make a spline.
#[derive(Clone, Debug)]
pub(super) struct Coarse(pub(super) Vec<(f64, f64)>);

/// The spine over a stretch, as a curve on `[0, 1]` that gives each
/// parameter a plane to look for its spine point in.
pub(super) enum Guide {
    Open(Box<NurbsCurve3<f64>>),
    Closed(Box<PeriodicNurbs3<f64>>),
}

impl Guide {
    /// The march along the spine from the stretch's start to its end.
    ///
    /// Each step goes along the tangent and back onto the spine in the
    /// plane square to the step. It is taken again at half the length
    /// where the spine turned too much. The end is the first plane square
    /// to the spine at the end point that the march crosses forwards
    /// within a step of that point.
    pub(super) fn follow(
        band: &Band,
        stretch: &SpineStretch<f64>,
        tolerance: f64,
    ) -> Result<Self, BlendFitError> {
        let lost = |x: Point3<f64>| BlendFitError::SpineLost { at: x.to_array() };
        let start = band
            .onto_spine(stretch.start)
            .ok_or_else(|| lost(stretch.start))?;
        band.has_feet(start)?;
        let sense = if band.tangent(start).dot(stretch.along) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let tangent = |x: Point3<f64>| (band.tangent(x) * sense).normalize();
        let (end, closes) = match stretch.end {
            StretchEnd::Closes => (start, true),
            StretchEnd::At(p) => (band.onto_spine(p).ok_or_else(|| lost(p))?, false),
        };
        let gap = (end - start).norm();
        if !closes && gap <= tolerance {
            return Err(BlendFitError::EndsMeet { gap, tolerance });
        }
        let ahead = tangent(end);
        let scale = band.size(start);
        let mut h = if scale.is_finite() {
            scale * MARCH_GROW
        } else {
            gap * MARCH_GROW
        };
        let mut points = vec![start];
        let mut x = start;
        let mut halvings = 0;
        let search = geom_core::work::Search::open();
        loop {
            search.round();
            let t = tangent(x);
            let next = band
                .in_plane(x + t * h, x + t * h, t)
                .filter(|n| tangent(*n).dot(t) >= Real::cos(MARCH_TURN));
            let Some(next) = next else {
                h *= 0.5;
                halvings += 1;
                if halvings > MARCH_HALVINGS {
                    return Err(lost(x));
                }
                continue;
            };
            let (before, after) = ((x - end).dot(ahead), (next - end).dot(ahead));
            if before < 0.0 && after >= 0.0 && (next - end).norm() <= 2.0 * h {
                break;
            }
            if points.len() >= MARCH_POINTS {
                return Err(lost(x));
            }
            points.push(next);
            if tangent(next).dot(t) >= Real::cos(MARCH_GROW) {
                h *= 1.5;
            }
            halvings = 0;
            x = next;
        }
        // A last step that is a sliver of the one before it would put a
        // kink in the parameter's speed.
        if points.len() > 2 {
            let k = points.len();
            if (end - points[k - 1]).norm() < 0.5 * (points[k - 1] - points[k - 2]).norm() {
                points.pop();
            }
        }
        if closes {
            Ok(Self::Closed(Box::new(PeriodicNurbs3::interpolate(
                &points,
            )?)))
        } else {
            // A cubic needs four points: a straight stretch marches in
            // fewer.
            points.push(end);
            while points.len() < 4 {
                let mut finer = Vec::new();
                for w in points.windows(2) {
                    let middle = w[0].mid(w[1]);
                    finer.push(w[0]);
                    finer.push(band.onto_spine(middle).ok_or_else(|| lost(middle))?);
                }
                finer.push(end);
                points = finer;
            }
            Ok(Self::Open(Box::new(NurbsCurve3::interpolate(&points, 3)?)))
        }
    }

    pub(super) fn closes(&self) -> bool {
        matches!(self, Self::Closed(_))
    }

    pub(super) fn at(&self, u: f64) -> (Point3<f64>, Vec3<f64>) {
        match self {
            Self::Open(c) => (c.eval(u), c.deriv(u)),
            Self::Closed(c) => (c.eval(u), c.deriv(u)),
        }
    }

    /// How far the band's witness stands from the stretch, where that is
    /// too far for the certificate to tell the branch by it.
    pub(super) fn misses_the_witness(&self, band: &Band) -> Option<f64> {
        let far = |u: f64| (self.at(u).0 - band.witness).norm();
        let cells = WITNESS_CELLS;
        #[allow(clippy::cast_precision_loss)]
        let mut u = (0..=cells)
            .map(|k| k as f64 / cells as f64)
            .fold(0.0, |best, u| if far(u) < far(best) { u } else { best });
        #[allow(clippy::cast_precision_loss)]
        let mut h = 1.0 / cells as f64;
        while h > WITNESS_STEP {
            h *= 0.5;
            u = [(u - h).max(0.0), (u + h).min(1.0)]
                .into_iter()
                .fold(u, |best, u| if far(u) < far(best) { u } else { best });
        }
        let (p, n) = self.at(u);
        let s = band.in_plane(p, p, n).unwrap_or(p);
        (!band.witness_is_beside(s)).then(|| (s - band.witness).norm())
    }

    /// The section at `u`.
    pub(super) fn station(&self, band: &Band, u: f64) -> Result<Station, BlendFitError> {
        let (p, n) = self.at(u);
        band.in_plane(p, p, n)
            .and_then(|x| band.station(x))
            .ok_or_else(|| BlendFitError::SpineLost { at: p.to_array() })
    }

    /// A point of the spine where the band folds over itself, as the
    /// sections at `params` have it: a foot of the next section is further
    /// back.
    pub(super) fn folds(&self, band: &Band, params: &[f64]) -> Option<[f64; 3]> {
        let feet = |u: f64| self.station(band, u).map(|s| s.feet).ok();
        let mut before = params.first().and_then(|u| feet(*u));
        for w in params.windows(2) {
            let after = feet(w[1]);
            let (from, to) = (self.at(w[0]).0, self.at(w[1]).0);
            let back = before
                .zip(after)
                .is_some_and(|(p, q)| p.iter().zip(q).any(|(p, q)| (q - *p).dot(to - from) < 0.0));
            if back {
                return Some(from.to_array());
            }
            before = after;
        }
        None
    }

    /// **The fit through the sections at `params`**: cubic along the band
    /// through the sections' homogeneous control points, every column
    /// alone, so each stands for one section. Its first and last rows are
    /// the first and last sections themselves. [`Coarse`] where the spline
    /// through too few of them takes a weight that is not positive.
    pub(super) fn fit(
        &self,
        band: &Band,
        params: &[f64],
    ) -> Result<Result<NurbsSurface<f64>, Coarse>, BlendFitError> {
        let sections = if self.closes() {
            &params[..params.len() - 1]
        } else {
            params
        };
        let rows = sections
            .iter()
            .map(|u| {
                let s = self.station(band, *u)?;
                let mut row = s.feet[0].to_array().to_vec();
                row.extend(s.feet[1].to_array());
                if let Some((p, w)) = s.middle {
                    row.extend(p.to_array());
                    row.push(w);
                }
                Ok(row)
            })
            .collect::<Result<Vec<_>, BlendFitError>>()?;
        let (ku, net) = if self.closes() {
            interpolate_periodic_columns(params, &rows)?
        } else {
            let (ku, mut net) = interpolate_columns(params, 3, &rows)?;
            let last = net.len() - 1;
            net[0].clone_from(&rows[0]);
            net[last].clone_from(&rows[rows.len() - 1]);
            (ku, net)
        };
        let structure = |e| BlendFitError::Structure(Built::new(e));
        let across = match band.form {
            BlendForm::Ball => KnotVector::bezier(2, (0.0, 1.0)),
            BlendForm::Chamfer => KnotVector::bezier(1, (0.0, 1.0)),
        }
        .map_err(structure)?;
        let dips: Vec<(f64, f64)> = net
            .iter()
            .enumerate()
            .filter(|(_, row)| row.get(9).is_some_and(|w| *w <= 0.0))
            .map(|(j, _)| (ku.knots()[j], ku.knots()[j + ku.degree() + 1]))
            .collect();
        if !dips.is_empty() {
            return Ok(Err(Coarse(dips)));
        }
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for row in &net {
            let point = |k: usize, w: f64| Point3::new(row[k] / w, row[k + 1] / w, row[k + 2] / w);
            control.push(point(0, 1.0));
            weights.push(1.0);
            if band.form == BlendForm::Ball {
                control.push(point(6, row[9]));
                weights.push(row[9]);
            }
            control.push(point(3, 1.0));
            weights.push(1.0);
        }
        NurbsSurface::new(ku, across, control, weights)
            .map(Ok)
            .map_err(structure)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom::{BlendDescription, BlendForm, BlendSupport, Frame, NormalSide, Radius, Surface};
    use geom_core::Tol;

    use super::{Band, Point3, Vec3, newton};

    /// **A step rule that closes in by a fixed share each time is followed
    /// to rounding, or refused.** *Breaks if* the solve stops at the first
    /// step that is short beside the length, which leaves the point off by
    /// as much as the step.
    #[test]
    fn a_solve_ends_at_rounding_or_not_at_all() {
        let from = Point3::new(1e-3, 0.0, 0.0);
        let closing = |share: f64| {
            newton(from, 1e-3, from.x, |x| {
                Vec3::new(-x.x * (1.0 - share), 1.0 - (1.0 + x.y), 0.0)
            })
        };
        for share in [0.0, 0.3, 0.55] {
            assert!(closing(share).is_none_or(|x| x.x.abs() <= 1e-15), "{share}");
        }
        assert!(closing(0.0).is_some());
        assert!(closing(0.99).is_none());
    }

    /// **The spine point square to a point past the spine's own centre of
    /// bend is found**: an edge of radius 1 cm, and a point 1.5 cm in from
    /// it. *Breaks if* the solve leaves out how the spine's tangent turns,
    /// whose steps there each go half as far again as the last.
    #[test]
    fn a_point_past_the_bends_centre_has_its_spine_point() {
        let frame = Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let radius = Radius::fixture(0.01, Tol::witness());
        let supports = [
            Surface::Plane { frame },
            Surface::Cylinder { frame, radius },
        ]
        .map(|surface| BlendSupport {
            surface,
            side: NormalSide::Along,
        });
        let band = Band::of(&BlendDescription {
            form: BlendForm::Chamfer,
            supports,
            length: 0.001,
            witness: Point3::new(0.01, 0.0, 0.0),
        })
        .unwrap();
        let (sin, cos) = 0.1_f64.sin_cos();
        let from = Point3::new(0.01 * cos, 0.01 * sin, 0.0);
        let found = band
            .square_to_spine(from, Point3::new(-0.005, 0.0, 0.0))
            .unwrap();
        assert!((found - band.witness).norm() < 1e-15, "{found:?}");
    }
}
