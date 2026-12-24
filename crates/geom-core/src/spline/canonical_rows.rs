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

/// **What [`CanonicalSurface::piece_rows`] forms on one piece**: the
/// composite's numerator and denominator rows, and the numerator's term
/// magnitude.
#[derive(Clone, Debug)]
pub struct PieceRows<S> {
    /// The numerator's Bernstein row.
    pub num: Vec<S>,
    /// The denominator's Bernstein row.
    pub den: Vec<S>,
    /// An upper bound on the magnitude of every term the numerator's
    /// coefficients are summed from: the magnitude their rounding scales
    /// with.
    pub terms: S,
}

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
    /// enclosures at an interval scalar, at every degree. `None` on an
    /// empty row.
    /// The torus is posed as `pose` says, which the caller reads from the
    /// piece's own `f64` data ([`TorusPose::of`]); the other forms read
    /// no pose.
    ///
    /// **With them, the numerator's term magnitude** ([`PieceRows::terms`]):
    /// an upper bound on the magnitude of every term the numerator's
    /// coefficients are summed from, formed in the same pass as the terms
    /// themselves, each operation's magnitude row from its operands'
    /// (a product's from the operands' magnitude rows, a sum's or a
    /// difference's as the sum of its operands', a scale's by the
    /// constant's magnitude). It is the magnitude the rows' rounding scales
    /// with: a coefficient computed in `S`'s arithmetic stands within a
    /// few units of rounding of it from the real one.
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
    pub fn piece_rows(&self, g: [&[S]; 3], w: &[S], pose: TorusPose) -> Option<PieceRows<S>> {
        /// A row and the magnitude row of the terms it is summed from.
        #[derive(Clone)]
        struct Row<S> {
            v: Vec<S>,
            m: Vec<S>,
        }
        let of = |a: &[S]| Row {
            v: a.to_vec(),
            m: a.iter().map(|x| x.abs()).collect(),
        };
        let mul = |a: &Row<S>, b: &Row<S>| -> Option<Row<S>> {
            Some(Row {
                v: super::derivative::row_product(&a.v, &b.v)?,
                m: super::derivative::row_product(&a.m, &b.m)?,
            })
        };
        let both = |a: &Row<S>, b: &Row<S>, op: fn(S, S) -> S| Row {
            v: a.v.iter().zip(&b.v).map(|(x, y)| op(*x, *y)).collect(),
            m: a.m.iter().zip(&b.m).map(|(x, y)| *x + *y).collect(),
        };
        let add = |a: &Row<S>, b: &Row<S>| both(a, b, |x, y| x + y);
        let sub = |a: &Row<S>, b: &Row<S>| both(a, b, |x, y| x - y);
        let scale = |c: S, a: &Row<S>| Row {
            v: a.v.iter().map(|x| c * *x).collect(),
            m: a.m.iter().map(|x| c.abs() * *x).collect(),
        };
        let (gx, gy, gz, w) = (of(g[0]), of(g[1]), of(g[2]), of(w));
        let radial = || Some(add(&mul(&gx, &gx)?, &mul(&gy, &gy)?));
        let squares = || Some(add(&radial()?, &mul(&gz, &gz)?));
        let w2 = || mul(&w, &w);
        let (num, den) = match *self {
            Self::Plane => (gz.clone(), w.v.clone()),
            Self::Cylinder { radius } => {
                let w2 = w2()?;
                (sub(&radial()?, &scale(radius.powi(2), &w2)), w2.v)
            }
            Self::Sphere { radius } => {
                let w2 = w2()?;
                (sub(&squares()?, &scale(radius.powi(2), &w2)), w2.v)
            }
            Self::Cone { cos2, sin2 } => (
                sub(&scale(cos2, &radial()?), &scale(sin2, &mul(&gz, &gz)?)),
                w2()?.v,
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
                        let shift = |gd: &Row<S>, kd: S| sub(gd, &scale(kd, &w));
                        let (px, py) = (shift(&gx, k[0]), shift(&gy, k[1]));
                        let two = S::from_f64(2.0);
                        let dot = add(&scale(two * k[0], &px), &scale(two * k[1], &py));
                        let c = k[0].powi(2) + k[1].powi(2) - major.powi(2) - r2;
                        let p2 = add(&add(&mul(&px, &px)?, &mul(&py, &py)?), &mul(&gz, &gz)?);
                        let a = add(&add(&scale(c, &w2), &mul(&dot, &w)?), &p2);
                        let axial = sub(&mul(&gz, &gz)?, &scale(r2, &w2));
                        add(&mul(&a, &a)?, &scale(four_r2, &mul(&axial, &w2)?))
                    }
                };
                (num, mul(&w2, &w2)?.v)
            }
        };
        let terms = num.m.iter().copied().fold(S::zero(), S::max);
        Some(PieceRows {
            num: num.v,
            den,
            terms,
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
    use crate::test_support::RawEnds as _;

    /// The widest numerator coefficient of the torus's rows on the
    /// quadratic Bézier piece through `points` (weights one), at
    /// `Interval` with point data, posed `pose`: the rows' rounding.
    fn width(torus: CanonicalSurface<Interval>, points: [[f64; 3]; 3], pose: TorusPose) -> f64 {
        let row = |d: usize| points.map(|p| Interval::point(p[d])).to_vec();
        let w = vec![Interval::point(1.0); 3];
        let rows = torus
            .piece_rows([&row(0), &row(1), &row(2)], &w, pose)
            .unwrap();
        rows.num.iter().map(|c| c.hi() - c.lo()).fold(0.0, f64::max)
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

    /// **The term magnitude bounds the rows' rounding.** On a piece of
    /// each form, a cubic through points of the form's own scale with
    /// weights off one, at `Interval` with point data: every numerator
    /// coefficient's enclosure is within sixteen units of rounding of the
    /// term magnitude ([`super::PieceRows::terms`]) from its midpoint,
    /// the factor the ring composite's slope lever reads it with
    /// (`geom_brep::curve_face::composite`). Measured, the widest stands
    /// at under ten.
    #[test]
    fn the_term_magnitude_bounds_the_rows_rounding() {
        let p = |v: f64| Interval::point(v);
        let forms = [
            ("plane", CanonicalSurface::Plane, 1.0),
            (
                "cylinder 1 km",
                CanonicalSurface::Cylinder { radius: p(1e3) },
                1e3,
            ),
            (
                "sphere 1 m",
                CanonicalSurface::Sphere { radius: p(1.0) },
                1.0,
            ),
            (
                "cone",
                CanonicalSurface::Cone {
                    cos2: p(0.75),
                    sin2: p(0.25),
                },
                10.0,
            ),
            (
                "torus 100 × 0.1",
                CanonicalSurface::Torus {
                    major: p(100.0),
                    minor: p(0.1),
                },
                100.0,
            ),
        ];
        let unit = f64::EPSILON / 2.0;
        for (label, form, scale) in forms {
            let points = [
                [0.71, -0.3, 0.13],
                [0.69, 0.11, -0.2],
                [0.73, 0.37, 0.07],
                [0.68, 0.62, 0.17],
            ]
            .map(|q| q.map(|c| c * scale));
            let row = |d: usize| points.map(|q| p(q[d])).to_vec();
            let w = [1.0, 0.9, 1.1, 1.0].map(p).to_vec();
            let pose = form.pose(
                [
                    &points.map(|q| q[0]),
                    &points.map(|q| q[1]),
                    &points.map(|q| q[2]),
                ],
                &[1.0, 0.9, 1.1, 1.0],
                |x| x.lo(),
            );
            let rows = form
                .piece_rows([&row(0), &row(1), &row(2)], &w, pose)
                .unwrap();
            let terms = rows.terms.hi();
            let widest = rows.num.iter().map(|c| c.hi() - c.lo()).fold(0.0, f64::max);
            let factor = widest / 2.0 / (unit * terms);
            assert!(
                factor <= 16.0,
                "{label}: the rows round {factor} units of the term magnitude {terms:e}"
            );
        }
    }

    /// **The term magnitude bounds the `f64` rows' rounding past the
    /// binomials an `f64` holds**: a cylinder's numerator on carriers of
    /// degree 3, 29 and 60, five coefficients across each row within
    /// sixteen units of rounding of the term magnitude from the exact
    /// rational one. Measured over whole rows, the farthest stands at 1.3
    /// units at degree 3, 2.0 at 29 and 4.5 at 60, so the bound is these
    /// degrees' and not every degree's
    /// (`work/splice/the-composite-arms-slope-lever-admits-sixteen-units-at-any-degree.md`).
    #[test]
    fn the_term_magnitude_bounds_the_f64_rows_rounding_through_degree_60() {
        use super::super::compose::exact_q::Q;
        let whole = |k: usize| Q::from_f64(k as f64);
        let choose = |n: usize, k: usize| {
            (1..=k).fold(Q::from_f64(1.0), |c, j| {
                c.mul(&whole(n - j + 1)).div(&whole(j))
            })
        };
        let radius = 1e3;
        let form = CanonicalSurface::Cylinder { radius };
        for d in [3, 29, 60] {
            let row = |f: &dyn Fn(f64) -> f64| -> Vec<f64> {
                (0..=d).map(|i| f(i as f64 / d as f64)).collect()
            };
            let w = row(&|t| 1.0 + 0.1 * (7.0 * t).sin());
            let x = row(&|t| 1e3 * (0.7 - 0.1 * t));
            let y = row(&|t| 1e3 * (0.9 * t - 0.3));
            let z = row(&|t| 1e2 * t);
            let pose = form.pose([&x, &y, &z], &w, |v| v);
            let rows = form.piece_rows([&x, &y, &z], &w, pose).unwrap();
            let binom: Vec<Q> = (0..=d).map(|k| choose(d, k)).collect();
            let square = |r: &[f64], k: usize| {
                (k.saturating_sub(d)..=k.min(d)).fold(Q::from_f64(0.0), |acc, i| {
                    let term = Q::from_f64(r[i]).mul(&Q::from_f64(r[k - i]));
                    acc.add(&term.mul(&binom[i]).mul(&binom[k - i]))
                })
            };
            let r2 = Q::from_f64(-radius * radius);
            let unit = f64::EPSILON / 2.0;
            let reach = 16.0 * unit * rows.terms;
            for (k, &c) in rows.num.iter().enumerate().step_by((d / 2).max(1)) {
                let exact = square(&x, k)
                    .add(&square(&y, k))
                    .add(&square(&w, k).mul(&r2))
                    .div(&choose(2 * d, k));
                let off = exact.add(&Q::from_f64(-c)).to_f64_report().abs();
                assert!(
                    off <= reach,
                    "degree {d}, coefficient {k}: {} units",
                    off / (unit * rows.terms)
                );
            }
        }
    }
}
