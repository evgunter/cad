//! **The canonical forms' rows at any scalar**: a surface's canonical
//! form ([`CanonicalSurface`]) composed along one Bézier piece of a
//! carrier written in its chart frame, as numerator and denominator
//! Bernstein rows computed in the scalar's own arithmetic (reals at
//! `f64`, enclosures at an interval scalar). The curve × face table's
//! ring-composite arm reads them (`geom_brep::curve_face::composite`).
//! The forms are [`CanonicalSurface`]'s; [`super::compose`] composes
//! the same forms over a curve's every span in certification arithmetic.

use super::compose::{CanonicalSurface, TorusPose};
use crate::real::Real;

impl<S: Real> CanonicalSurface<S> {
    /// **The form's numerator and denominator rows on one Bézier piece**,
    /// at the scalar `S`: `g` the piece's weighted coordinate rows
    /// `w·x`, `w·y`, `w·z` in the chart frame and `w` its weight row, all
    /// of one degree. The numerator is the form's polynomial in the
    /// weighted coordinates, homogenized by powers of `w`, and the
    /// denominator that power of `w` (`w` on the plane, `w²` on the
    /// quadrics, `w⁴` on the torus), so the composite is their quotient.
    /// The products are Bernstein products
    /// ([`super::derivative::row_product`], the generic scalar's one
    /// home), computed in `S`'s own arithmetic: reals at `f64`,
    /// enclosures at an interval scalar. `None` where a product passes
    /// the exact binomials' degree ([`super::derivative::QUOTIENT_MAX_DEGREE`]).
    /// The torus is posed as `pose` says, which the caller reads from the
    /// piece's own `f64` data ([`TorusPose::of`]); the other forms read
    /// no pose.
    ///
    /// [`super::compose::canonical_composite`] is the same form over a
    /// curve's every span in certification arithmetic, and is not built
    /// on these rows: its products are `compose`'s own Bernstein product
    /// (`bern_mul_row`, a memoized outward quotient weight per term, the
    /// tighter association for certification rows, with its bit-identity
    /// rows pinned), and its squares `compose`'s symmetric pass. The two
    /// homes are by precision
    /// (`work/nurbs/binomial-bernstein-product-and-blossom-have-two-homes-each.md`).
    #[must_use]
    pub fn piece_rows(&self, g: [&[S]; 3], w: &[S], pose: TorusPose) -> Option<(Vec<S>, Vec<S>)> {
        let mul = |a: &[S], b: &[S]| super::derivative::row_product(a, b);
        let add = |a: &[S], b: &[S]| -> Vec<S> { a.iter().zip(b).map(|(x, y)| *x + *y).collect() };
        let sub = |a: &[S], b: &[S]| -> Vec<S> { a.iter().zip(b).map(|(x, y)| *x - *y).collect() };
        let scale = |c: S, a: &[S]| -> Vec<S> { a.iter().map(|x| c * *x).collect() };
        let radial = || Some(add(&mul(g[0], g[0])?, &mul(g[1], g[1])?));
        let squares = || Some(add(&radial()?, &mul(g[2], g[2])?));
        let w2 = || mul(w, w);
        Some(match *self {
            Self::Plane => (g[2].to_vec(), w.to_vec()),
            Self::Cylinder { radius } => {
                let w2 = w2()?;
                (sub(&radial()?, &scale(radius.powi(2), &w2)), w2)
            }
            Self::Sphere { radius } => {
                let w2 = w2()?;
                (sub(&squares()?, &scale(radius.powi(2), &w2)), w2)
            }
            Self::Cone { cos2, sin2 } => (
                sub(&scale(cos2, &radial()?), &scale(sin2, &mul(g[2], g[2])?)),
                w2()?,
            ),
            // Posed as the caller read the piece (`TorusPose::of`), as
            // `compose` poses each span: the two are the same polynomial.
            Self::Torus { major, minor } => {
                let w2 = w2()?;
                let r2 = minor.powi(2);
                let four_r2 = S::from_f64(4.0) * major.powi(2);
                let num = match pose {
                    TorusPose::Centre => {
                        let shifted = add(&squares()?, &scale(major.powi(2) - r2, &w2));
                        sub(
                            &mul(&shifted, &shifted)?,
                            &scale(four_r2, &mul(&radial()?, &w2)?),
                        )
                    }
                    TorusPose::Core(k) => {
                        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                        //   selection: the torus pose's core anchor (TorusPose::Core), an exact
                        //   point the caller read from the piece's f64 data; the form is the same
                        //   polynomial about any point, at every valuation
                        let k = [S::from_f64(k[0]), S::from_f64(k[1])];
                        let shift = |gd: &[S], kd: S| -> Vec<S> {
                            gd.iter().zip(w).map(|(g, w)| *g - kd * *w).collect()
                        };
                        let (px, py) = (shift(g[0], k[0]), shift(g[1], k[1]));
                        let two = S::from_f64(2.0);
                        let dot: Vec<S> = px
                            .iter()
                            .zip(&py)
                            .map(|(x, y)| two * k[0] * *x + two * k[1] * *y)
                            .collect();
                        let c = k[0].powi(2) + k[1].powi(2) - major.powi(2) - r2;
                        let p2 = add(&add(&mul(&px, &px)?, &mul(&py, &py)?), &mul(g[2], g[2])?);
                        let a = add(&add(&scale(c, &w2), &mul(&dot, w)?), &p2);
                        let axial = sub(&mul(g[2], g[2])?, &scale(r2, &w2));
                        add(&mul(&a, &a)?, &scale(four_r2, &mul(&axial, &w2)?))
                    }
                };
                (num, mul(&w2, &w2)?)
            }
        })
    }

