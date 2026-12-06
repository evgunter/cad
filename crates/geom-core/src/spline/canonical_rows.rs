//! **The canonical forms' rows at any scalar**: a surface's canonical
//! form ([`CanonicalSurface`]) composed along one Bézier piece of a
//! carrier written in its chart frame, as numerator and denominator
//! Bernstein rows computed in the scalar's own arithmetic (reals at
//! `f64`, enclosures at an interval scalar). The curve × face table's
//! ring-composite arm reads them (`geom_brep::curve_face::composite`).
//! The forms are [`CanonicalSurface`]'s; [`super::compose`] composes
//! the same forms over a curve's every span in certification arithmetic.

use super::compose::CanonicalSurface;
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
    pub fn piece_rows(&self, g: [&[S]; 3], w: &[S]) -> Option<(Vec<S>, Vec<S>)> {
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
            // About a point `k` of the tube's core, as `compose` poses
            // it (`torus_about_the_core`): with `p = q − k`, `k_z = 0`,
            // `f = (C + 2k·p + |p|²)² + 4R²·(p_z² − r²)`,
            // `C = |k|² − R² − r²`, so no term is larger than `R²·r²`
            // where `k` is near the piece. Near the axis the form about
            // the centre has the smaller terms, and is the one read: the
            // two are the same polynomial, so the choice decides nothing.
            Self::Torus { major, minor } => {
                let w2 = w2()?;
                let r2 = minor.powi(2);
                let four_r2 = S::from_f64(4.0) * major.powi(2);
                let centre = {
                    let shifted = add(&squares()?, &scale(major.powi(2) - r2, &w2));
                    sub(
                        &mul(&shifted, &shifted)?,
                        &scale(four_r2, &mul(&radial()?, &w2)?),
                    )
                };
                let (q, k) = core_anchor(g, w, major)?;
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
                let squares = add(&add(&mul(&px, &px)?, &mul(&py, &py)?), &mul(g[2], g[2])?);
                let a = add(&add(&scale(c, &w2), &mul(&dot, w)?), &squares);
                let axial = sub(&mul(g[2], g[2])?, &scale(r2, &w2));
                let core = add(&mul(&a, &a)?, &scale(four_r2, &mul(&axial, &w2)?));
                // The core's terms less the centre's, at the piece's
                // middle point (`compose`'s `about_the_core_is_smaller`).
                let p = [q[0] - k[0], q[1] - k[1], q[2]];
                let big2 = major.powi(2);
                let p2 = p[0].powi(2) + p[1].powi(2) + p[2].powi(2);
                let rho2 = q[0].powi(2) + q[1].powi(2);
                let core_terms = (c.abs() + (two * (k[0] * p[0] + k[1] * p[1])).abs() + p2).powi(2)
                    + S::from_f64(4.0) * big2 * (p[2].powi(2) + r2);
                let centre_terms = (rho2 + q[2].powi(2) + (big2 - r2).abs()).powi(2)
                    + S::from_f64(4.0) * big2 * rho2;
                let lesser = (core_terms - centre_terms).chosen_point();
                (
                    core.iter()
                        .zip(&centre)
                        .map(|(a, b)| lesser.select_le_zero(*a, *b))
                        .collect(),
                    mul(&w2, &w2)?,
                )
            }
        })
    }
}

/// The piece's middle control ratio `q`, chosen ([`Real::chosen_point`]),
/// and a point of the torus's core circle `ρ = R, z = 0` in its meridian
/// plane, chosen: the composite is the same polynomial about any point,
/// so a point serves and its distance from the core is only a
/// constant's. `(R, 0)` where the meridian plane is not defined.
fn core_anchor<S: Real>(g: [&[S]; 3], w: &[S], major: S) -> Option<([S; 3], [S; 2])> {
    let m = w.len() / 2;
    let w = w.get(m)?.chosen_point();
    let q = [
        (g[0].get(m)?.chosen_point() / w).chosen_point(),
        (g[1].get(m)?.chosen_point() / w).chosen_point(),
        (g[2].get(m)?.chosen_point() / w).chosen_point(),
    ];
    let rho = (q[0].powi(2) + q[1].powi(2)).sqrt();
    let k = |on_axis: S, off_axis: S| rho.select_le_zero(on_axis, off_axis).chosen_point();
    Some((
        q,
        [
            k(major, major * q[0] / rho),
            k(S::zero(), major * q[1] / rho),
        ],
    ))
}
