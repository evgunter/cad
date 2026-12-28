//! **What the fit and its certificate read of a support**: the one place
//! that knows its kind. Everything else of the module reads a signed
//! distance, its gradient, and, as polynomials along a curve, a
//! [`Level`]. A kind with a [`DistanceForm`] is served by answering for it
//! here.

use geom::Surface;
use geom::curves::fit::interpolate_columns_over;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound, min_bound};
use geom_core::spline::compose::patch::PatchSpans;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Point3, Vec3};

use super::BlendDescriptionError;
use crate::Nappe;
use crate::distance_form::{DistanceForm, axial};
use crate::offset_fit::dot_spans;

/// A support, read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Support {
    index: usize,
    form: DistanceForm<f64>,
    /// The same surface in certification arithmetic, on the same nappe.
    exact: DistanceForm<Interval>,
}

fn place(x: Point3<f64>) -> Vec3<f64> {
    x - Point3::origin()
}

impl Support {
    /// The reading of support `index`, a cone's on the nappe that
    /// `witness` stands at `level` from. Which nappe is a choice, and the
    /// certificate is of the band on the one chosen.
    pub(super) fn of(
        index: usize,
        surface: &Surface<f64>,
        witness: Point3<f64>,
        level: f64,
    ) -> Result<Self, BlendDescriptionError> {
        let unserved = BlendDescriptionError::Support {
            support: index,
            kind: surface.kind(),
        };
        let form = DistanceForm::of(surface, |x| x).ok_or(unserved)?;
        let exact = DistanceForm::of(surface, Interval::point).ok_or(unserved)?;
        let nappe = if form.nappe_at(place(witness), level) < 0.0 {
            Nappe::Mirror
        } else {
            Nappe::Opening
        };
        Ok(Self {
            index,
            form: form.on(nappe),
            exact: exact.on(nappe),
        })
    }

    /// The point that its distances are taken from.
    pub(super) fn origin(&self) -> Point3<f64> {
        Point3::origin() + self.form.origin()
    }

    /// The signed distance of `x` along the chart normal.
    pub(super) fn distance(&self, x: Point3<f64>) -> f64 {
        self.form.distance(place(x))
    }

    /// The gradient of [`Self::distance`] at `x`.
    pub(super) fn normal(&self, x: Point3<f64>) -> Vec3<f64> {
        self.form.jet(place(x)).m
    }

    /// How the gradient of [`Self::distance`] at `x` turns as `x` moves by
    /// `v`: the distance's second derivative, a symmetric map.
    pub(super) fn turn(&self, x: Point3<f64>, v: Vec3<f64>) -> Vec3<f64> {
        self.form.jet(place(x)).turned(v)
    }

    /// `x`'s distance from the support's axis, or from a sphere's centre,
    /// and from a torus's tube's centre line. Infinite where there is none.
    fn off(&self, x: Point3<f64>) -> (f64, f64) {
        let x = place(x);
        match self.form {
            DistanceForm::Plane { .. } => (f64::INFINITY, f64::INFINITY),
            DistanceForm::Sphere { center, .. } => ((x - center).norm(), f64::INFINITY),
            DistanceForm::Cylinder { origin, axis, .. }
            | DistanceForm::Cone { origin, axis, .. } => {
                (axial(x, origin, axis).distance, f64::INFINITY)
            }
            DistanceForm::Torus {
                center,
                axis,
                minor,
                ..
            } => (
                axial(x, center, axis).distance,
                self.form.distance(x) + minor,
            ),
        }
    }

    /// [`Level::size`] at the point `x` of the sheet at `level`: infinite
    /// where the distance is smooth everywhere.
    pub(super) fn size(&self, x: Point3<f64>, level: f64) -> f64 {
        let (axis, tube) = self.off(x);
        let past = match self.form {
            DistanceForm::Cone { cos, .. } => (level * cos).max(0.0),
            _ => 0.0,
        };
        (axis - past).min(tube)
    }

    /// How sharply the distance curves within `reach` of `x`, in radians
    /// per metre: [`Level::turning`] at a point.
    pub(super) fn curving(&self, x: Point3<f64>, reach: f64) -> f64 {
        let (axis, tube) = self.off(x);
        let most = match self.form {
            DistanceForm::Cone { cos, .. } => cos,
            _ => 1.0,
        };
        let within = |k: f64, off: f64| k / (off - reach).max(0.0);
        within(most, axis).max(within(1.0, tube))
    }

