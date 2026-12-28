//! **What the fit and its certificate read of a support**: the one place
//! that knows its kind. Everything else of the module reads a signed
//! distance, its gradient, and, as polynomials along a curve, a
//! [`Level`]. A kind is added by adding a [`Shape`] and answering for it
//! here.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::spline::compose::patch::PatchSpans;
use geom_core::{Point3, Vec3};

use super::BlendDescriptionError;
use crate::offset_fit::dot_spans;

/// The shape of a served support, by its signed distance along its chart
/// normal.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// `n·(x − o)`.
    Flat { normal: Vec3<f64> },
    /// `|A(x − o)| − R`, with `A` the projection square to the axis for a
    /// cylinder and the identity for a sphere.
    Round {
        axis: Option<Vec3<f64>>,
        radius: f64,
    },
}

/// A support, read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Support {
    index: usize,
    origin: Point3<f64>,
    shape: Shape,
}

impl Shape {
    /// The shape of `surface` and the point its distance is taken from, or
    /// `None` for a kind that is not served.
    fn of(surface: &Surface<f64>) -> Option<(Point3<f64>, Self)> {
        let (frame, shape) = match surface {
            Surface::Plane { frame } => (
                frame,
                Self::Flat {
                    normal: frame.axis(),
                },
            ),
            Surface::Cylinder { frame, radius } => (
                frame,
                Self::Round {
                    axis: Some(frame.axis()),
                    radius: radius.get(),
                },
            ),
            Surface::Sphere { frame, radius } => (
                frame,
                Self::Round {
                    axis: None,
                    radius: radius.get(),
                },
            ),
            Surface::Cone(_)
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        };
        Some((frame.origin(), shape))
    }
}

impl Support {
    /// The reading of support `index`.
    pub(super) fn of(index: usize, surface: &Surface<f64>) -> Result<Self, BlendDescriptionError> {
        let (origin, shape) = Shape::of(surface).ok_or(BlendDescriptionError::Support {
            support: index,
            kind: surface.kind(),
        })?;
        Ok(Self {
            index,
            origin,
            shape,
        })
    }

    /// The support's radius, where it has one.
    pub(super) fn radius(&self) -> Option<f64> {
        match self.shape {
            Shape::Flat { .. } => None,
            Shape::Round { radius, .. } => Some(radius),
        }
    }

    /// The point that its distances are taken from.
    pub(super) fn origin(&self) -> Point3<f64> {
        self.origin
    }

    /// The offset square to the support's axis, or from its centre.
    fn off_axis(&self, x: Point3<f64>, axis: Option<Vec3<f64>>) -> Vec3<f64> {
        let q = x - self.origin;
        axis.map_or(q, |a| q - a * q.dot(a))
    }

    /// The signed distance of `x` along the chart normal.
    pub(super) fn distance(&self, x: Point3<f64>) -> f64 {
        match self.shape {
            Shape::Flat { normal } => (x - self.origin).dot(normal),
            Shape::Round { axis, radius } => self.off_axis(x, axis).norm() - radius,
        }
    }

    /// The gradient of [`Self::distance`] at `x`.
    pub(super) fn normal(&self, x: Point3<f64>) -> Vec3<f64> {
        match self.shape {
            Shape::Flat { normal } => normal,
            Shape::Round { axis, .. } => self.off_axis(x, axis).normalize(),
        }
    }

    /// How the gradient of [`Self::distance`] at `x` turns as `x` moves by
    /// `v`: the distance's second derivative, a symmetric map.
    pub(super) fn turn(&self, x: Point3<f64>, v: Vec3<f64>) -> Vec3<f64> {
        match self.shape {
            Shape::Flat { .. } => v * 0.0,
            Shape::Round { axis, .. } => {
                let (n, away) = self.off_axis(x, axis).direction_and_length();
                let v = axis.map_or(v, |a| v - a * v.dot(a));
                (v - n * v.dot(n)) * (1.0 / away)
            }
        }
    }

    /// How sharply the distance curves within `reach` of the sheet at
    /// `level`, in radians per metre: [`Level::turning`] at a point.
    pub(super) fn curving(&self, level: f64, reach: f64) -> f64 {
        match self.shape {
            Shape::Flat { .. } => 0.0,
            Shape::Round { radius, .. } => 1.0 / (radius + level - reach).max(0.0),
        }
    }

    /// Whether the support has a sheet at `level`, a signed distance from
    /// it.
    pub(super) fn admits_level(&self, level: f64) -> Result<(), BlendDescriptionError> {
        match self.shape {
            Shape::Round { radius, .. } if radius + level <= 0.0 => {
                Err(BlendDescriptionError::NoRoom {
                    support: self.index,
                    radius,
                    length: level.abs(),
                })
            }
            Shape::Flat { .. } | Shape::Round { .. } => Ok(()),
        }
    }

