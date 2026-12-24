//! **The spine, in `f64`**: the curve where both supports stand at their
//! levels, followed and sampled. Nothing here is a proof. The certificate
//! reads what these solves return and bounds how far off it is.

use geom::curves::fit::interpolate_columns;
use geom::curves::{NurbsCurve3, PeriodicNurbs3, interpolate_periodic_columns};
use geom::{BlendDescription, BlendForm, NormalSide, NurbsSurface};
use geom_core::spline::{Built, KnotVector};
use geom_core::{Point3, Vec3};

use super::support::Support;
use super::{BlendFitError, SpineStretch, StretchEnd};

/// The most Newton steps a solve takes. From a guess a step of the march
/// away it takes four.
const NEWTON_STEPS: usize = 32;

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
struct Station {
    feet: [Point3<f64>; 2],
    /// A ball's middle control point, homogeneous, and its weight.
    middle: Option<(Point3<f64>, f64)>,
}

fn cross_solve(rows: [Vec3<f64>; 3], rhs: [f64; 3]) -> Vec3<f64> {
    let [a, b, c] = rows;
    let (bc, ca, ab) = (b.cross(c), c.cross(a), a.cross(b));
    (bc * rhs[0] + ca * rhs[1] + ab * rhs[2]) * (1.0 / a.dot(bc))
}

/// `step` iterated on `x` for as long as each step is under half the one
/// before it, which Newton's are until rounding is all that is left.
/// `None` where they stop shrinking while still longer than
/// [`SETTLED`] of `length`, the size of what is solved.
fn newton(
    mut x: Point3<f64>,
    length: f64,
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
        if size + size >= before && size <= SETTLED * length {
            return Some(x);
        }
        before = size;
    }
    None
}

impl Band {
    pub(super) fn of(description: &BlendDescription<f64>) -> Result<Self, BlendFitError> {
        let length = description.length;
        if !(length.is_finite() && length > 0.0) {
            return Err(BlendFitError::Length { length });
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

    fn residuals(&self, x: Point3<f64>) -> [f64; 2] {
        [0, 1].map(|i| self.supports[i].distance(x) - self.levels[i])
    }

    /// The spine point near `x`, each step square to the spine.
    fn onto_spine(&self, x: Point3<f64>) -> Option<Point3<f64>> {
        newton(x, self.length, |x| {
            let [f, g] = self.residuals(x);
            let normals = self.supports.map(|s| s.normal(x));
            cross_solve([normals[0], normals[1], self.tangent(x)], [-f, -g, 0.0])
        })
    }

    /// The spine point near `x` in the plane through `p` square to `n`.
    pub(super) fn in_plane(
        &self,
        x: Point3<f64>,
        p: Point3<f64>,
        n: Vec3<f64>,
    ) -> Option<Point3<f64>> {
        newton(x, self.length, |x| {
            let [f, g] = self.residuals(x);
            let normals = self.supports.map(|s| s.normal(x));
            cross_solve([normals[0], normals[1], n], [-f, -g, (p - x).dot(n)])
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
        let on = self.onto_spine(near)?;
        newton(on, self.length, |x| {
            let [f, g] = self.residuals(x);
            let normals = self.supports.map(|s| s.normal(x));
            let t = self.tangent(x);
            cross_solve([normals[0], normals[1], t], [-f, -g, (middle - x).dot(t)])
        })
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

/// The spine over a stretch, as a curve on `[0, 1]` that gives each
/// parameter a plane to look for its spine point in.
pub(super) enum Guide {
    Open(NurbsCurve3<f64>),
    Closed(PeriodicNurbs3<f64>),
}

impl Guide {
    /// The march along the spine from the stretch's start to its end.
    ///
    /// Each step goes along the tangent and back onto the spine in the
    /// plane square to the step. It is taken again at half the length
    /// where the spine turned too much. The end is the first plane square
    /// to the spine at the end point that the march crosses forwards
    /// within a step of that point.
    pub(super) fn follow(band: &Band, stretch: &SpineStretch<f64>) -> Result<Self, BlendFitError> {
        let lost = |x: Point3<f64>| BlendFitError::SpineLost { at: x.to_array() };
        let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
        let start = band
            .onto_spine(stretch.start)
            .ok_or_else(|| lost(stretch.start))?;
        let sense = if band.tangent(start).dot(stretch.along) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let tangent = |x: Point3<f64>| unit(band.tangent(x) * sense);
        let (end, closes) = match stretch.end {
            StretchEnd::Closes => (start, true),
            StretchEnd::At(p) => (band.onto_spine(p).ok_or_else(|| lost(p))?, false),
        };
        let ahead = tangent(end);
        let scale = band
            .supports
            .iter()
            .filter_map(Support::radius)
            .fold(f64::INFINITY, f64::min);
        let mut h = if scale.is_finite() {
            scale * MARCH_GROW
        } else {
            (end - start).norm() * MARCH_GROW
        };
        let mut points = vec![start];
        let mut x = start;
        let mut halvings = 0;
        loop {
            let t = tangent(x);
            let next = band
                .in_plane(x + t * h, x + t * h, t)
                .filter(|n| tangent(*n).dot(t) >= MARCH_TURN.cos());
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
            if tangent(next).dot(t) >= MARCH_GROW.cos() {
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
            Ok(Self::Closed(PeriodicNurbs3::interpolate(&points)?))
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
            Ok(Self::Open(NurbsCurve3::interpolate(&points, 3)?))
        }
    }

    pub(super) fn closes(&self) -> bool {
        matches!(self, Self::Closed(_))
    }

    /// The section at `u`.
    fn station(&self, band: &Band, u: f64) -> Result<Station, BlendFitError> {
        let (p, n) = match self {
            Self::Open(c) => (c.eval(u), c.deriv(u)),
            Self::Closed(c) => (c.eval(u), c.deriv(u)),
        };
        band.in_plane(p, p, n)
            .and_then(|x| band.station(x))
            .ok_or_else(|| BlendFitError::SpineLost { at: p.to_array() })
    }

    /// **The fit through the sections at `params`**: cubic along the band
    /// through the sections' homogeneous control points, every column
    /// alone, so each stands for one section. Its first and last rows are
    /// the first and last sections themselves.
    pub(super) fn fit(
        &self,
        band: &Band,
        params: &[f64],
    ) -> Result<NurbsSurface<f64>, BlendFitError> {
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
        NurbsSurface::new(ku, across, control, weights).map_err(structure)
    }
}