    /// Whether the support has a sheet at `level`, a signed distance from
    /// it.
    pub(super) fn admits_level(&self, level: f64) -> Result<(), BlendDescriptionError> {
        match self.form {
            DistanceForm::Sphere { radius, .. }
            | DistanceForm::Cylinder { radius, .. }
            | DistanceForm::Torus { minor: radius, .. }
                if radius + level <= 0.0 =>
            {
                Err(BlendDescriptionError::NoRoom {
                    support: self.index,
                    radius,
                    length: level.abs(),
                })
            }
            DistanceForm::Plane { .. }
            | DistanceForm::Sphere { .. }
            | DistanceForm::Cylinder { .. }
            | DistanceForm::Cone { .. }
            | DistanceForm::Torus { .. } => Ok(()),
        }
    }

    /// The refusal of a blend of `length` at the point `x` of its spine,
    /// with the least radius that the support bends at there.
    pub(super) fn has_no_room(&self, x: Point3<f64>, length: f64) -> BlendDescriptionError {
        BlendDescriptionError::NoRoom {
            support: self.index,
            radius: 1.0 / self.curving(x, 0.0),
            length,
        }
    }

    /// [`Self::one_foot_each_side`] of the point `x` of the support.
    pub(super) fn has_one_foot_each_side(&self, x: Point3<f64>, d: f64) -> bool {
        self.one_foot_each_side(Interval::point(self.off(x).0), d)
    }

    /// **Whether a circle of radius `d` about a point `s` of the support,
    /// in a plane through the support's normal there, meets the support in
    /// exactly one point on each side of `s`.** `axis` is at most the
    /// distance of `s` from the support's axis, where it has one.
    ///
    /// Let `t` be a radius such that, at `s` and at every point of the
    /// support within `d` of it, a ball of radius `t` rests on the support
    /// from inside, and `T` one from outside. That is, the signed distance
    /// `f` is `∓` the radius at the ball's centre. `f` changes no faster
    /// than its argument moves, so it has one sign in the open ball. There
    /// is one crossing on each side wherever
    ///
    /// `d²(1/t² + 1/T²) < 4`.
    ///
    /// *Proof.* Let `p` be a point of the support with `|p − s| = d`, let
    /// `n`, `m` be the unit normals at `s` and `p`, and `X = (s − p)·n`,
    /// `Y = (p − s)·m`.
    ///
    /// - The inner ball at one point and the outer ball at the other have
    ///   opposite signs of `f`, so they are disjoint and their centres are
    ///   at least `t + T` apart. Squared, for the two ways round,
    ///   `2tT(1 − n·m) ≤ d² + 2TX − 2tY` and `≤ d² + 2TY − 2tX`.
    /// - `p` is in neither ball at `s`, and `s` in neither at `p`, so `X`
    ///   and `Y` lie in `[−d²/2T, d²/2t]`.
    /// - Of the two bounds take the first where `X ≤ Y`. Then
    ///   `1 − n·m − XY/d²` is at most `1/2tT·(d² + 2TX − 2tY) − XY/d²`,
    ///   which falls as `Y` grows, and so is most at `Y = X`, where it is
    ///   `d²/2tT + X(1/t − 1/T) − X²/d²`. The most of that over `X` is
    ///   `d²(1/t² + 1/T²)/4`. The other case is its mirror.
    /// - So `n·m + XY/d² > 0`. In the plane let `e = (p − s)/d`, let `b` be
    ///   the unit vector square to it with `n·b ≥ 0`, and note
    ///   `n·e = −X/d` and `m·e = Y/d`. Then
    ///   `n·m = −XY/d² + (n·b)(m·b)`, so `(n·b)(m·b) > 0`.
    ///
    /// `m·b` is the rate of `f` as `p` goes round the circle towards `n`.
    /// So on the half circle on one side of `s`, from `s − d·n` up to
    /// `s + d·n`, `f` rises through every zero. It is negative at the first
    /// of those points and positive at the last, which lie in the two
    /// balls at `s` since `d < 2t` and `d < 2T`. So it has one zero. ∎
    ///
    /// *The radii.* On a plane any ball rests, from either side. In a
    /// cylinder or a sphere of radius `R`, `t = R`, and any rests outside.
    /// With `q` a point's offset from the axis:
    ///
    /// - a **cone's** inner ball fits while its centre is short of the
    ///   axis, `t ≤ |q|/cos α`, and any fits outside. A point `d` from `s`
    ///   is at most `d` nearer the apex along its own ruling, so its `|q|`
    ///   is at least `|q(s)| − d sin α`;
    /// - a **ring torus's** inner ball is the tube's, `t = r`. The outer
    ///   one fits while its centre is short of the axis, for which
    ///   `T ≤ |q|` is enough. `|q|` is at least `R − r`, and at least
    ///   `|q(s)| − d`.
    pub(super) fn one_foot_each_side(&self, axis: Interval, d: f64) -> bool {
        let one = Interval::one();
        let d = Interval::point(d);
        // One over a radius, where it is shown to be one.
        let bend = |radius: Interval| {
            if certified_lo(radius) > 0.0 {
                one / radius
            } else {
                Interval::refused()
            }
        };
        let axis = Interval::point(certified_lo(axis));
        let (inner, outer) = match self.exact {
            DistanceForm::Plane { .. } => return true,
            DistanceForm::Sphere { radius, .. } | DistanceForm::Cylinder { radius, .. } => {
                (bend(radius), Interval::zero())
            }
            DistanceForm::Cone { sin, cos, .. } => (bend(axis - d * sin) * cos, Interval::zero()),
            DistanceForm::Torus { major, minor, .. } => {
                let outer = max_bound(certified_lo(major - minor), certified_lo(axis - d));
                (bend(minor), bend(Interval::point(outer)))
            }
        };
        certified_hi(d.sqr() * (inner.sqr() + outer.sqr())) < 4.0
    }

