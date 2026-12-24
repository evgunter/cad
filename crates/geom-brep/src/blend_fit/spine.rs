//! **The spine, in `f64`**: the curve where both supports stand at their
//! levels, followed and sampled. Nothing here is a proof. The certificate
//! reads what these solves return and bounds how far off it is.

use geom::curves::fit::interpolate_columns;
use geom::curves::{NurbsCurve3, PeriodicNurbs3, interpolate_periodic_columns};
use geom::{BlendDescription, BlendForm, NormalSide, NurbsSurface};
use geom_core::spline::{Built, KnotVector};
use geom_core::{Point3, Real, Vec3};

use super::support::Support;
use super::{BlendDescriptionError, BlendFitError, SpineStretch, StretchEnd};

/// The most Newton steps a solve takes. From a guess a step of the march
/// away it takes four.
const NEWTON_STEPS: usize = 64;

/// How short a step has to be, as a share of the length solved in, for a
/// solve that has stopped shrinking its steps to have settled.
const SETTLED: f64 = 1e-6;

/// The most the spine may turn between two points of the march, and the
/// turn below which the next step grows, in radians. The march only has
/// to stay on its branch and give the parameter a smooth speed.
const MARCH_TURN: f64 = 0.15;
const MARCH_GROW: f64 = 0.06;

/// How many times in a row a step of the march is halved.
const MARCH_HALVINGS: usize = 24;

/// How many places along a stretch are tried for the one nearest the
/// witness, and how finely that one is then placed: it says only how far
/// the witness is.
const WITNESS_CELLS: usize = 1024;
const WITNESS_STEP: f64 = 1e-12;

/// The most points a march takes: some hundred turns.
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

/// One Newton step, and how much of its length rounding alone can make.
#[derive(Clone, Copy, Debug)]
struct Step {
    by: Vec3<f64>,
    noise: f64,
}

/// An equation of a solve at a point.
#[derive(Clone, Copy, Debug)]
struct Row {
    gradient: Vec3<f64>,
    /// What the point falls short of it by.
    short: f64,
    /// The most that `short` can grow by for each metre that the lengths
    /// in it are off.
    steep: f64,
}

/// The most that rounding puts into one equation's shortfall, as a share
/// of the longest length read ([`Band::reach`]), counted for
/// [`Support::distance`], the longest of them, in roundings of half an
/// [`f64::EPSILON`]: 7 for the offset from the axis (one for `x − o`, five
/// for its part along the axis, one for the difference), 3 for its norm
/// (three on the sum of squares, halved by the root, and the root's own),
/// 2 for taking off the radius and the level, and 1 because the point
/// itself is held rounded.
const ROUNDING: f64 = 13.0 * 0.5 * f64::EPSILON;

/// The step to where three equations hold, `reach` the longest length in
/// them.
///
/// The step is the shortfalls times the inverse matrix, whose columns are
/// the cross products over the determinant. So the rounding in a
/// shortfall comes into the step times its column's length, and a zero
/// that is found has steps of up to their sum.
fn step(rows: [Row; 3], reach: f64) -> Step {
    let [a, b, c] = rows.map(|row| row.gradient);
    let columns = [b.cross(c), c.cross(a), a.cross(b)];
    let over = 1.0 / a.dot(columns[0]);
    let mut by = Vec3::new(0.0, 0.0, 0.0);
    let mut noise = 0.0;
    for (row, column) in rows.iter().zip(columns) {
        by = by + column * row.short;
        noise += column.norm() * row.steep;
    }
    Step {
        by: by * over,
        noise: noise * over.abs() * ROUNDING * reach,
    }
}