    /// **The pose [`Self::piece_rows`] reads a piece in**, from the
    /// piece's own `f64` data (`g`, `w` as there) and `value`, the `f64`
    /// a radius of this form is read at: [`TorusPose::of`] on the torus,
    /// and [`TorusPose::Centre`], which no other form reads, elsewhere.
    #[must_use]
    pub fn pose(&self, g: [&[f64]; 3], w: &[f64], value: impl Fn(S) -> f64) -> TorusPose {
        match *self {
            Self::Torus { major, minor } => TorusPose::of(g, w, (value(major), value(minor))),
            _ => TorusPose::Centre,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::compose::{CanonicalSurface, TorusPose};
    use crate::interval::Interval;
    use crate::interval::certification::Certification;
    use crate::real::Bounds;

    /// The widest numerator coefficient of the torus's rows on the
    /// quadratic Bézier piece through `points` (weights one), at
    /// `Interval` with point data, posed `pose`: the rows' rounding.
    fn width(torus: CanonicalSurface<Interval>, points: [[f64; 3]; 3], pose: TorusPose) -> f64 {
        let row = |d: usize| points.map(|p| Interval::point(p[d])).to_vec();
        let w = vec![Interval::point(1.0); 3];
        let (num, _) = torus
            .piece_rows([&row(0), &row(1), &row(2)], &w, pose)
            .unwrap();
        num.iter().map(|c| c.hi() - c.lo()).fold(0.0, f64::max)
    }

    /// **Each piece is posed the narrower way.** On a ring of 100 by
    /// 0.1, a piece across the tube by its outer equator is posed about
    /// the core, whose rows round about `(R/r)²` finer there than the
    /// centre's; on a horn of 1 by 1, a piece by its cusp is posed about
    /// the centre, whose terms vanish there with the point while the
    /// core's are of size `R⁴`. Red under a pose fixed either way.
    #[test]
    fn each_torus_piece_is_posed_the_narrower_way() {
        let rows = [
            (
                100.0,
                0.1,
                [
                    [100.05, 0.0, -0.05],
                    [100.12, 0.01, 0.0],
                    [100.05, 0.02, 0.05],
                ],
            ),
            (
                1.0,
                1.0,
                [[1e-3, 0.0, -1e-3], [2e-3, 1e-3, 0.0], [1e-3, 2e-3, 1e-3]],
            ),
        ];
        for (major, minor, points) in rows {
            let torus = CanonicalSurface::Torus {
                major: Interval::point(major),
                minor: Interval::point(minor),
            };
            let row = |d: usize| points.map(|p| p[d]);
            let pose = torus.pose([&row(0), &row(1), &row(2)], &[1.0; 3], |x| x.lo());
            let other = match pose {
                TorusPose::Centre => {
                    let q = points[1];
                    let rho = (q[0].powi(2) + q[1].powi(2)).sqrt();
                    TorusPose::Core([major * q[0] / rho, major * q[1] / rho])
                }
                TorusPose::Core(_) => TorusPose::Centre,
            };
            let (chosen, theirs) = (width(torus, points, pose), width(torus, points, other));
            assert!(
                chosen * 100.0 < theirs,
                "R {major}, r {minor}: posed {pose:?}, width {chosen:e} against {theirs:e}"
            );
        }
    }
}