    /// **The reading of the sheet at `level` along a curve.**
    pub(super) fn level(&self, x: &Track<'_>, level: Interval) -> Level {
        // The curve from the support's own origin, exact in the ring.
        let shift = |origin: Vec3<Interval>| -> [PatchSpans; 3] {
            let from = x.from.to_array().map(Interval::point);
            let origin = [origin.x, origin.y, origin.z];
            core::array::from_fn(|c| {
                let x = &x.channels[c];
                x.add(&x.constant(from[c] - origin[c]))
            })
        };
        let parts = |v: Vec3<Interval>| [v.x, v.y, v.z];
        let along = |q: &[PatchSpans; 3], a: &[Interval; 3]| {
            q[0].scale(a[0])
                .add(&q[1].scale(a[1]))
                .add(&q[2].scale(a[2]))
        };
        let split = |origin, axis| {
            let (q, a) = (shift(origin), parts(axis));
            let h = along(&q, &a);
            let w: [PatchSpans; 3] = core::array::from_fn(|c| q[c].sub(&h.scale(a[c])));
            (w, h, a)
        };
        // A round sheet of radius `size`, from the offset whose length it is.
        let round = |v: &[PatchSpans; 3], size: Interval| {
            let per = Interval::one() / size;
            (
                dot_spans(v, v).sub(&v[0].constant(size.sqr())),
                v.each_ref().map(|c| c.scale(per)),
            )
        };
        let (residual, normal, sheet) = match self.exact {
            DistanceForm::Plane { origin, normal } => {
                let (q, n) = (shift(origin), parts(normal));
                let residual = along(&q, &n);
                (
                    residual.sub(&residual.constant(level)),
                    core::array::from_fn(|c| q[c].constant(n[c])),
                    Sheet::Flat,
                )
            }
            DistanceForm::Sphere { center, radius } => {
                let size = radius + level;
                let (residual, normal) = round(&shift(center), size);
                (residual, normal, Sheet::Round { size })
            }
            DistanceForm::Cylinder {
                origin,
                axis,
                radius,
            } => {
                let size = radius + level;
                let (residual, normal) = round(&split(origin, axis).0, size);
                (residual, normal, Sheet::Round { size })
            }
            DistanceForm::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                let (q, h, a) = split(origin, axis);
                let off = OffAxis::of(x, &q, self.off_axis());
                let slope = off.reciprocal.scale(cos);
                let residual = dot_spans(&q, &q).mul(&slope).sub(&h.scale(sin));
                (
                    residual.sub(&residual.constant(rise + level)),
                    core::array::from_fn(|c| {
                        let n = q[c].mul(&slope);
                        n.sub(&n.constant(a[c] * sin))
                    }),
                    Sheet::Cone {
                        off,
                        cos,
                        past: level * cos,
                    },
                )
            }
            DistanceForm::Torus {
                center,
                axis,
                major,
                minor,
            } => {
                let (q, h, a) = split(center, axis);
                let off = OffAxis::of(x, &q, self.off_axis());
                let size = minor + level;
                let share = off
                    .reciprocal
                    .constant(Interval::one())
                    .sub(&off.reciprocal.scale(major));
                let v: [PatchSpans; 3] =
                    core::array::from_fn(|c| q[c].mul(&share).add(&h.scale(a[c])));
                let (residual, normal) = round(&v, size);
                (residual, normal, Sheet::Ring { off, major, size })
            }
        };
        Level {
            residual,
            normal,
            sheet,
        }
    }

    /// The distance of a point from the axis, in `f64`.
    fn off_axis(&self) -> impl Fn(Point3<f64>) -> f64 {
        |x| self.off(x).0
    }
}