/// `step` iterated on `x` until rounding is all that is left: a step no
/// longer than rounding can make it, or no shorter than the one before it.
/// Neither alone serves. Where the point lies near a coordinate plane that
/// coordinate goes on closing in far below the others' rounding, so steps
/// that mean nothing still shrink, and the noise is a bound that the steps
/// need not come under. `None` where the steps do neither while they are
/// shorter than [`SETTLED`] of `length`, the size of what is solved.
fn newton(
    mut x: Point3<f64>,
    length: f64,
    step: impl Fn(Point3<f64>) -> Step,
) -> Option<Point3<f64>> {
    let mut before = f64::INFINITY;
    for _ in 0..NEWTON_STEPS {
        let Step { by, noise } = step(x);
        let size = by.norm();
        if !size.is_finite() {
            return None;
        }
        x = x + by;
        if size <= SETTLED * length && (size >= before || size <= noise) {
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
        let supports = [Support::of(0, &a.surface)?, Support::of(1, &b.surface)?];
        let signs = [a.side, b.side].map(|s| match s {
            NormalSide::Along => 1.0,
            NormalSide::Against => -1.0,
        });
        let levels = match description.form {
            BlendForm::Ball => signs.map(|s| s * length),
            BlendForm::Chamfer => [0.0; 2],
        };
        for (support, level) in supports.iter().zip(levels) {
            support.admits_level(level)?;
            if description.form == BlendForm::Chamfer {
                support.one_foot_each_side(length)?;
            }
        }
        Ok(Self {
            form: description.form,
            supports,
            signs,
            length,
            levels,
            witness: description.witness,
        })
    }

    /// The spine's tangent field, not unit: the cross of the two normals.
    fn tangent(&self, x: Point3<f64>) -> Vec3<f64> {
        self.supports[0].normal(x).cross(self.supports[1].normal(x))
    }

    /// The longest length that a solve reads at `x`: `x` itself, its
    /// offset from a support's origin, or the band's own.
    fn reach(&self, x: Point3<f64>) -> f64 {
        let from = |p: Point3<f64>| (x - p).norm();
        self.supports.iter().fold(
            from(Point3::new(0.0, 0.0, 0.0)).max(self.length),
            |reach, s| reach.max(from(s.origin())),
        )
    }

    /// That `x` stands on support `i` at `level`.
    fn stands(&self, i: usize, level: f64, x: Point3<f64>) -> Row {
        Row {
            gradient: self.supports[i].normal(x),
            short: level - self.supports[i].distance(x),
            steep: 1.0,
        }
    }

    /// The spine point near `x` where `third` holds too: Newton's method
    /// on the two levels and one more equation.
    fn spine_point(
        &self,
        x: Point3<f64>,
        third: impl Fn(Point3<f64>) -> Row,
    ) -> Option<Point3<f64>> {
        newton(x, self.length, |x| {
            let [a, b] = [0, 1].map(|i| self.stands(i, self.levels[i], x));
            step([a, b, third(x)], self.reach(x))
        })
    }

    /// The spine point near `x`, each step square to the spine.
    fn onto_spine(&self, x: Point3<f64>) -> Option<Point3<f64>> {
        self.spine_point(x, |x| Row {
            gradient: self.tangent(x),
            short: 0.0,
            steep: 0.0,
        })
    }

    /// The spine point near `x` in the plane through `p` square to `n`.
    fn in_plane(&self, x: Point3<f64>, p: Point3<f64>, n: Vec3<f64>) -> Option<Point3<f64>> {
        self.spine_point(x, |x| Row {
            gradient: n,
            short: (p - x).dot(n),
            steep: n.norm(),
        })
    }

    /// The spine point near `x` whose own normal plane holds `p`.
    fn square_to_spine(&self, x: Point3<f64>, p: Point3<f64>) -> Option<Point3<f64>> {
        self.spine_point(x, |x| {
            let [s0, s1] = &self.supports;
            let (n0, n1, a) = (s0.normal(x), s1.normal(x), p - x);
            let t = n0.cross(n1);
            // The gradient of (x − p)·t(x), the tangent turning with x.
            let turning = s0.turn(x, n1.cross(a)) + s1.turn(x, a.cross(n0));
            Row {
                gradient: t - turning,
                short: a.dot(t),
                steep: t.norm() + turning.norm(),
            }
        })
    }

    /// The spine point whose section holds both feet, for the certifier:
    /// near where the feet say it is, in its own normal plane through the
    /// point halfway between them.
    pub(super) fn spine_of_feet(&self, feet: [Point3<f64>; 2]) -> Option<Point3<f64>> {
        let middle = feet[0].mid(feet[1]);
        let near = match self.form {
            BlendForm::Ball => feet[0] + self.supports[0].normal(feet[0]) * self.levels[0],
            BlendForm::Chamfer => middle,
        };
        self.square_to_spine(self.onto_spine(near)?, middle)
    }

    /// Whether the certificate's branch limb can hold at the spine point
    /// `s` for the witness: that limb's own contraction, read at the one
    /// point and in plain floats, so it is a necessary condition.
    fn witness_is_beside(&self, s: Point3<f64>) -> bool {
        let away = (s - self.witness).norm();
        let room = 0.25
            * [0, 1].iter().fold(self.length, |room, &i| {
                self.supports[i]
                    .radius()
                    .map_or(room, |r| room.min(r + self.levels[i]))
            });
        let curving =
            |reach: f64| [0, 1].map(|i| self.supports[i].curving(self.levels[i], reach + away));
        let cos = self.supports[0].normal(s).dot(self.supports[1].normal(s));
        let [k, l] = curving(room);
        let sigma = (1.0 - cos.abs() - (k + l) * away).sqrt();
        let near = 2.0 * core::f64::consts::SQRT_2 * away / sigma;
        let [k, l] = curving(near);
        near <= room && (k.powi(2) + l.powi(2)).sqrt() * near / sigma <= 0.5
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
                    newton(guess, r, |p| {
                        let a = p - x;
                        let (toward, away) = a.direction_and_length();
                        let far = Row {
                            gradient: toward,
                            short: r - away,
                            steep: 1.0,
                        };
                        let square = Row {
                            gradient: t,
                            short: -a.dot(t),
                            steep: t.norm(),
                        };
                        step([self.stands(i, 0.0, p), far, square], self.reach(p))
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
        let scale = band
            .supports
            .iter()
            .filter_map(Support::radius)
            .fold(f64::INFINITY, f64::min);
        let mut h = if scale.is_finite() {
            scale * MARCH_GROW
        } else {
            gap * MARCH_GROW
        };
        let mut points = vec![start];
        let mut x = start;
        let mut halvings = 0;
        loop {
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

    use super::{Band, Point3, Step, Vec3, newton};

    /// **A step rule that closes in by a fixed share each time is followed
    /// to rounding, or refused.** *Breaks if* the solve stops at the first
    /// step that is short beside the length, which leaves the point off by
    /// as much as the step.
    #[test]
    fn a_solve_ends_at_rounding_or_not_at_all() {
        let from = Point3::new(1e-3, 0.0, 0.0);
        let closing = |share: f64| {
            newton(from, 1e-3, |x| Step {
                by: Vec3::new(-x.x * (1.0 - share), 1.0 - (1.0 + x.y), 0.0),
                noise: 0.5 * f64::EPSILON * from.x,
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