    /// Whether a circle of radius `d` about a point of the support, in a
    /// plane through the support's normal there, meets the support in
    /// exactly one point on each side of the point.
    ///
    /// On a plane it does. Elsewhere the plane cuts the support in an
    /// ellipse with a vertex of its minor axis at the point (a circle on
    /// a sphere), or in two parallel lines `2R` apart. At the ellipse's
    /// angle `φ` from the point, with half-axes `A ≥ R`, the squared
    /// distance is `A²sin²φ + R²(1 − cos φ)²`. It rises until `cos φ`
    /// falls to `−R²/(A² − R²)`, if it ever does, and from `φ = π/2` on
    /// it is at least `2R²`. So there is one crossing on each side
    /// wherever `d² < 2R²`.
    pub(super) fn one_foot_each_side(&self, d: f64) -> Result<(), BlendDescriptionError> {
        match self.shape {
            Shape::Round { radius, .. } => {
                let (d2, r2) = (Interval::point(d).sqr(), Interval::point(radius).sqr());
                if certified_hi(d2 - r2 - r2) < 0.0 {
                    Ok(())
                } else {
                    Err(BlendDescriptionError::NoRoom {
                        support: self.index,
                        radius,
                        length: d,
                    })
                }
            }
            Shape::Flat { .. } => Ok(()),
        }
    }

    /// **The reading of the sheet at `level` along a curve** `x`, given
    /// by its coordinates from the exact point `from`.
    pub(super) fn level(&self, x: &[PatchSpans; 3], from: Point3<f64>, level: Interval) -> Level {
        // The curve from the support's own origin, exact in the ring.
        let shift = |c: usize| {
            Interval::point(from.to_array()[c]) - Interval::point(self.origin.to_array()[c])
        };
        let q: [PatchSpans; 3] = core::array::from_fn(|c| x[c].add(&x[c].constant(shift(c))));
        let unit = |v: Vec3<f64>| -> [Interval; 3] {
            let v = v.to_array().map(Interval::point);
            let len = (v[0].sqr() + v[1].sqr() + v[2].sqr()).sqrt();
            v.map(|x| x / len)
        };
        let along = |q: &[PatchSpans; 3], a: &[Interval; 3]| {
            q[0].scale(a[0])
                .add(&q[1].scale(a[1]))
                .add(&q[2].scale(a[2]))
        };
        match self.shape {
            Shape::Flat { normal } => {
                let n = unit(normal);
                Level {
                    residual: along(&q, &n).sub(&q[0].constant(level)),
                    normal: core::array::from_fn(|c| q[c].constant(n[c])),
                    size: None,
                }
            }
            Shape::Round { axis, radius } => {
                let q = match axis {
                    None => q,
                    Some(axis) => {
                        let a = unit(axis);
                        let h = along(&q, &a);
                        core::array::from_fn(|c| q[c].sub(&h.scale(a[c])))
                    }
                };
                let size = Interval::point(radius) + level;
                let per = Interval::one() / size;
                Level {
                    residual: dot_spans(&q, &q).sub(&q[0].constant(size.sqr())),
                    normal: q.map(|c| c.scale(per)),
                    size: Some(size),
                }
            }
        }
    }
}

/// **A support's sheet at a level, read along a curve** `x(u)`, on each
/// cell of the curve.
///
/// With `f` the signed distance from the sheet, a cell answers
/// [`Self::miss`], a bound on `|f(x)|`, and `normal`, a polynomial that
/// is a positive multiple of the gradient `n = ∇f(x)`, whose length is
/// within the relative [`Self::slack`] of 1.
///
/// For a round sheet of radius `D` with `q` the offset from its axis,
/// `f = |q| − D` and `n = q/|q|`. Neither is a polynomial, so the cell
/// reads `G = q·q − D²`, for which `f = G/(|q| + D)`, and `normal = q/D`,
/// which is `n·(1 + f/D)`.
pub(super) struct Level {
    residual: PatchSpans,
    pub(super) normal: [PatchSpans; 3],
    /// A round sheet's radius.
    size: Option<Interval>,
}

impl Level {
    /// An upper bound on the distance of the curve from the sheet over
    /// cell `su`: `NaN` where the cell proves none.
    pub(super) fn miss(&self, su: usize) -> f64 {
        let g = Interval::point(self.residual.cell_hull(su, 0).mag());
        match self.size {
            None => certified_hi(g),
            // |q| ≥ √(D² − |G|).
            Some(d) => certified_hi(g / (d + (d.sqr() - g).sqrt())),
        }
    }

    /// How far from 1 the length of [`Self::normal`] can be, which is
    /// also how far it can stand from the unit normal.
    pub(super) fn slack(&self, su: usize) -> Interval {
        match self.size {
            None => Interval::zero(),
            Some(d) => Interval::point(self.miss(su)) / d,
        }
    }

    /// The length of [`Self::normal`], enclosed.
    pub(super) fn length(&self, su: usize) -> Interval {
        let slack = self.slack(su);
        Interval::hull(Interval::one() - slack, Interval::one() + slack)
    }

    /// An upper bound on how fast the unit normal turns, in radians per
    /// metre, within `reach` of the cell's curve: the largest second
    /// derivative of the distance there.
    pub(super) fn turning(&self, su: usize, reach: Interval) -> Interval {
        match self.size {
            None => Interval::zero(),
            // 1/|q|, and |q| falls no faster than the point moves.
            Some(d) => {
                let near = certified_lo(d - Interval::point(self.miss(su)) - reach);
                if near > 0.0 {
                    Interval::one() / Interval::point(near)
                } else {
                    Interval::refused()
                }
            }
        }
    }

    /// A round sheet's radius: how far from it the distance is smooth.
    pub(super) fn size(&self) -> Option<Interval> {
        self.size
    }
}