/// A curve on the fit's `u` knots, as the readings take it.
pub(super) struct Track<'a> {
    pub(super) knots: &'a KnotVector,
    /// Its coordinates, each from the exact point [`Self::from`].
    pub(super) channels: [PatchSpans; 3],
    pub(super) from: Point3<f64>,
    /// The knots' Greville abscissae.
    pub(super) stations: &'a [f64],
    /// The curve's points there, near enough to guess from.
    pub(super) points: Vec<Point3<f64>>,
}

impl Track<'_> {
    /// The spline on the curve's knots through `f` of its points: a guess
    /// at `f` along the curve. Refused where there is none.
    fn guess(&self, f: impl Fn(Point3<f64>) -> f64) -> PatchSpans {
        let rows: Vec<Vec<f64>> = self.points.iter().map(|p| vec![f(*p)]).collect();
        let net = interpolate_columns_over(self.stations, Knots::from(self.knots.clone()), &rows);
        let coeffs: Vec<Interval> = net
            .map(|(_, net)| net.iter().map(|c| Interval::point(c[0])).collect())
            .unwrap_or_default();
        PatchSpans::along_u(self.knots, &coeffs, &[], &[0.0, 1.0])
    }
}

/// **The distance `|q|` of a curve from an axis**, which is no polynomial.
///
/// `w` is a spline guessed at `1/|q|`, and admitted by its own residual
/// `E = q·q·w² − 1`. Where `w > 0` over a cell, `w|q| = 1 + e` with
/// `e = E/(1 + √(1 + E))`, so `|e| ≤ |E|/(1 + √(1 − |E|))`. Then `q·w` is
/// the unit direction from the axis times `1 + e`, and `q·q·w` is `|q|`
/// times it.
struct OffAxis {
    /// `w`.
    reciprocal: PatchSpans,
    /// `E`.
    excess: PatchSpans,
}

impl OffAxis {
    fn of(x: &Track<'_>, q: &[PatchSpans; 3], off: impl Fn(Point3<f64>) -> f64) -> Self {
        Self::with(q, x.guess(|p| 1.0 / off(p)))
    }

    /// `reciprocal` read as a guess at `1/|q|`.
    fn with(q: &[PatchSpans; 3], reciprocal: PatchSpans) -> Self {
        let square = dot_spans(q, q).mul(&reciprocal).mul(&reciprocal);
        Self {
            excess: square.sub(&square.constant(Interval::one())),
            reciprocal,
        }
    }

    /// An upper bound on `|e|` over cell `su`: refused where `w` is not
    /// shown positive.
    fn error(&self, su: usize) -> Interval {
        if certified_lo(self.reciprocal.cell_hull(su, 0)) > 0.0 {
            let excess = Interval::point(self.excess.cell_hull(su, 0).mag());
            let one = Interval::one();
            Interval::point(certified_hi(excess / (one + (one - excess).sqrt())))
        } else {
            Interval::refused()
        }
    }

