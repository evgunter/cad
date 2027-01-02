//! **A boundary row over a weight of its own, against the curve it runs
//! along** ([`RowSpans`]): the bound that the arc-rim class and the seam
//! class's line limb read where a wall's row is the section's curve
//! written over the weight that every section of the wall shares
//! (`crates/sweep/README.md`, "What a loft's wall is").
//!
//! Such a row is `N/W` with a `W` that the section's own form does not
//! have, so no control-point comparison reads it: the two curves have no
//! common rational basis. Over one span of the row, with the section's own
//! form `n/w` restricted to it,
//!
//! ```text
//! N/W − n/w = (N·w − W·n) / (W·w)
//! ```
//!
//! and numerator and denominator are polynomials of one degree. With their
//! Bernstein coefficients `dⱼ` and `eⱼ`, every `eⱼ > 0` because both
//! weights are, `|Σ Bⱼ dⱼ| ≤ Σ Bⱼ eⱼ·(|dⱼ|/eⱼ)`, so
//!
//! ```text
//! sup |N/W − n/w| ≤ maxⱼ |dⱼ| / eⱼ.
//! ```
//!
//! No sampling, and zero in exact arithmetic for a row the skin wrote,
//! whatever `W` is.

use geom::NurbsCurve3;
use geom_core::spline::SpanLocate;
use geom_core::spline::derivative::row_product;
use geom_core::spline::pieces::span_row;
use geom_core::{Ends, Held, Point3, Real, Vec3};

/// A rational curve over one span as Bernstein rows: the weighted
/// coordinates relative to the row's origin, and the weight.
pub(super) struct Form<T> {
    pub(super) coords: [Vec<T>; 3],
    pub(super) weight: Vec<T>,
}

impl<T: Real> Form<T> {
    /// The form with these control vectors and weights.
    pub(super) fn of(control: &[Vec3<T>], weight: Vec<T>) -> Self {
        let along = |f: &dyn Fn(&Vec3<T>) -> T| {
            control
                .iter()
                .zip(&weight)
                .map(|(p, &w)| f(p) * w)
                .collect()
        };
        Self {
            coords: [along(&|p| p.x), along(&|p| p.y), along(&|p| p.z)],
            weight,
        }
    }

    /// A quadratic form restricted to the stretch from `s0` to `s1` of its
    /// parameter, by its blossom.
    pub(super) fn quadratic_over(&self, s0: T, s1: T) -> Self {
        let cut = |c: &Vec<T>| -> Vec<T> {
            let polar = |p: T, q: T| {
                let (np, nq) = (T::one() - p, T::one() - q);
                c[0] * (np * nq) + c[1] * (p * nq + np * q) + c[2] * (p * q)
            };
            vec![polar(s0, s0), polar(s0, s1), polar(s1, s1)]
        };
        Self {
            coords: self.coords.each_ref().map(cut),
            weight: cut(&self.weight),
        }
    }
}

/// A boundary row, span by span.
pub(super) struct RowSpans<T: Real> {
    /// The point every form's coordinates are relative to: the row's own
    /// first, so that the products' rounding is the row's size and not its
    /// distance from the world's origin.
    pub(super) origin: Point3<T>,
    /// Each span's ends, in the row's parameter.
    pub(super) ends: Vec<(T, T)>,
    forms: Vec<Form<T>>,
}

impl<T: SpanLocate> RowSpans<T> {
    /// `row`'s spans, `None` for a net its own knots do not index.
    pub(super) fn of(row: &NurbsCurve3<T>) -> Option<Self> {
        let origin = *row.control().first()?;
        let (p, knots) = (row.degree(), row.knot_values().values());
        let homogeneous = Form::of(
            &row.control()
                .iter()
                .map(|q| *q - origin)
                .collect::<Vec<_>>(),
            row.held_weights().to_vec(),
        );
        let (mut ends, mut forms) = (Vec::new(), Vec::new());
        let runs: Vec<(T, usize)> = row.knot_values().runs().collect();
        let mut next = 0;
        for pair in runs.windows(2) {
            next += pair[0].1;
            // The span's last active coefficient is its knot's index.
            let first = next.checked_sub(p + 1)?;
            let over = (pair[0].0, pair[1].0);
            let cut = |c: &Vec<T>| span_row(c.get(first..=first + p)?, knots, first, over);
            let [x, y, z] = homogeneous.coords.each_ref().map(cut);
            forms.push(Form {
                coords: [x?, y?, z?],
                weight: cut(&homogeneous.weight)?,
            });
            ends.push(over);
        }
        Some(Self {
            origin,
            ends,
            forms,
        })
    }

    /// **The largest distance between the row and the curve whose form over
    /// span `i` is `own(i)`**, bounded as the module docs derive, at its
    /// number over the box. As an expression in the sections' variables it is
    /// a root of squares that no budget proves zero, and trying to is minutes
    /// for a wide arc. Poison where a product's degree passes the exact
    /// binomials.
    pub(super) fn distance(&self, own: impl Fn(usize) -> Form<T>) -> Held<T> {
        let poison = || Held::bound(f64::NAN);
        let mut worst = T::zero();
        for (i, row) in self.forms.iter().enumerate() {
            let own = own(i);
            let Some(below) = row_product(&row.weight, &own.weight) else {
                return poison();
            };
            let mut apart: [Vec<T>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for (c, out) in apart.iter_mut().enumerate() {
                let (Some(a), Some(b)) = (
                    row_product(&row.coords[c], &own.weight),
                    row_product(&row.weight, &own.coords[c]),
                ) else {
                    return poison();
                };
                *out = a.into_iter().zip(b).map(|(a, b)| a - b).collect();
            }
            for (j, &e) in below.iter().enumerate() {
                let d = Vec3::new(apart[0][j], apart[1][j], apart[2][j]);
                worst = worst.max(d.norm() / e);
            }
        }
        Held::bound(worst.structure_ends().map_or(f64::NAN, Ends::hi))
    }
}