    /// `|q|` over cell `su`.
    fn length(&self, su: usize) -> Interval {
        let (one, e) = (Interval::one(), self.error(su));
        Interval::hull(one - e, one + e) / self.reciprocal.cell_hull(su, 0)
    }
}

/// What a sheet's reading takes beside its two polynomials.
enum Sheet {
    Flat,
    /// The points `size` from an axis or a centre.
    Round {
        size: Interval,
    },
    /// The points at a level from one nappe.
    Cone {
        off: OffAxis,
        cos: Interval,
        /// How much farther from the axis a point of the sheet stands than
        /// its foot on the nappe.
        past: Interval,
    },
    /// The points `size` from a circle of radius `major`.
    Ring {
        off: OffAxis,
        major: Interval,
        size: Interval,
    },
}

/// **A support's sheet at a level, read along a curve** `x(u)`, on each
/// cell of the curve.
///
/// With `f` the signed distance from the sheet and `n = ∇f(x)`, a cell
/// answers [`Self::miss`], a bound on `|f(x)|`, and `normal`, a polynomial
/// near `n`: its length is within [`Self::slack`] of 1, and the unit vector
/// along it within [`Self::askew`] of `n`. Neither `f` nor `n` is a
/// polynomial off a plane.
///
/// - **A round sheet** of radius `D`, `q` the offset from its axis or
///   centre. `f = |q| − D` and `n = q/|q|`. The cell reads `G = q·q − D²`,
///   for which `f = G/(|q| + D)`, and `normal = q/D`, which is
///   `n·(1 + f/D)`.
/// - **A cone's**, `q` the offset from the axis, `a` the axis into the
///   nappe, `h` the height along it: `f = |q| cos α − h sin α − c`, with
///   `c` constant, and `n = (q/|q|) cos α − a sin α`. The cell reads both
///   with `q·q·w` for `|q|` and `q·w` for `q/|q|` ([`OffAxis`]). So `f` is
///   out by `|q||e| cos α` and `normal` by `|e| cos α`.
/// - **A torus's**, about its centre circle of radius `R`: the sheet is
///   the points `D` from that circle. With `v = q(1 − R/|q|) + h·a`, the
///   offset from the circle's nearest point, `f = |v| − D` and `n = v/|v|`.
///   The cell reads `ṽ = q(1 − R·w) + h·a`, which is `R|e|` from `v`, by
///   the round sheet's two formulas.
pub(super) struct Level {
    residual: PatchSpans,
    pub(super) normal: [PatchSpans; 3],
    sheet: Sheet,
}

/// How far a vector's length is from `size`, by a bound `g` on how far its
/// square is from `size²`.
fn off_size(g: Interval, size: Interval) -> Interval {
    // The length is at least √(D² − g).
    g / (size + (size.sqr() - g).sqrt())
}

impl Level {
    fn residual(&self, su: usize) -> Interval {
        Interval::point(self.residual.cell_hull(su, 0).mag())
    }

    /// An upper bound on the distance of the curve from the sheet over
    /// cell `su`: `NaN` where the cell proves none.
    pub(super) fn miss(&self, su: usize) -> f64 {
        let g = self.residual(su);
        certified_hi(match &self.sheet {
            Sheet::Flat => g,
            Sheet::Round { size } => off_size(g, *size),
            Sheet::Cone { off, cos, .. } => g + off.length(su) * off.error(su) * *cos,
            Sheet::Ring { off, major, size } => off_size(g, *size) + *major * off.error(su),
        })
    }

    /// How far from 1 the length of [`Self::normal`] can be.
    pub(super) fn slack(&self, su: usize) -> Interval {
        match &self.sheet {
            Sheet::Flat => Interval::zero(),
            Sheet::Round { size } | Sheet::Ring { size, .. } => {
                off_size(self.residual(su), *size) / *size
            }
            Sheet::Cone { off, cos, .. } => off.error(su) * *cos,
        }
    }

    /// The length of [`Self::normal`], enclosed.
    pub(super) fn length(&self, su: usize) -> Interval {
        let slack = self.slack(su);
        Interval::hull(Interval::one() - slack, Interval::one() + slack)
    }

    /// **How far the unit normal at a point within `reach` of the cell's
    /// curve can stand from the unit vector along [`Self::normal`].**
    pub(super) fn swing(&self, su: usize, reach: Interval) -> Interval {
        self.turning(su, reach) * reach + self.askew(su)
    }

    /// At most the unit normal's component along a vector field `v` on the
    /// cell's curve, `dot` being `normal·v` and `size` at most `|v|`.
    pub(super) fn component(&self, su: usize, dot: &PatchSpans, size: Interval) -> Interval {
        let held = Interval::one() - self.slack(su);
        Interval::point(dot.cell_hull(su, 0).mag()) / (held * size) + self.askew(su)
    }

    /// How far the unit vector along [`Self::normal`] can stand from the
    /// unit normal: two vectors `δ` apart, one of them `l` long, have unit
    /// vectors at most `2δ/l` apart.
    fn askew(&self, su: usize) -> Interval {
        let two = Interval::point(2.0);
        match &self.sheet {
            Sheet::Flat | Sheet::Round { .. } => Interval::zero(),
            Sheet::Cone { off, cos, .. } => two * off.error(su) * *cos,
            Sheet::Ring { off, major, size } => {
                let held = *size - off_size(self.residual(su), *size);
                two * *major * off.error(su) / held
            }
        }
    }

    /// An upper bound on how fast the unit normal turns, in radians per
    /// metre, within `reach` of the cell's curve: the largest second
    /// derivative of the distance there ([`crate::distance_form`]). The
    /// distances from an axis, a centre and a centre line fall no faster
    /// than the point moves.
    pub(super) fn turning(&self, su: usize, reach: Interval) -> Interval {
        let within = |k: Interval, off: Interval| {
            let near = certified_lo(off - reach);
            if near > 0.0 {
                k / Interval::point(near)
            } else {
                Interval::refused()
            }
        };
        let one = Interval::one();
        let miss = || Interval::point(self.miss(su));
        match &self.sheet {
            Sheet::Flat => Interval::zero(),
            Sheet::Round { size } => within(one, *size - miss()),
            Sheet::Cone { off, cos, .. } => within(*cos, off.length(su)),
            Sheet::Ring { off, size, .. } => {
                let tube = within(one, *size - miss());
                let axis = within(one, off.length(su));
                Interval::point(max_bound(certified_hi(tube), certified_hi(axis)))
            }
        }
    }

    /// How far a point can go from the cell's curve with the distance still
    /// smooth there, and its foot on the support if it is a point of the
    /// sheet: `None` for any way on a plane. A foot leaves a cone's nappe
    /// at the apex, before the point is at the axis where the sheet is
    /// outside.
    pub(super) fn size(&self, su: usize) -> Option<Interval> {
        let miss = || Interval::point(self.miss(su));
        match &self.sheet {
            Sheet::Flat => None,
            Sheet::Round { size } => Some(*size - miss()),
            Sheet::Cone { off, past, .. } => {
                let off = off.length(su);
                Some(Interval::point(min_bound(
                    certified_lo(off),
                    certified_lo(off - *past),
                )))
            }
            Sheet::Ring { off, size, .. } => Some(Interval::point(min_bound(
                certified_lo(*size - miss()),
                certified_lo(off.length(su)),
            ))),
        }
    }

    /// At most the curve's distance from the support's axis over the cell,
    /// where the reading has one.
    pub(super) fn off_axis(&self, su: usize) -> Interval {
        match &self.sheet {
            Sheet::Flat | Sheet::Round { .. } => Interval::zero(),
            Sheet::Cone { off, .. } | Sheet::Ring { off, .. } => off.length(su),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Certification, Interval, KnotVector, OffAxis, PatchSpans};

    /// **A guess at `−1/|q|` is no guess at `1/|q|`**, though its square is
    /// as near. *Breaks if* the sign is not asked.
    #[test]
    fn a_reciprocal_of_the_wrong_sign_is_refused() {
        let knots = KnotVector::bezier(3, (0.0, 1.0)).unwrap();
        let held = |x: f64| PatchSpans::along_u(&knots, &[Interval::point(x); 4], &[], &[0.0, 1.0]);
        let q = [held(2.0), held(0.0), held(0.0)];
        let right = OffAxis::with(&q, held(0.5));
        assert!(right.error(0).is_certified() && right.length(0).is_certified());
        let wrong = OffAxis::with(&q, held(-0.5));
        assert!(!wrong.error(0).is_certified() && !wrong.length(0).is_certified());
    }
}
